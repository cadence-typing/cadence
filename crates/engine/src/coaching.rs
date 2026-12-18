//! Today and Progress share one frozen report. The opt-in swaps prepared
//! word exercises, not the budget, scorer, pace, probe or learner record.

use std::sync::Arc;

use cadence_core::CoreError;
use cadence_core::chunks::word_pairs::Role;
pub use cadence_trainer::coaching::{Finding, Next, Reason, Recommendation, Report};
use cadence_trainer::{Phase, PlannedExercise};

use crate::{Engine, invalid};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Choice {
    pub(super) report: Arc<Report>,
    alternative: Alternative,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Alternative {
    ReadOnly,
    Offered(Vec<PlannedExercise>),
    Selected(Vec<PlannedExercise>),
}

impl Engine {
    /// Attach the daily comparison after ordinary plan validation. Only the
    /// words list may differ; an empty alternative cannot be offered.
    ///
    /// # Errors
    /// Refuses mismatched reports, roles, exercise kinds, counts and bounds.
    pub fn with_pair_report(
        mut self,
        report: Report,
        prepared: Option<Vec<PlannedExercise>>,
    ) -> Result<Self, CoreError> {
        match (report.finding, &prepared) {
            (
                Some(Finding {
                    selected,
                    next: Next::Practise { role, .. },
                }),
                Some(exercises),
            ) => {
                let ordinary = self
                    .plan
                    .phases
                    .iter()
                    .find(|p| p.phase == Phase::AdaptiveWords)
                    .ok_or_else(|| invalid("missing adaptive words phase"))?;
                if exercises.len() != ordinary.exercises.len() || role == Role::Ordinary {
                    return Err(invalid("inconsistent coaching plan"));
                }
                let mut marked = false;
                for (exercise, prior) in exercises.iter().zip(&ordinary.exercises) {
                    Self::validate_exercise(exercise, Phase::AdaptiveWords)?;
                    if exercise.words.len() != prior.words.len() {
                        return Err(invalid("changed word count"));
                    }
                    for (slot, old) in exercise.words.iter().zip(&prior.words) {
                        if let Some(mark) = slot.designation {
                            if mark.role != role
                                || mark.target != selected.comparison.target
                                || mark.word != slot.id
                                || slot.lane != cadence_trainer::Lane::Target
                                || old.lane != slot.lane
                                || old.target_band != slot.target_band
                                || old.due_review
                                || slot.due_review
                            {
                                return Err(invalid("inconsistent lesson designation"));
                            }
                            marked = true;
                        } else if slot != old {
                            return Err(invalid("unmarked word changed"));
                        }
                    }
                }
                if !marked {
                    return Err(invalid("empty word lesson"));
                }
            }
            (
                Some(Finding {
                    next: Next::Practise { .. },
                    ..
                }),
                None,
            )
            | (_, Some(_)) => return Err(invalid("missing or unexpected practice material")),
            (None | Some(_), None) => {}
        }
        let alternative = prepared.map_or(Alternative::ReadOnly, Alternative::Offered);
        self.coaching = Some(Choice {
            report: Arc::new(report),
            alternative,
        });
        Ok(self)
    }

    pub(super) fn can_practise_pair(&self) -> bool {
        self.coaching
            .as_ref()
            .is_some_and(|choice| matches!(choice.alternative, Alternative::Offered(_)))
    }

    pub(super) fn accept_pair(&mut self) -> Result<(), CoreError> {
        let choice = self
            .coaching
            .as_mut()
            .ok_or_else(|| invalid("no pair report"))?;
        let words = self
            .plan
            .phases
            .iter_mut()
            .find(|p| p.phase == Phase::AdaptiveWords)
            .ok_or_else(|| invalid("missing adaptive words"))?;
        let Alternative::Offered(prepared) = &mut choice.alternative else {
            return Err(invalid("no prepared practice"));
        };
        std::mem::swap(&mut words.exercises, prepared);
        choice.alternative = Alternative::Selected(std::mem::take(prepared));
        Ok(())
    }

    /// On the first cycle wrap, never issue a second labelled opportunity.
    pub(super) fn restore_ordinary_words(&mut self) {
        if let Some(phase) = self.plan.phases.get_mut(self.phase_index)
            && phase.phase == Phase::AdaptiveWords
            && let Some(choice) = self.coaching.as_mut()
            && let Alternative::Selected(original) = &mut choice.alternative
        {
            // Keep both allocations alive until teardown, even on this key.
            std::mem::swap(&mut phase.exercises, original);
        }
    }
}
