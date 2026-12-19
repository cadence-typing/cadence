//! Integrated and standalone programming use the same startup draw. No
//! program text enters the ordinary planner or the learner model.

use cadence_core::Layout;
use cadence_core::code::{Language, Mode, Phase as Part, Setting, language, schedule};
use rand::SeedableRng;

use super::{Phase, PlanError, PlanInputs, PlanRng, SessionPlan, TrainerPolicy};
use crate::packs::bank::Bank;

/// A plan request resolved before serving its first exercise.
#[derive(Clone, Copy, Debug)]
pub struct Routine {
    /// Actual persisted setting, not the selection of a previous run.
    pub setting: Setting,
    /// Last qualifying daily language in durable order.
    pub prior: Option<Language>,
    /// Disabled pads have no entry in the allocation.
    pub keypad: bool,
    /// Effective session layout.
    pub layout: Layout,
}

/// Enabled phases, in service order. Weights are residual seconds at the
/// reference duration. Never round twice or charge for an optional phase.
pub(super) struct Slice {
    pub phase: Phase,
    pub minimum: u64,
    pub weight: u64,
}

impl Routine {
    /// Build a daily plan with the validated policy, preserving the ordinary
    /// path exactly when programming is off. Use an explicit pack or track
    /// planner instead for non-daily sessions.
    ///
    /// # Errors
    /// Material, policy and allocation errors, as in `build_session_plan`.
    pub fn plan(
        self,
        policy: &TrainerPolicy,
        inputs: PlanInputs<'_>,
        seed: u64,
        seconds: u64,
    ) -> Result<SessionPlan, PlanError> {
        let selected = language(self.setting, self.prior);
        let Some(template) = schedule(Mode::Daily, selected, self.keypad) else {
            let disabled: &[Phase] = if self.keypad { &[] } else { &[Phase::Numpad] };
            return super::build_session_plan(policy, inputs, seed, disabled, seconds);
        };
        let enabled = template
            .into_iter()
            .flatten()
            .map(|part| Slice {
                phase: match part.phase {
                    Part::WarmUp => Phase::WarmUp,
                    Part::Words => Phase::AdaptiveWords,
                    Part::NumberRow => Phase::NumberRow,
                    Part::Keypad => Phase::Numpad,
                    Part::Code(Language::Rust) => Phase::CodeRust,
                    Part::Code(Language::Shell) => Phase::CodeShell,
                    Part::Prose => Phase::Prose,
                    Part::Review => Phase::Review,
                },
                minimum: part.minimum,
                weight: part.weight,
            })
            .collect();
        super::assemble(policy, inputs, seed, enabled, seconds, Some(self.layout))
    }
}

/// Allocate the whole explicit pack duration to code. There are no ordinary
/// targets, end-of-session word review, speed goals or probe eligibility.
///
/// # Errors
/// Invalid budgets, material or an ordinary learner supplied to a pack.
pub fn standalone_code(
    policy: &TrainerPolicy,
    inputs: PlanInputs<'_>,
    language: Language,
    layout: Layout,
    seed: u64,
    seconds: u64,
) -> Result<SessionPlan, PlanError> {
    if inputs.learner.mode() != cadence_core::learning::PlannerMode::ColdStart
        || inputs.pace.is_some()
        || inputs.probes.is_some()
    {
        return Err(PlanError::Content(
            "ordinary learner supplied to code practice".into(),
        ));
    }
    let phase = match language {
        Language::Rust => Phase::CodeRust,
        Language::Shell => Phase::CodeShell,
    };
    let exclusive = Slice {
        phase,
        minimum: policy.session.minimum_budget_seconds,
        weight: 1,
    };
    super::assemble(policy, inputs, seed, vec![exclusive], seconds, Some(layout))
}

/// Private ChaCha stream domain, ASCII `code-v01`, so ordinary targets do
/// not change when a code sample draws another family.
const SAMPLE_STREAM: u64 = u64::from_be_bytes(*b"code-v01");

pub(crate) fn sample(
    policy: &TrainerPolicy,
    language: Language,
    layout: Layout,
    seed: u64,
) -> Result<Vec<super::PlannedExercise>, PlanError> {
    let mut rng = PlanRng::seed_from_u64(seed ^ SAMPLE_STREAM);
    let bank = Bank::shipped(language).map_err(|error| PlanError::Content(error.to_string()))?;
    let mut shown = Vec::new();
    let mut list = Vec::new();
    for _ in bank.entries() {
        let Some(next) = bank
            .practice(None, &shown, &policy.selection, &mut rng)
            .map_err(|error| PlanError::Content(error.to_string()))?
        else {
            break;
        };
        list.push(
            bank.practice_exercise(next.id, layout)
                .map_err(|error| PlanError::Content(error.to_string()))?,
        );
        shown.push(next.family);
    }
    if list.is_empty() {
        return Err(PlanError::Content(
            "no programming practice material".into(),
        ));
    }
    Ok(list)
}
