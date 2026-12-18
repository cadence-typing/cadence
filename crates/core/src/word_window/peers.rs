//! One sort per comparable context, not one sort per directed pair.
//! No thresholds, eligibility decisions or ranking in this adapter.

use std::collections::{BTreeMap, BTreeSet};

use super::{Distribution, PairWindow, WordSample, at_ranks, invalid};
use crate::chunks::word_pairs::{Exclusion, Outcome, Role};
use crate::{CoreError, Micros, SessionId, TrainingChar};

type Pair = [TrainingChar; 2];

/// One already matched context: the caller supplies layout, content, policy
/// and length/position identity. Each pair has its own eviction boundary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrdinaryContext {
    windows: BTreeMap<Pair, PairWindow>,
}

/// The peer side excludes **all** retained opportunities for this direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comparison {
    /// Ordered target letters.
    pub target: Pair,
    /// Candidate's own retained opportunities.
    pub observed: Distribution,
    /// Pooled opportunities for other directions, including the reverse.
    pub peers: Distribution,
}

impl OrdinaryContext {
    /// Add an ordinary sample to its bounded directed window.
    ///
    /// # Errors
    /// Refuses lesson roles, mixed ceilings and invalid durable order.
    pub fn append(&mut self, next: WordSample) -> Result<(), CoreError> {
        if next.pair().role != Role::Ordinary {
            return Err(invalid("lesson observation in ordinary context"));
        }
        if let Some(first) = self
            .windows
            .values()
            .next()
            .and_then(|w| w.samples().next())
            && first.ceiling() != next.ceiling()
        {
            return Err(invalid("mixed context ceilings"));
        }
        self.windows
            .entry(next.pair().target)
            .or_default()
            .append(next)
    }

    /// Derive the two sides after all evictions, in stable pair order.
    ///
    /// # Errors
    /// Reject count overflow or inconsistent gap ranks.
    pub fn comparisons(&self) -> Result<Vec<Comparison>, CoreError> {
        let mut pool = Pool::default();
        for sample in self.windows.values().flat_map(PairWindow::samples) {
            pool.include(sample)?;
        }
        pool.gaps.sort_unstable();
        let mut locations = BTreeMap::<Pair, Vec<usize>>::new();
        for (index, &(_, pair)) in pool.gaps.iter().enumerate() {
            locations.entry(pair).or_default().push(index);
        }
        self.windows
            .iter()
            .map(|(&target, window)| {
                let observed = window.distribution()?;
                let skipped = locations.get(&target).map_or(&[][..], Vec::as_slice);
                let peers = pool.excluding(target, observed, skipped)?;
                Ok(Comparison {
                    target,
                    observed,
                    peers,
                })
            })
            .collect()
    }
}

/// Per session, how many different directions contributed? Both axes use
/// this independently: a session can supply peer attempts but no peer gaps.
#[derive(Default)]
struct Contributors(BTreeMap<SessionId, BTreeSet<Pair>>);

impl Contributors {
    fn include(&mut self, sample: WordSample) {
        self.0
            .entry(sample.session())
            .or_default()
            .insert(sample.pair().target);
    }

    fn excluding(&self, pair: Pair) -> Result<u32, CoreError> {
        count(
            self.0
                .values()
                .filter(|set| set.len() > 1 || !set.contains(&pair))
                .count(),
        )
    }
}

#[derive(Default)]
struct Pool {
    attempts: u32,
    misses: u32,
    sessions: Contributors,
    clean: Contributors,
    gaps: Vec<(Micros, Pair)>,
}

fn count(value: usize) -> Result<u32, CoreError> {
    u32::try_from(value).map_err(|_wide| invalid("peer count too wide"))
}

impl Pool {
    fn include(&mut self, sample: WordSample) -> Result<(), CoreError> {
        let increment = |value: u32| value.checked_add(1).ok_or_else(|| invalid("peer overflow"));
        self.attempts = increment(self.attempts)?;
        self.sessions.include(sample);
        match sample.pair().outcome {
            Outcome::Timed(gap) => {
                self.clean.include(sample);
                self.gaps.push((gap, sample.pair().target));
            }
            Outcome::Excluded(Exclusion::Miss) => self.misses = increment(self.misses)?,
            Outcome::Excluded(_) => {}
        }
        Ok(())
    }

    fn excluding(
        &self,
        target: Pair,
        own: Distribution,
        skipped: &[usize],
    ) -> Result<Distribution, CoreError> {
        let subtract = |total: u32, n| {
            total
                .checked_sub(n)
                .ok_or_else(|| invalid("invalid peer total"))
        };
        let retained = self
            .gaps
            .len()
            .checked_sub(skipped.len())
            .ok_or_else(|| invalid("invalid gap count"))?;
        Ok(Distribution {
            attempts: subtract(self.attempts, own.attempts)?,
            sessions: self.sessions.excluding(target)?,
            misses: subtract(self.misses, own.misses)?,
            timed: count(retained)?,
            timed_sessions: self.clean.excluding(target)?,
            gaps: at_ranks(retained, |mut rank| {
                // Each skipped position at or before the current rank pushes
                // it right by one. Tied gaps remain separate observations.
                for &index in skipped {
                    if index > rank {
                        break;
                    }
                    rank = rank.checked_add(1)?;
                }
                self.gaps.get(rank).map(|&(gap, _)| gap)
            })?,
        })
    }
}
