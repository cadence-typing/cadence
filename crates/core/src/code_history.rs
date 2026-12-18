//! Authored programming evidence. The startup reader owns the exact catalog;
//! neither stored text nor an ordinary skill total can supply a direction.

use crate::chunks::{
    ObservationChunk,
    code_pairs::{CodePairs, Purpose, Revision},
    word_pairs::Outcome,
};
use crate::code::{Language, Mode, Pair, Role};
use crate::comparison::{layout_code, track_bit};
use crate::progress::{ContentClass, ProgressStatus, SessionProgress, Track};
use crate::word_window::{Distribution, PAIR_CAPACITY};
use crate::{ContentDigest, CoreError, Layout, Micros, SessionId, TextUnitIndex, UtcDay};
use cadence_kernel::code_coach::{Cohort, compatible};
use cadence_kernel::transition::{Origin, Scope};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::num::{NonZeroU64, NonZeroUsize};

mod lesson;
mod report;
pub use lesson::{Lesson, Side};
pub use report::{PairReport, Scope as ProgressScope};

fn invalid(reason: &'static str) -> CoreError {
    CoreError::InvalidIdentity {
        kind: "programming history",
        reason,
    }
}

/// V1 corpus-matching bands, not a difficulty score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bands {
    /// Decoded length band.
    pub length: usize,
    /// ASCII punctuation count band.
    pub symbols: usize,
}
impl Bands {
    /// Same floor buckets as tools/corpus/check_code.py::band.
    #[must_use]
    pub fn of(text: &str) -> Self {
        const UNITS_PER_BAND: usize = 10;
        const SYMBOLS_PER_BAND: usize = 5;
        let symbols = text.bytes().filter(u8::is_ascii_punctuation).count();
        Self {
            length: text.len().div_euclid(UNITS_PER_BAND),
            symbols: symbols.div_euclid(SYMBOLS_PER_BAND),
        }
    }
}

/// Stable comparison identity within one language, mode and revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Direction {
    /// Authored context, never derived from user input.
    pub context: &'static str,
    /// Declared ASCII target in typing order.
    pub units: [u8; 2],
}
impl Direction {
    /// Exact ordered predicate input.
    #[must_use]
    pub const fn pair(self) -> Pair {
        let [first, second] = self.units;
        Pair { first, second }
    }
}

/// Derived before practice from the verified, decoded offline bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Actual bank role.
    pub role: Role,
    /// Authored context.
    pub context: &'static str,
    /// Matched-set identity.
    pub bands: Bands,
    /// Inclusive decoded end.
    pub last: TextUnitIndex,
    /// Declared directions only, keyed by the second decoded position.
    pub positions: BTreeMap<TextUnitIndex, [u8; 2]>,
}

/// Immutable comparison scope and the complete metadata index for one read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    /// All three exact file digests and the selected language.
    pub revision: Revision,
    /// Entries by language-prefixed stable ID; no program text.
    pub entries: BTreeMap<&'static str, Entry>,
    /// Actual effective layout.
    pub layout: Layout,
    /// Daily or standalone pack.
    pub mode: Mode,
    /// Effective policy revision.
    pub policy: ContentDigest,
    /// Timing policy in force at collection.
    pub ceiling: Micros,
    /// Learner horizon in live sessions of this mode and language.
    pub sessions: NonZeroUsize,
}

impl Query {
    /// The dedicated track, never the legacy prose track of a plain pack.
    #[must_use]
    pub const fn track(&self) -> Track {
        match self.revision.language {
            Language::Rust => Track::CodeRust,
            Language::Shell => Track::CodeShell,
        }
    }

    fn accepts(&self, progress: &SessionProgress, track: Track, rows: &CodePairs) -> bool {
        let actual = rows.revision();
        let mode = match progress.content_class {
            ContentClass::Code => Mode::Pack,
            ContentClass::Standard | ContentClass::Operators => Mode::Daily,
            ContentClass::Imported => return false,
        };
        let origin = match progress.status {
            ProgressStatus::Completed
                if progress
                    .tracks
                    .iter()
                    .any(|row| row.track == track && row.first_attempted > 0) =>
            {
                Origin::Complete
            }
            ProgressStatus::Completed => Origin::Outside,
            ProgressStatus::Running | ProgressStatus::Abandoned => Origin::Interrupted,
        };
        let pack = match mode {
            Mode::Pack => {
                progress
                    .pack_digest
                    .as_deref()
                    .and_then(|hex| ContentDigest::parse_hex(hex).ok())
                    == Some(self.revision.pack)
            }
            Mode::Daily => progress.pack_digest.is_none(),
            Mode::Track => false,
        };
        // Full equality interned in one comparison domain. Role and context
        // are bound by entry lookup below, not inferred from the session.
        const SAME: u64 = 1;
        const MAIN: u64 = 1;
        let wanted = Cohort {
            scope: Scope {
                layout: layout_code(Some(self.layout)),
                lane: MAIN,
                track: track_bit(self.track()),
                content: SAME,
                policy: SAME,
                role: SAME,
                context: SAME,
            },
            language: SAME,
            mode: SAME,
            pack: SAME,
            bank: SAME,
        };
        let observed = Cohort {
            scope: Scope {
                layout: layout_code(progress.layout),
                track: track_bit(track),
                content: u64::from(actual.practice == self.revision.practice),
                policy: u64::from(
                    ContentDigest::parse_hex(&progress.policy_digest).ok() == Some(self.policy)
                        && rows.ceiling() == self.ceiling,
                ),
                ..wanted.scope
            },
            language: u64::from(actual.language == self.revision.language),
            mode: u64::from(mode == self.mode),
            pack: u64::from(pack && actual.pack == self.revision.pack),
            bank: u64::from(actual.reserved == self.revision.reserved),
        };
        compatible(origin, observed, wanted)
    }
}

