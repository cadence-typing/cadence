//! Actual word spans are resolved once, after the reinforcement queue has
//! substituted its words. Never use offsets from the pre-substitution text.

use cadence_core::chunks::word_pairs::{Role, ServedWord};
use cadence_core::learning::SkillKey;
use cadence_core::{CoreError, TextUnitIndex, TrainingChar};
use cadence_trainer::{Lane, PlannedWord};

use crate::invalid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenWord {
    pub(crate) served: ServedWord,
    pub(crate) lane: Lane,
    pub(crate) focus: Option<SkillKey>,
    pub(crate) due_review: bool,
    designation: Option<(TextUnitIndex, Role)>,
}

fn position(offset: usize) -> Result<TextUnitIndex, CoreError> {
    TextUnitIndex::new(u32::try_from(offset).map_err(|_wide| invalid("word offset too large"))?)
}

fn bind(
    slot: &PlannedWord,
    piece: &[TrainingChar],
    start: usize,
) -> Result<Option<(TextUnitIndex, Role)>, CoreError> {
    let Some(mark) = slot.designation else {
        return Ok(None);
    };
    let second = usize::try_from(mark.second.get()).map_err(|_wide| invalid("lesson offset"))?;
    let actual = second
        .checked_sub(1)
        .and_then(|first| piece.get(first..=second));
    if mark.word != slot.id
        || mark.role == Role::Ordinary
        || actual != Some(mark.target.as_slice())
        || !mark
            .target
            .iter()
            .all(|unit| unit.get().is_ascii_lowercase())
    {
        return Err(invalid("lesson does not match served word"));
    }
    let absolute = start
        .checked_add(second)
        .ok_or_else(|| invalid("lesson position overflow"))?;
    Ok(Some((position(absolute)?, mark.role)))
}

impl OpenWord {
    pub(super) fn role_at(self, position: TextUnitIndex) -> Role {
        self.designation
            .filter(|(at, _)| *at == position)
            .map_or(Role::Ordinary, |(_, role)| role)
    }

    /// Delimit by the same single spaces the word planner and substitution
    /// code emit. Plain exercises without corpus IDs have no word slots.
    pub(super) fn resolve(
        slots: &[PlannedWord],
        target: &[TrainingChar],
    ) -> Result<Vec<Self>, CoreError> {
        if slots.is_empty() {
            return Ok(Vec::new());
        }
        let mut pieces = target.split(|unit| unit.get() == ' ');
        let mut start = 0_usize;
        let mut words = Vec::with_capacity(slots.len());
        for slot in slots {
            let piece = pieces
                .next()
                .filter(|word| !word.is_empty())
                .ok_or_else(|| invalid("word slot without a word"))?;
            let end = start
                .checked_add(piece.len())
                .ok_or_else(|| invalid("word span overflow"))?;
            let last = end
                .checked_sub(1)
                .ok_or_else(|| invalid("empty word span"))?;
            words.push(Self {
                served: ServedWord {
                    id: slot.id,
                    start: position(start)?,
                    last: position(last)?,
                },
                lane: slot.lane,
                focus: slot.focus,
                due_review: slot.due_review,
                designation: bind(slot, piece, start)?,
            });
            start = end
                .checked_add(1)
                .ok_or_else(|| invalid("word boundary overflow"))?;
        }
        if pieces.next().is_some() {
            return Err(invalid("word outside planned slots"));
        }
        Ok(words)
    }

    pub(crate) fn units(self, target: &[TrainingChar]) -> Option<&[TrainingChar]> {
        let start = usize::try_from(self.served.start.get()).ok()?;
        let last = usize::try_from(self.served.last.get()).ok()?;
        target.get(start..=last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::Learning;
    use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
    use cadence_core::{Layout, Micros, WordId, validate_target};
    use cadence_trainer::{Adaptation, ExerciseKind, PlannedExercise};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn slot(id: u64, lane: Lane) -> Result<PlannedWord, CoreError> {
        Ok(PlannedWord {
            id: WordId::new(id)?,
            lane,
            focus: None,
            due_review: false,
            target_band: None,
            designation: None,
        })
    }

    #[test]
    fn longer_reinforcement_shifts_the_next_word_not_its_identity() -> TestResult {
        let mut learning = Learning::new(
            SessionLearning::new(PlanRecord {
                seed: 7,
                mode: PlannerMode::Adaptive,
                focus: vec![],
            }),
            Adaptation {
                hesitation_ceiling: Micros::from_us(1_500_000),
                reinforcement_capacity: 8,
                reinforcements_per_word: 1,
                numeric_gap_entries: 0,
            },
        );
        let mut plan =
            PlannedExercise::plain(validate_target("go home", Layout::Us)?, ExerciseKind::Words);
        plan.words = vec![slot(1, Lane::Review)?, slot(2, Lane::Target)?];
        learning.enqueue(WordId::new(3)?, validate_target("follow", Layout::Us)?);
        let units = learning.open(&plan, cadence_trainer::Phase::AdaptiveWords)?;
        assert_eq!(units, validate_target("follow home", Layout::Us)?);
        let [first, second] = learning.words.as_slice() else {
            return Err("expected two words".into());
        };
        assert_eq!(
            first.served,
            ServedWord {
                id: WordId::new(3)?,
                start: position(0)?,
                last: position(5)?
            }
        );
        assert_eq!(
            second.served,
            ServedWord {
                id: WordId::new(2)?,
                start: position(7)?,
                last: position(10)?
            }
        );
        assert_eq!(
            second.units(&units),
            Some(validate_target("home", Layout::Us)?.as_slice())
        );
        assert_eq!(plan.words, [slot(1, Lane::Review)?, slot(2, Lane::Target)?]);
        assert_eq!(
            learning.open(&plan, cadence_trainer::Phase::AdaptiveWords)?,
            plan.units
        );
        assert_eq!(learning.words[1].served.start, position(3)?);
        Ok(())
    }

    #[test]
    fn invalid_lesson_never_binds_a_nearby_opportunity() -> TestResult {
        use cadence_trainer::coaching::Designation;
        let target = validate_target("these", Layout::Us)?;
        let mut planned = slot(7, Lane::Target)?;
        let mark = Designation {
            word: planned.id,
            second: position(1)?,
            target: [target[0], target[1]],
            role: Role::Baseline,
        };
        for designation in [
            Designation {
                word: WordId::new(8)?,
                ..mark
            },
            Designation {
                second: position(0)?,
                ..mark
            },
            Designation {
                second: position(2)?,
                ..mark
            },
            Designation {
                second: position(5)?,
                ..mark
            },
            Designation {
                role: Role::Ordinary,
                ..mark
            },
        ] {
            planned.designation = Some(designation);
            assert!(OpenWord::resolve(&[planned], &target).is_err());
        }
        Ok(())
    }

    #[test]
    fn malformed_slot_boundaries_never_guess_an_id() -> TestResult {
        let slots = [slot(1, Lane::Broad)?, slot(2, Lane::Target)?];
        for text in ["word", "a b c", "a  b"] {
            let units = validate_target(text, Layout::Us)?;
            assert!(OpenWord::resolve(&slots, &units).is_err());
        }
        Ok(())
    }
}
