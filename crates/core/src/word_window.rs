//! Bounded word-pair evidence and order statistics (#112, #113). The caller
//! supplies live rows in durable order and their measured word contexts.
//! The kernel owns eligibility, selection and comparisons.

mod lessons;
mod peers;
mod scope;
pub use cadence_kernel::transition::{
    Policy, Sample, Signal, Support, Target, Verdict, prefer, signal,
};
pub use cadence_kernel::word_coach::{Check, Exposure, Focus, Offer, Stage, slot, stage};
pub use lessons::{Lesson, Side, WordHistory, WordQuery};
pub use peers::{Comparison, OrdinaryContext};
pub use scope::{WordContext, WordMeasurement};

use std::collections::{BTreeSet, VecDeque};
use std::num::NonZeroU64;

use crate::chunks::ObservationChunk;
use crate::chunks::word_pairs::{Exclusion, Outcome, WordPair};
use crate::{CoreError, Micros, SessionId};

/// Measurement v1 retains five times the 20-opportunity support floor.
/// The clock and the older per-skill tally window do not use this limit.
pub const PAIR_CAPACITY: usize = 100;

/// One actual first opportunity. Identity order is independent of local
/// clock changes, arrival order, and the checkpoint carrying this chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordSample {
    session: SessionId,
    chunk: NonZeroU64,
    ceiling: Micros,
    pair: WordPair,
}

impl WordSample {
    /// Visit the ordered observations without cloning the surrounding chunk.
    /// Legacy totals yield no samples, even if their timed count is positive.
    ///
    /// # Errors
    /// A zero sequence is not a durable chunk identity.
    pub fn in_chunk(
        session: SessionId,
        chunk: &ObservationChunk,
    ) -> Result<impl Iterator<Item = Self> + '_, CoreError> {
        let seq = NonZeroU64::new(chunk.seq).ok_or_else(|| invalid("zero chunk sequence"))?;
        Ok(chunk.word_pairs().into_iter().flat_map(move |pairs| {
            pairs.observations().iter().map(move |pair| Self {
                session,
                chunk: seq,
                ceiling: pairs.ceiling(),
                pair: *pair,
            })
        }))
    }

    /// The measured context follows the actual shifted word, not the plan.
    ///
    /// # Errors
    /// Reject positions outside the word or without a first letter.
    pub fn context(self) -> Result<WordContext, CoreError> {
        let start = self.pair.word.start.get();
        let second = self
            .pair
            .position
            .get()
            .checked_sub(start)
            .ok_or_else(|| invalid("pair precedes word"))?;
        let last = self
            .pair
            .word
            .last
            .get()
            .checked_sub(start)
            .ok_or_else(|| invalid("invalid word length"))?;
        WordContext::from_offsets(second, last).ok_or_else(|| invalid("pair outside word"))
    }

    /// Session that owns this opportunity.
    #[must_use]
    pub const fn session(self) -> SessionId {
        self.session
    }

    /// The original observation, including served word, role and exclusion.
    #[must_use]
    pub const fn pair(self) -> WordPair {
        self.pair
    }

    /// Effective timing ceiling, not the current setting.
    #[must_use]
    pub const fn ceiling(self) -> Micros {
        self.ceiling
    }

    fn key(self) -> (SessionId, NonZeroU64, crate::TextUnitIndex) {
        (self.session, self.chunk, self.pair.position)
    }
}

fn invalid(reason: &'static str) -> CoreError {
    CoreError::InvalidIdentity {
        kind: "PairWindow",
        reason,
    }
}

/// Newest opportunities in one compatible pair, role and context. Use a
/// fresh window when rebuilding; a checkpoint retry is not a new exercise.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PairWindow(VecDeque<WordSample>);

impl PairWindow {
    /// Append one sample in durable order, evicting only the oldest when full.
    ///
    /// # Errors
    /// Refuses duplicates, out-of-order samples and mixed pair, role or ceiling
    /// **before** eviction. The caller owns the remaining scope checks.
    pub fn append(&mut self, next: WordSample) -> Result<(), CoreError> {
        if let Some(prior) = self.0.back() {
            if prior.key() >= next.key() {
                return Err(invalid("duplicate or unordered word sample"));
            }
            if prior.pair.target != next.pair.target
                || prior.pair.role != next.pair.role
                || prior.ceiling != next.ceiling
            {
                return Err(invalid("mixed word sample bucket"));
            }
        }
        if self.0.len() == PAIR_CAPACITY {
            self.0.pop_front();
        }
        self.0.push_back(next);
        Ok(())
    }

