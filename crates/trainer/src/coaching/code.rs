//! Resolve the strongest supported direction using only mixed samples.
//! Targeted repeats and matched reserved material have independent windows.
mod material;
use super::{Reason, lesson::check, measurement};
use crate::TrainerPolicy;
use cadence_core::code_history::{Direction, History};
use cadence_core::word_window::{
    Distribution, Focus, Signal, Stage, Target, Verdict, prefer, signal, stage,
};
use cadence_core::{CoreError, UtcDay};
pub use material::{Activity, Agenda, Authority, prepare};

/// Measurements at the start of one session, not an estimate of learning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    /// The winning ordered pair and its authored context.
    pub direction: Direction,
    /// Accuracy or timing, in that priority order.
    pub reason: Reason,
    /// Mixed sample only.
    pub observed: Distribution,
    /// All other retained directions in this context.
    pub peers: Distribution,
    /// Independent before check.
    pub before: Distribution,
    /// Independent later check.
    pub after: Distribution,
    /// The next teaching or checking step, subject to actual material.
    pub stage: Stage,
    /// Only for a finished pair of checks, never a claim of efficacy.
    pub verdict: Verdict,
}

fn invalid(reason: &'static str) -> CoreError {
    CoreError::InvalidIdentity {
        kind: "code comparison",
        reason,
    }
}

/// One winner across all authored contexts in a single measurement scope.
///
/// # Errors
/// A stale policy or inconsistent measurement cannot become a recommendation.
pub fn recommend(
    policy: &TrainerPolicy,
    history: &History,
    today: UtcDay,
) -> Result<Option<Finding>, CoreError> {
    let query = history.query();
    if query.policy != policy.source_digest
        || query.ceiling != policy.learning.hesitation_ceiling
        || query.sessions.get() != policy.learning.history_sessions
    {
        return Err(invalid("stale measurement policy"));
    }
    let thresholds = measurement(policy);
    let mut best = None;
    for (index, (direction, observed, peers)) in history.comparisons()?.into_iter().enumerate() {
        let strength = signal(observed.sample(), peers.sample(), thresholds);
        let reason = match strength {
            Signal::None => continue,
            Signal::Invalid => return Err(invalid("inconsistent distributions")),
            Signal::Error(_) => Reason::Accuracy,
            Signal::Timing(_) => Reason::Timing,
        };
        // Direction order is context then units. For otherwise equal keys
        // this ordinal preserves the lexical order of the actual contexts.
        let pair = direction.pair();
        let key = Target {
            first: u32::from(pair.first),
            second: u32::from(pair.second),
            context: u64::try_from(index).map_err(|_width| invalid("context overflow"))?,
        };
        if best.is_none_or(|(prior, other, _)| prefer(strength, key, prior, other)) {
            best = Some((strength, key, (direction, reason, observed, peers)));
        }
    }
    let Some((_, _, (direction, reason, observed, peers))) = best else {
        return Ok(None);
    };
    let empty = Default::default();
    let lesson = history.lesson(direction).unwrap_or(&empty);
    let before = lesson.baseline.distribution()?;
    let after = lesson.follow_up.distribution()?;
    let focus = match reason {
        Reason::Accuracy => Focus::Accuracy,
        Reason::Timing => Focus::Timing,
    };
    let current = stage(
        focus,
        check(before),
        check(after),
        thresholds.minimum,
        lesson.drill_day().map(UtcDay::days_since_epoch),
        today.days_since_epoch(),
    );
    let verdict = if current == Stage::Finished {
        lesson.compare(thresholds.minimum)?
    } else {
        Verdict::Unavailable
    };
    Ok(Some(Finding {
        direction,
        reason,
        observed,
        peers,
        before,
        after,
        stage: current,
        verdict,
    }))
}
