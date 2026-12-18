//! Prepare an alternate words list after all ordinary RNG draws. Slot
//! admission is `word_coach::slot`; refusal preserves the existing slot.

use std::collections::{BTreeSet, VecDeque};

use cadence_core::chunks::word_pairs::Role;
use cadence_core::learning::{KeyLane, Skill, SkillKey};
use cadence_core::slots::SlotLane;
use cadence_core::word_window::{Exposure, Lesson, Offer, Stage, WordContext, slot};
use cadence_core::{TextUnitIndex, WordId, lanes};
use rand::{SeedableRng, seq::SliceRandom};

use super::{Designation, Recommendation};
use crate::corpus::WordEntry;
use crate::plan_words::block_units;
use crate::{
    Lane, LearnerModel, Phase, PlanError, PlanRng, PlannedExercise, PlannedWord, QuotaTracker,
    SessionPlan, TrainerPolicy, WordPack,
};

fn invalid(message: &str) -> PlanError {
    PlanError::Content(message.into())
}

/// The first matched occurrence in a word is its single designated pair.
/// Position is relative to the word, so earlier substitutions cannot move it.
fn position(entry: &WordEntry, selected: Recommendation) -> Option<TextUnitIndex> {
    let last = u32::try_from(entry.units.len().checked_sub(1)?).ok()?;
    (1_u32..)
        .zip(entry.units.windows(2))
        .find_map(|(second, pair)| {
            if pair == selected.comparison.target
                && WordContext::from_offsets(second, last) == Some(selected.context)
            {
                TextUnitIndex::new(second).ok()
            } else {
                None
            }
        })
}

/// Same slot requirements for previously served check and drill material.
pub(super) fn matched(
    pack: &WordPack,
    policy: &TrainerPolicy,
    selected: Recommendation,
    lesson: &Lesson,
) -> bool {
    [lesson.baseline(), lesson.drill(), lesson.follow_up()]
        .into_iter()
        .all(|side| {
            side.used().iter().all(|&id| {
                pack.word(id).is_some_and(|word| {
                    word.band == policy.learning.target_maximum_band
                        && position(word, selected).is_some()
                })
            })
        })
}

pub(super) struct Draw<'a> {
    pub policy: &'a TrainerPolicy,
    pub pack: &'a WordPack,
    pub learner: &'a LearnerModel,
    pub selected: Recommendation,
    pub lesson: &'a Lesson,
    pub stage: Stage,
    pub role: Role,
}

struct Cursor {
    pool: VecDeque<Designation>,
    planned: BTreeSet<WordId>,
    focus: SkillKey,
    adjacent: bool,
}