    /// The oldest eligible session is inclusive, including when a newer
    /// session did not contain this pair at all.
    pub fn retain_from(&mut self, oldest: SessionId) {
        self.0.retain(|sample| sample.session >= oldest);
    }

    /// Retained observations, oldest first, for membership and exclusions.
    pub fn samples(&self) -> impl ExactSizeIterator<Item = WordSample> + '_ {
        self.0.iter().copied()
    }

    /// Counts and unrounded gaps for this window only. Compute after eviction,
    /// off the admission path, so a session disappears with its last sample.
    ///
    /// # Errors
    /// Inconsistent order-statistic index or a count outside the kernel domain.
    pub fn distribution(&self) -> Result<Distribution, CoreError> {
        Distribution::from_outcomes(
            self.samples()
                .map(|sample| (sample.session, sample.pair.outcome)),
        )
    }
}

impl Distribution {
    /// Shared after per-direction eviction. A session can contribute attempts
    /// without contributing any timed gaps, including in a pooled peer group.
    pub(crate) fn from_outcomes(
        rows: impl Iterator<Item = (SessionId, Outcome)>,
    ) -> Result<Self, CoreError> {
        let mut sessions = BTreeSet::new();
        let mut timed_sessions = BTreeSet::new();
        let mut gaps = Vec::with_capacity(rows.size_hint().0);
        let mut attempts = 0_u32;
        let mut misses = 0_u32;
        let increment = |n: u32| {
            n.checked_add(1)
                .ok_or_else(|| invalid("pair count too wide"))
        };
        for (session, outcome) in rows {
            sessions.insert(session);
            attempts = increment(attempts)?;
            match outcome {
                Outcome::Timed(gap) => {
                    timed_sessions.insert(session);
                    gaps.push(gap);
                }
                Outcome::Excluded(Exclusion::Miss) => misses = increment(misses)?,
                Outcome::Excluded(_) => {}
            }
        }
        let count = |n| u32::try_from(n).map_err(|_wide| invalid("pair count too wide"));
        Ok(Distribution {
            attempts,
            sessions: count(sessions.len())?,
            misses,
            timed: count(gaps.len())?,
            timed_sessions: count(timed_sessions.len())?,
            gaps: quartiles(&mut gaps)?,
        })
    }
}

/// First opportunities and the independent support of the clean subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distribution {
    /// All opportunities, including misses and exclusions.
    pub attempts: u32,
    /// Distinct sessions supplying opportunities.
    pub sessions: u32,
    /// First-incorrect opportunities only.
    pub misses: u32,
    /// Clean intervals only.
    pub timed: u32,
    /// Distinct sessions contributing at least one clean interval.
    pub timed_sessions: u32,
    /// Absent when no clean gap was observed.
    pub gaps: Option<Quartiles>,
}

impl Distribution {
    /// Exact kernel input. Unrounded gaps and distinct contributors only.
    #[must_use]
    pub fn sample(self) -> Sample {
        Sample {
            attempts: Support {
                count: self.attempts,
                sessions: self.sessions,
            },
            misses: self.misses,
            clean: Support {
                count: self.timed,
                sessions: self.timed_sessions,
            },
            median_us: self.gaps.map(|q| q.median.as_us()),
        }
    }
}

/// Lower order statistics, not interpolated values or rounded milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quartiles {
    /// Lower quartile.
    pub lower: Micros,
    /// Lower median.
    pub median: Micros,
    /// Upper quartile.
    pub upper: Micros,
}

fn quartiles(gaps: &mut [Micros]) -> Result<Option<Quartiles>, CoreError> {
    gaps.sort_unstable();
    at_ranks(gaps.len(), |i| gaps.get(i).copied())
}

fn at_ranks(
    count: usize,
    lookup: impl Fn(usize) -> Option<Micros>,
) -> Result<Option<Quartiles>, CoreError> {
    let Some(last) = count.checked_sub(1) else {
        return Ok(None);
    };
    // Index floor((n − 1) × numerator / 4), never round before multiplying.
    const QUARTERS: usize = 4;
    let at = |numerator| {
        last.checked_mul(numerator)
            .and_then(|product| product.checked_div(QUARTERS))
            .and_then(&lookup)
            .ok_or_else(|| invalid("invalid quartile index"))
    };
    Ok(Some(Quartiles {
        lower: at(1)?,
        median: at(2)?,
        upper: at(3)?,
    }))
}
