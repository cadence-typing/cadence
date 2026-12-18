//! One kernel observation supplies both existing skill totals and the
//! optional within-word distribution. Repairs never revisit this path.

use cadence_core::chunks::word_pairs::{Exclusion, Outcome, WordPair};
use cadence_core::evidence::{Anchor, Insertion, Interval, Mark, Observation, observe};
use cadence_core::learning::{KeyLane, Skill, SkillKey};
use cadence_core::{CoreError, Micros, TextUnitIndex, TrainingChar};

use super::Learning;
use crate::invalid;

fn outcome(observation: Observation) -> Result<Outcome, CoreError> {
    let reason = match observation {
        Observation::Ignore => {
            return Err(invalid("missing first attempt on an adjacent position"));
        }
        Observation::Miss => Exclusion::Miss,
        Observation::Edited => Exclusion::Edit,
        Observation::Break => Exclusion::Break,
        Observation::Gap(interval) => match interval {
            Interval::Timed(us) => return Ok(Outcome::Timed(Micros::from_us(us))),
            Interval::Error => return Err(invalid("incorrect transition admitted for timing")),
            Interval::NoAnchor => Exclusion::NoAnchor,
            Interval::NotAdjacent => Exclusion::NotAdjacent,
            Interval::CrossesPause => Exclusion::Pause,
            Interval::Unresolved => Exclusion::Tie,
            Interval::Backward => Exclusion::Backward,
            Interval::AboveCeiling => Exclusion::AboveCeiling,
        },
    };
    Ok(Outcome::Excluded(reason))
}

impl Learning {
    pub(crate) fn first_attempt(
        &mut self,
        target: &[TrainingChar],
        key: Insertion,
        lane: KeyLane,
    ) -> Result<(), CoreError> {
        let unit = *target
            .get(key.position)
            .ok_or_else(|| invalid("first attempt beyond target"))?;
        if self.code.is_none() {
            self.evidence.observe_skill(
                SkillKey {
                    lane,
                    skill: Skill::Unit(unit),
                },
                !key.matched,
                None,
            )?;
        }
        if let Some(&prior) = key.position.checked_sub(1).and_then(|p| target.get(p)) {
            let result = outcome(observe(
                key,
                self.mark,
                self.adaptation.hesitation_ceiling.as_us(),
            ))?;
            if let Some(code) = &mut self.code {
                code.push(key.position, result)?;
            } else {
                let gap = match result {
                    Outcome::Timed(gap) => Some(gap),
                    Outcome::Excluded(_) => None,
                };
                self.evidence.observe_skill(
                    SkillKey {
                        lane,
                        skill: Skill::Bigram(prior, unit),
                    },
                    result == Outcome::Excluded(Exclusion::Miss),
                    gap,
                )?;
                self.record_pair(key.position, [prior, unit], result)?;
            }
        }
        self.mark = if key.matched {
            Anchor::First(Mark {
                present: true,
                position: key.position,
                active_us: key.active_us,
                segment: key.segment,
            })
        } else {
            Anchor::Break
        };
        Ok(())
    }

    fn record_pair(
        &mut self,
        offset: usize,
        target: [TrainingChar; 2],
        outcome: Outcome,
    ) -> Result<(), CoreError> {
        let Some(batch) = self.pairs.as_mut() else {
            return Ok(());
        };
        // The ordered span table was built from the post-substitution target.
        // A space or apostrophe still belongs in legacy totals, not this feed.
        if !target.iter().all(|unit| unit.get().is_ascii_lowercase()) {
            return Ok(());
        }
        let position = TextUnitIndex::new(
            u32::try_from(offset).map_err(|_wide| invalid("pair position too large"))?,
        )?;
        let index = self
            .words
            .partition_point(|slot| slot.served.last < position);
        let slot = self
            .words
            .get(index)
            .ok_or_else(|| invalid("pair outside word slots"))?;
        batch.push(WordPair {
            position,
            target,
            word: slot.served,
            role: slot.role_at(position),
            outcome,
        })
    }
}