impl Draw<'_> {
    fn exposure(&self, cursor: &Cursor, id: WordId) -> Exposure {
        if cursor.planned.contains(&id) {
            Exposure::Planned
        } else if self.lesson.drill().used().contains(&id) {
            Exposure::Drilled
        } else if self.lesson.baseline().used().contains(&id)
            || self.lesson.follow_up().used().contains(&id)
        {
            Exposure::Checked
        } else {
            Exposure::Fresh
        }
    }

    fn cursor(&self, plan: &SessionPlan) -> Cursor {
        let target = self.selected.comparison.target;
        let [a, b] = target;
        let mut pool: Vec<_> = self
            .pack
            .words()
            .iter()
            .filter(|word| word.band == self.policy.learning.target_maximum_band)
            .filter_map(|entry| {
                Some(Designation {
                    word: entry.id,
                    target,
                    second: position(entry, self.selected)?,
                    role: self.role,
                })
            })
            .collect();
        pool.shuffle(&mut PlanRng::seed_from_u64(plan.record.seed));
        let planned = plan
            .phases
            .iter()
            .flat_map(|p| &p.exercises)
            .flat_map(|e| &e.words)
            .map(|w| w.id)
            .collect();
        Cursor {
            pool: pool.into(),
            planned,
            focus: SkillKey {
                lane: KeyLane::Main,
                skill: Skill::Bigram(a, b),
            },
            adjacent: false,
        }
    }

    fn candidate(
        &self,
        cursor: &mut Cursor,
        tracker: &QuotaTracker,
        old: PlannedWord,
        owned: u32,
    ) -> Option<Designation> {
        let lane = match old.lane {
            Lane::Target => SlotLane::Target,
            Lane::Review => SlotLane::Review,
            Lane::Broad => SlotLane::Broad,
        };
        let bound = self
            .policy
            .selection
            .maximum_candidates_per_slot
            .min(cursor.pool.len());
        for _ in 0..bound {
            let Some(candidate) = cursor.pool.pop_front() else {
                break;
            };
            let id = candidate.word;
            let exposure = self.exposure(cursor, id);
            let due = self.learner.due_words().contains(&id);
            // Fresh excludes the entire ordinary plan and every earlier draw.
            // Thus zero prior occurrences and no last exercise are exact facts.
            let admissible = tracker.word_admissible(id, old.lane, Some(FOCUS_ID))
                && self
                    .policy
                    .learning
                    .maximum_target_word_occurrences_per_session
                    > 0
                && lanes::gap_admissible(
                    false,
                    0,
                    0,
                    self.policy.learning.minimum_exercises_between_word_repeats,
                );
            if slot(
                self.stage,
                Offer {
                    lane,
                    due: due || old.due_review,
                    admissible,
                    matched: old.target_band == Some(self.policy.learning.target_maximum_band),
                    exposure,
                    adjacent: cursor.adjacent,
                    owned,
                    cap: self.policy.selection.maximum_focus_owned_target_slots,
                },
            ) {
                return Some(candidate);
            }
            // These identities cannot become fresh later in the same plan.
            if exposure == Exposure::Fresh && !due {
                cursor.pool.push_front(candidate);
                break;
            }
        }
        None
    }

    fn block(
        &self,
        cursor: &mut Cursor,
        exercise: &mut PlannedExercise,
    ) -> Result<bool, PlanError> {
        let mut tracker = QuotaTracker::new(self.policy.selection.clone());
        let mut changed = false;
        let mut owned = u32::try_from(
            exercise
                .words
                .iter()
                .filter(|w| w.focus == Some(cursor.focus))
                .count(),
        )
        .map_err(|_wide| invalid("too many focus words"))?;
        for word in &mut exercise.words {
            // Include the still-frozen suffix in the cap, excluding this slot.
            let others = owned
                .checked_sub(u32::from(word.focus == Some(cursor.focus)))
                .ok_or_else(|| invalid("focus count underflow"))?;
            let mark = self.candidate(cursor, &tracker, *word, others);
            cursor.adjacent = mark.is_some();
            if let Some(designation) = mark {
                word.id = designation.word;
                word.focus = Some(cursor.focus);
                word.designation = Some(designation);
                cursor.planned.insert(word.id);
                changed = true;
                owned = others
                    .checked_add(1)
                    .ok_or_else(|| invalid("focus count overflow"))?;
            }
            let focus = (word.focus == Some(cursor.focus)).then_some(FOCUS_ID);
            tracker
                .record(word.lane, word.id, focus)
                .map_err(|e| invalid(&e.to_string()))?;
        }
        if changed {
            exercise.units = block_units(self.pack, &exercise.words)?;
        }
        Ok(changed)
    }

    pub(super) fn prepare(
        &self,
        plan: &SessionPlan,
    ) -> Result<Option<Vec<PlannedExercise>>, PlanError> {
        let Some(words) = plan.phases.iter().find(|p| p.phase == Phase::AdaptiveWords) else {
            return Ok(None);
        };
        let mut cursor = self.cursor(plan);
        let mut alternative = words.exercises.clone();
        let mut changed = false;
        for exercise in &mut alternative {
            changed |= self.block(&mut cursor, exercise)?;
        }
        Ok(changed.then_some(alternative))
    }
}

/// Local quota identity for this one focus. Every other focus can only lose
/// slots relative to the already admitted plan, never gain a slot.
const FOCUS_ID: u64 = 0;

#[cfg(test)]
mod tests;
