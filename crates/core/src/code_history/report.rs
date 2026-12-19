//! Descriptive Progress projections (#126), computed once on a startup read.
use super::{Direction, History, invalid};
use crate::code::{Mode, Role};
use crate::progress::Track;
use crate::retirement::Item;
use crate::word_window::{Distribution, Support, Verdict};
use crate::{CoreError, Layout};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

/// One language and entry point on the active layout and bank revisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    /// Language-specific track.
    pub track: Track,
    /// Daily or standalone pack, never combined.
    pub mode: Mode,
    /// Effective layout.
    pub layout: Layout,
    /// Live sessions visited, including incompatible and unfinished ones.
    pub visited: usize,
    /// Configured maximum live sessions in the source window.
    pub horizon: NonZeroUsize,
    /// Support required on each side of a comparison.
    pub minimum: Support,
    /// A restore invalidates future freshness, not prior scores.
    pub restored: bool,
    /// Current catalog directions, sorted by context and pair.
    pub rows: Vec<PairReport>,
}

/// One actual context and direction; no content strings or identities escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairReport {
    /// Matched authored context and ordered pair.
    pub direction: Direction,
    /// Mixed opportunities only, never targeted or contrast examples.
    pub mixed: Distribution,
    /// First opportunities on the pre-drill side.
    pub before: Distribution,
    /// Teaching only.
    pub drill: Distribution,
    /// First opportunities on the follow-up side.
    pub later: Distribution,
    /// Same matched-check decision used by the coach.
    pub verdict: Verdict,
    /// Current check IDs across both roles, not a matched capacity.
    pub reserved: usize,
    /// IDs in the profile ledger, even after a lost acknowledgement.
    pub retired: usize,
}

impl History {
    /// Prepare a bounded scope. A repeated pair in one reserved snippet is
    /// still one identity. Count IDs globally, never as completed checks.
    /// # Errors
    /// A bad count, unsupported scope or inconsistent distribution.
    pub fn report(
        &self,
        visited: usize,
        minimum: Support,
        retired: &BTreeSet<Item>,
        restored: bool,
    ) -> Result<Scope, CoreError> {
        if visited > self.query.sessions.get() || self.query.mode == Mode::Track {
            return Err(invalid("invalid progress window"));
        }
        let mut inventory = BTreeMap::new();
        for (id, entry) in &self.query.entries {
            let pairs: BTreeSet<_> = entry.positions.values().copied().collect();
            for units in pairs {
                let key = Direction {
                    context: entry.context,
                    units,
                };
                let counts = inventory.entry(key).or_insert((0_usize, 0_usize));
                if entry.role != Role::Practice {
                    counts.0 = counts
                        .0
                        .checked_add(1)
                        .ok_or_else(|| invalid("check inventory overflow"))?;
                    if retired.contains(*id) {
                        counts.1 = counts
                            .1
                            .checked_add(1)
                            .ok_or_else(|| invalid("retired inventory overflow"))?;
                    }
                }
            }
        }
        let mut rows = Vec::with_capacity(inventory.len());
        let empty = Default::default();
        for (direction, (reserved, used)) in inventory {
            let lesson = self.lesson(direction).unwrap_or(&empty);
            let mixed = Distribution::from_outcomes(
                self.mixed.get(&direction).into_iter().flatten().copied(),
            )?;
            rows.push(PairReport {
                direction,
                mixed,
                before: lesson.baseline.distribution()?,
                drill: lesson.drill.distribution()?,
                later: lesson.follow_up.distribution()?,
                verdict: lesson.compare(minimum)?,
                reserved,
                retired: used,
            });
        }
        Ok(Scope {
            track: self.query.track(),
            mode: self.query.mode,
            layout: self.query.layout,
            visited,
            horizon: self.query.sessions,
            minimum,
            restored,
            rows,
        })
    }
}
