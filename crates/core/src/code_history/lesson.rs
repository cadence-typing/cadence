//! Separate matched checks and teaching for one directed code target.
use super::{
    Bands, CoreError, Distribution, Outcome, PAIR_CAPACITY, Purpose, SessionId, UtcDay, invalid,
};
use cadence_kernel::transition::{Checks, Support, Verdict, verdict};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sample {
    pub session: SessionId,
    pub day: UtcDay,
    pub id: &'static str,
    pub bands: Bands,
    pub outcome: Outcome,
}

/// Newest measurements of one role, isolated by actual material.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Side(VecDeque<Sample>);
impl Side {
    /// All first attempts and independent clean support.
    /// # Errors
    /// Inconsistent counts or ranks.
    pub fn distribution(&self) -> Result<Distribution, CoreError> {
        Distribution::from_outcomes(self.0.iter().map(|s| (s.session, s.outcome)))
    }
    /// Exact multiset of matched bands, not a mean length or symbol count.
    /// # Errors
    /// Reject count overflow.
    pub fn bands(&self) -> Result<BTreeMap<Bands, usize>, CoreError> {
        let mut counts = BTreeMap::new();
        for sample in &self.0 {
            let n = counts.entry(sample.bands).or_insert(0_usize);
            *n = n
                .checked_add(1)
                .ok_or_else(|| invalid("band count overflow"))?;
        }
        Ok(counts)
    }
    fn before(&self, next: &Self) -> bool {
        self.0
            .back()
            .zip(next.0.front())
            .is_some_and(|(a, b)| a.session < b.session)
    }
}

/// Only the initial reached occurrence of a targeted exercise is measured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lesson {
    /// Before teaching.
    pub baseline: Side,
    /// Teaching examples; never a transfer check.
    pub drill: Side,
    /// Independent later check.
    pub follow_up: Side,
}
impl Lesson {
    pub(super) fn append(&mut self, purpose: Purpose, sample: Sample) -> Result<(), CoreError> {
        let side = match purpose {
            Purpose::Mixed | Purpose::Contrast => return Err(invalid("non-target lesson")),
            Purpose::Drill(_) => &mut self.drill,
            Purpose::Baseline(_) => &mut self.baseline,
            Purpose::FollowUp(_) => &mut self.follow_up,
        };
        if side.0.len() == PAIR_CAPACITY {
            side.0.pop_front();
        }
        side.0.push_back(sample);
        Ok(())
    }
    /// Only subsequent completed training qualifies as a drill.
    #[must_use]
    pub fn drill_day(&self) -> Option<UtcDay> {
        self.drill
            .0
            .back()
            .filter(|_| self.baseline.before(&self.drill))
            .map(|s| s.day)
    }
    /// The same guarded comparison as for words. Session order and local
    /// day order are independent; rollback is never a later day.
    /// # Errors
    /// Inconsistent counts or ranks.
    pub fn compare(&self, minimum: Support) -> Result<Verdict, CoreError> {
        let (Some(drill), Some(later)) = (
            self.drill_day(),
            self.follow_up.0.iter().map(|s| s.day).min(),
        ) else {
            return Ok(Verdict::Unavailable);
        };
        let disjoint = |a: &Side, b: &Side| a.0.iter().all(|x| b.0.iter().all(|y| x.id != y.id));
        let facts = Checks {
            matched: self.drill.before(&self.follow_up)
                && self.baseline.bands()? == self.follow_up.bands()?,
            disjoint: disjoint(&self.baseline, &self.follow_up)
                && disjoint(&self.baseline, &self.drill)
                && disjoint(&self.drill, &self.follow_up),
            drill_day: drill.days_since_epoch(),
            follow_up_day: later.days_since_epoch(),
        };
        Ok(verdict(
            self.baseline.distribution()?.sample(),
            self.follow_up.distribution()?.sample(),
            facts,
            minimum,
        ))
    }
}