/// One rebuild on a live-only source, discarded on any decoding error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    query: Query,
    last: Option<(SessionId, NonZeroU64)>,
    mixed: BTreeMap<Direction, VecDeque<(SessionId, Outcome)>>,
    lessons: BTreeMap<Direction, Lesson>,
    checks: BTreeSet<&'static str>,
}
impl History {
    /// Start from no inferred evidence.
    #[must_use]
    pub const fn new(query: Query) -> Self {
        Self {
            query,
            last: None,
            mixed: BTreeMap::new(),
            lessons: BTreeMap::new(),
            checks: BTreeSet::new(),
        }
    }
    /// Dependency identity for use at plan construction.
    #[must_use]
    pub const fn query(&self) -> &Query {
        &self.query
    }
    /// Add a validated chunk from a live database read. Incompatible
    /// revisions are historical data, never reinterpreted against this map.
    ///
    /// # Errors
    /// Invalid ordering, identity, role or declared target. Discard on error.
    pub fn append_live(
        &mut self,
        session: SessionId,
        progress: &SessionProgress,
        chunk: &ObservationChunk,
    ) -> Result<(), CoreError> {
        let Some(rows) = chunk.code_pairs() else {
            return Ok(());
        };
        if !self.query.accepts(progress, chunk.track, rows) {
            return Ok(());
        }
        let key = (
            session,
            NonZeroU64::new(chunk.seq).ok_or_else(|| invalid("zero chunk"))?,
        );
        if self.last.is_some_and(|prior| prior >= key) {
            return Err(invalid("unordered code chunk"));
        }
        self.last = Some(key);
        let (&id, entry) = self
            .query
            .entries
            .get_key_value(rows.item().key())
            .ok_or_else(|| invalid("unknown current-bank ID"))?;
        let purpose = rows.purpose();
        let (role, target) = match purpose {
            Purpose::Mixed | Purpose::Contrast => (Role::Practice, None),
            Purpose::Drill(pair) => (Role::Practice, Some(pair)),
            Purpose::Baseline(pair) => (Role::Baseline, Some(pair)),
            Purpose::FollowUp(pair) => (Role::FollowUp, Some(pair)),
        };
        if role != entry.role || rows.last() != entry.last {
            return Err(invalid("wrong snippet length or role"));
        }
        if purpose == Purpose::Contrast {
            return Ok(());
        }
        if role != Role::Practice && !self.checks.insert(id) {
            return Err(invalid("repeated reserved identity"));
        }
        for (&position, &units) in &entry.positions {
            let direction = Direction {
                context: entry.context,
                units,
            };
            if target.is_some_and(|pair| direction.pair() != pair) {
                continue;
            }
            let index = usize::try_from(position.get())
                .ok()
                .and_then(|n| n.checked_sub(1))
                .ok_or_else(|| invalid("invalid second offset"))?;
            let Some(&outcome) = rows.observations().get(index) else {
                return Ok(());
            };
            if target.is_some() {
                self.lessons.entry(direction).or_default().append(
                    purpose,
                    lesson::Sample {
                        session,
                        day: UtcDay::from_days_since_epoch(progress.day)?,
                        id,
                        bands: entry.bands,
                        outcome,
                    },
                )?;
                return Ok(());
            }
            let window = self.mixed.entry(direction).or_default();
            if window.len() == PAIR_CAPACITY {
                window.pop_front();
            }
            window.push_back((session, outcome));
        }
        if target.is_some() {
            return Err(invalid("target absent from served snippet"));
        }
        Ok(())
    }

    /// Compare only declared mixed directions in the same authored context.
    /// The bank has a small fixed target vocabulary (7 Rust, 5 shell).
    ///
    /// # Errors
    /// Reject inconsistent counts or ranks.
    pub fn comparisons(&self) -> Result<Vec<(Direction, Distribution, Distribution)>, CoreError> {
        self.mixed
            .iter()
            .map(|(&key, own)| {
                let others = self
                    .mixed
                    .iter()
                    .filter(|(peer, _)| peer.context == key.context && peer.units != key.units)
                    .flat_map(|(_, rows)| rows.iter().copied());
                Ok((
                    key,
                    Distribution::from_outcomes(own.iter().copied())?,
                    Distribution::from_outcomes(others)?,
                ))
            })
            .collect()
    }
    /// Disjoint teaching and check observations, not recommendation inputs.
    #[must_use]
    pub fn lesson(&self, key: Direction) -> Option<&Lesson> {
        self.lessons.get(&key)
    }
}
