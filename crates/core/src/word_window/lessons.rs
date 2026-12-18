//! Rebuild-only word evidence. Lesson exposure is a set of corpus identities,
//! not a second, unbounded copy of the observed opportunities.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

use cadence_kernel::transition::{Checks, Support, Verdict, verdict};

use super::{OrdinaryContext, PairWindow, WordContext, WordMeasurement, WordSample, invalid};
use crate::chunks::word_pairs::Role;
use crate::progress::SessionProgress;
use crate::{CoreError, SessionId, TrainingChar, UtcDay, WordId};

/// Rebuilt at startup, never updated by a renderer or during practice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordHistory {
    query: WordQuery,
    ordinary: BTreeMap<WordContext, OrdinaryContext>,
    lessons: BTreeMap<(WordContext, [TrainingChar; 2]), Lesson>,
}

/// Exact identities required for a single rebuild.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordQuery {
    /// Full current corpus, layout and effective measurement policy.
    pub measurement: WordMeasurement,
    /// Distinct word IDs in the active pack, bounding exposure per role.
    pub vocabulary: NonZeroUsize,
    /// Learner horizon, not the wider prose non-repeat horizon.
    pub sessions: NonZeroUsize,
}

impl WordHistory {
    /// Start an empty rebuild with one fixed measurement identity.
    #[must_use]
    pub const fn new(query: WordQuery) -> Self {
        Self {
            query,
            ordinary: BTreeMap::new(),
            lessons: BTreeMap::new(),
        }
    }

    /// Inputs the entire rebuild is bound to.
    #[must_use]
    pub const fn query(&self) -> &WordQuery {
        &self.query
    }

    /// Add one live sample to its own context, direction and role. Supply the
    /// measured context, not the context of a proposed lesson. Incompatible
    /// or interrupted rows take no space in a learning window.
    ///
    /// # Errors
    /// Refuses inconsistent word/receipt order, date, or exposure capacity.
    /// Discard the entire partial rebuild on failure.
    pub fn append_live(
        &mut self,
        progress: &SessionProgress,
        sample: WordSample,
        context: WordContext,
    ) -> Result<(), CoreError> {
        let pair = sample.pair();
        if !self
            .query
            .measurement
            .accepts_live(progress, sample, context, context, pair.role)
        {
            return Ok(());
        }
        let key = (context, pair.target);
        let side = match pair.role {
            Role::Ordinary => return self.ordinary.entry(context).or_default().append(sample),
            Role::Baseline => &mut self.lessons.entry(key).or_default().baseline,
            Role::Drill => &mut self.lessons.entry(key).or_default().drill,
            Role::FollowUp => &mut self.lessons.entry(key).or_default().follow_up,
        };
        let day = UtcDay::from_days_since_epoch(progress.day)?;
        side.append(sample, day, self.query.vocabulary)
    }

    /// Only ordinary opportunities enter the weak-pair comparison.
    #[must_use]
    pub const fn ordinary(&self) -> &BTreeMap<WordContext, OrdinaryContext> {
        &self.ordinary
    }

    /// The recorded lesson for this exact direction and context, if any.
    #[must_use]
    pub fn lesson(&self, context: WordContext, target: [TrainingChar; 2]) -> Option<&Lesson> {
        self.lessons.get(&(context, target))
    }
}

/// Completed observations in one role, plus the horizon-wide set of used IDs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Side {
    window: PairWindow,
    used: BTreeSet<WordId>,
    first: Option<SessionId>,
    last: Option<(SessionId, UtcDay)>,
    earliest_day: Option<UtcDay>,
}

impl Side {
    fn append(
        &mut self,
        sample: WordSample,
        day: UtcDay,
        vocabulary: NonZeroUsize,
    ) -> Result<(), CoreError> {
        let id = sample.pair().word.id;
        if self.used.len() >= vocabulary.get() && !self.used.contains(&id) {
            return Err(invalid("more distinct lesson words than corpus entries"));
        }
        self.window.append(sample)?;
        self.used.insert(id);
        self.first.get_or_insert(sample.session());
        self.last = Some((sample.session(), day));
        self.earliest_day = Some(self.earliest_day.map_or(day, |old| old.min(day)));
        Ok(())
    }

    /// Retained, bounded opportunity window. Exposure outlives eviction.
    #[must_use]
    pub const fn window(&self) -> &PairWindow {
        &self.window
    }

    /// Actual designated words in this role within the learner horizon.
    #[must_use]
    pub const fn used(&self) -> &BTreeSet<WordId> {
        &self.used
    }

    fn before(&self, next: &Self) -> bool {
        matches!((self.last, next.first), (Some((last, _)), Some(first)) if last < first)
    }
}

/// Evidence for one lesson identity. Never use drill repetitions as checks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lesson {
    baseline: Side,
    drill: Side,
    follow_up: Side,
}

impl Lesson {
    /// Pre-drill check.
    #[must_use]
    pub const fn baseline(&self) -> &Side {
        &self.baseline
    }

    /// Teaching material, not a source of transfer evidence.
    #[must_use]
    pub const fn drill(&self) -> &Side {
        &self.drill
    }

    /// Post-drill check.
    #[must_use]
    pub const fn follow_up(&self) -> &Side {
        &self.follow_up
    }

    /// Last completed drill strictly after the baseline in durable order.
    #[must_use]
    pub fn drill_day(&self) -> Option<UtcDay> {
        self.drill
            .last
            .filter(|_| self.baseline.before(&self.drill))
            .map(|(_, day)| day)
    }

    /// Apply the shared check decision. The caller validates actual corpus
    /// membership and familiarity against the active pack. A later session
    /// ID does not imply a later local day, or vice versa.
    ///
    /// # Errors
    /// Refuses malformed or unrepresentable distributions.
    pub fn compare(&self, material_matches: bool, minimum: Support) -> Result<Verdict, CoreError> {
        let (Some(drill), Some(follow_up)) = (self.drill_day(), self.follow_up.earliest_day) else {
            return Ok(Verdict::Unavailable);
        };
        let checks = Checks {
            matched: material_matches && self.drill.before(&self.follow_up),
            disjoint: self.baseline.used.is_disjoint(&self.drill.used)
                && self.baseline.used.is_disjoint(&self.follow_up.used)
                && self.drill.used.is_disjoint(&self.follow_up.used),
            drill_day: drill.days_since_epoch(),
            follow_up_day: follow_up.days_since_epoch(),
        };
        Ok(verdict(
            self.baseline.window.distribution()?.sample(),
            self.follow_up.window.distribution()?.sample(),
            checks,
            minimum,
        ))
    }
}
