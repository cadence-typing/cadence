//! Prepare one explanation and, only for an admitted stage, one alternative.

use cadence_core::UtcDay;
use cadence_core::chunks::word_pairs::Role;
use cadence_core::word_window::{
    Check, Distribution, Focus, Stage, Support, Verdict, WordHistory, stage,
};

use super::draw::{Draw, matched};
use super::{Reason, Recommendation, measurement, recommend};
use crate::{LearnerModel, PlanError, PlannedExercise, SessionPlan, TrainerPolicy, WordPack};

/// What is available for the selected direction this session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// One pass through the prepared labelled slots.
    Practise {
        /// Which opportunities will be labelled.
        role: Role,
        /// Eligible support collected so far in this stage.
        support: Support,
    },
    /// A completed drill needs a later local day.
    Later,
    /// No fresh word in an eligible slot, or insufficient material.
    NoMaterial,
    /// The kernel verdict and the two checks it compared.
    Checked {
        /// Pre-drill support, misses and gaps.
        before: Distribution,
        /// Later, independent support, misses and gaps.
        after: Distribution,
        /// May be unavailable, never inferred from the displayed rounded times.
        verdict: Verdict,
    },
}

/// A recommendation backed by both measured distributions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    /// The only selected direction.
    pub selected: Recommendation,
    /// What happens next.
    pub next: Next,
}

/// Daily comparison, prepared before key admission. No raw observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The independent support needed on each side.
    pub minimum: Support,
    /// Absent when no supported excess was found.
    pub finding: Option<Finding>,
}

pub(super) fn check(d: Distribution) -> Check {
    let sample = d.sample();
    Check {
        attempts: sample.attempts,
        clean: sample.clean,
    }
}

fn evidence(error: cadence_core::CoreError) -> PlanError {
    PlanError::Content(error.to_string())
}

/// Keep the complete ordinary plan available. The explicit alternative only
/// changes the words list, never the budget, pace or an unrelated phase.
///
/// # Errors
/// Refuses inconsistent history or an invalid content/slot binding.
pub fn prepare(
    policy: &TrainerPolicy,
    pack: &WordPack,
    learner: &LearnerModel,
    plan: &SessionPlan,
    history: &WordHistory,
    today: UtcDay,
) -> Result<(Report, Option<Vec<PlannedExercise>>), PlanError> {
    let minimum = measurement(policy).minimum;
    let Some(selected) = recommend(policy, history.ordinary()).map_err(evidence)? else {
        return Ok((
            Report {
                minimum,
                finding: None,
            },
            None,
        ));
    };
    let report = |next| Report {
        minimum,
        finding: Some(Finding { selected, next }),
    };
    let empty = Default::default();
    let lesson = history
        .lesson(selected.context, selected.comparison.target)
        .unwrap_or(&empty);
    let before = lesson
        .baseline()
        .window()
        .distribution()
        .map_err(evidence)?;
    let after = lesson
        .follow_up()
        .window()
        .distribution()
        .map_err(evidence)?;
    let focus = match selected.reason {
        Reason::Accuracy => Focus::Accuracy,
        Reason::Timing => Focus::Timing,
    };
    let current = stage(
        focus,
        check(before),
        check(after),
        minimum,
        lesson.drill_day().map(UtcDay::days_since_epoch),
        today.days_since_epoch(),
    );
    let material_matches = matched(pack, policy, selected, lesson);
    let (role, side) = match current {
        Stage::Wait => return Ok((report(Next::Later), None)),
        Stage::Finished => {
            let verdict = lesson
                .compare(material_matches, minimum)
                .map_err(evidence)?;
            return Ok((
                report(Next::Checked {
                    before,
                    after,
                    verdict,
                }),
                None,
            ));
        }
        Stage::Baseline => (Role::Baseline, check(before)),
        Stage::FollowUp => (Role::FollowUp, check(after)),
        Stage::Drill => (
            Role::Drill,
            check(lesson.drill().window().distribution().map_err(evidence)?),
        ),
    };
    if !material_matches {
        return Ok((report(Next::NoMaterial), None));
    }
    let draw = Draw {
        policy,
        pack,
        learner,
        selected,
        lesson,
        stage: current,
        role,
    };
    let exercises = draw.prepare(plan)?;
    let support = match focus {
        Focus::Accuracy => side.attempts,
        Focus::Timing => side.clean,
    };
    let next = if exercises.is_some() {
        Next::Practise { role, support }
    } else {
        Next::NoMaterial
    };
    Ok((report(next), exercises))
}
