//! Word context identifiers and the measurement boundary for a live read.

use cadence_kernel::transition::{Origin, Scope, eligible};

use super::WordSample;
use crate::chunks::word_pairs::Role;
use crate::comparison::{layout_code, track_bit};
use crate::progress::{ContentClass, ProgressStatus, SessionProgress, Track};
use crate::{ContentDigest, Layout, Micros};

/// The active plan's exact measurement identities. Hex rendering happens
/// once, never per observation. No truncated digest or hash-table prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordMeasurement {
    layout: Layout,
    corpus: String,
    policy: String,
    ceiling: Micros,
}

impl WordMeasurement {
    /// Use the same full corpus and trainer digests as the plan record.
    #[must_use]
    pub fn new(
        layout: Layout,
        corpus: ContentDigest,
        policy: ContentDigest,
        ceiling: Micros,
    ) -> Self {
        Self {
            layout,
            corpus: corpus.to_hex(),
            policy: policy.to_hex(),
            ceiling,
        }
    }

    /// Test a row from the live-only learner projection, not an arbitrary
    /// diagnostic/export row. Main lane and word track are fixed by the
    /// `WordSample` codec. Both keypad choices have the same word scope.
    #[must_use]
    pub fn accepts_live(
        &self,
        progress: &SessionProgress,
        sample: WordSample,
        actual: WordContext,
        required: WordContext,
        role: Role,
    ) -> bool {
        // In this single comparison each digest domain contains only two
        // identities. Intern the requested value as 1 and a different value
        // as 0; equality compares every byte, including the last one.
        const REQUESTED: u64 = 1;
        const MAIN_LANE: u64 = 1;
        let wanted = Scope {
            layout: layout_code(Some(self.layout)),
            lane: MAIN_LANE,
            track: track_bit(Track::Words),
            content: REQUESTED,
            policy: REQUESTED,
            role: role_code(role),
            context: required.ordinal(),
        };
        let observed = Scope {
            layout: layout_code(progress.layout),
            content: u64::from(progress.corpus_digest == self.corpus),
            policy: u64::from(
                progress.policy_digest == self.policy && sample.ceiling() == self.ceiling,
            ),
            role: role_code(sample.pair().role),
            context: actual.ordinal(),
            ..wanted
        };
        eligible(live_origin(progress), observed, wanted)
    }
}

fn live_origin(progress: &SessionProgress) -> Origin {
    if progress.pack_digest.is_some() || !progress.tracks.iter().any(|t| t.track == Track::Words) {
        return Origin::Outside;
    }
    match progress.content_class {
        ContentClass::Code | ContentClass::Imported => Origin::Outside,
        ContentClass::Standard | ContentClass::Operators => match progress.status {
            ProgressStatus::Completed => Origin::Complete,
            ProgressStatus::Abandoned | ProgressStatus::Running => Origin::Interrupted,
        },
    }
}

const fn role_code(role: Role) -> u64 {
    match role {
        Role::Ordinary => 0,
        Role::Baseline => 1,
        Role::Drill => 2,
        Role::FollowUp => 3,
    }
}

/// Stable context tie-break: increasing length band then start, interior, end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WordContext {
    /// Short word, initial pair.
    ShortStart,
    /// Short word, internal pair.
    ShortInterior,
    /// Short word, final pair.
    ShortEnd,
    /// Medium word, initial pair.
    MediumStart,
    /// Medium word, internal pair.
    MediumInterior,
    /// Medium word, final pair.
    MediumEnd,
    /// Long word, initial pair.
    LongStart,
    /// Long word, internal pair.
    LongInterior,
    /// Long word, final pair.
    LongEnd,
}

impl WordContext {
    /// Classify the second and last offsets relative to a single word.
    #[must_use]
    pub fn from_offsets(second: u32, last: u32) -> Option<Self> {
        use cadence_kernel::word_coach::{Band, Position, context};
        let measured = context(second, last)?;
        Some(match (measured.band, measured.position) {
            (Band::Short, Position::Start) => Self::ShortStart,
            (Band::Short, Position::Interior) => Self::ShortInterior,
            (Band::Short, Position::End) => Self::ShortEnd,
            (Band::Medium, Position::Start) => Self::MediumStart,
            (Band::Medium, Position::Interior) => Self::MediumInterior,
            (Band::Medium, Position::End) => Self::MediumEnd,
            (Band::Long, Position::Start) => Self::LongStart,
            (Band::Long, Position::Interior) => Self::LongInterior,
            (Band::Long, Position::End) => Self::LongEnd,
        })
    }

    /// Stable key for `transition::prefer`, independent of encountered order.
    #[must_use]
    pub const fn ordinal(self) -> u64 {
        match self {
            Self::ShortStart => 0,
            Self::ShortInterior => 1,
            Self::ShortEnd => 2,
            Self::MediumStart => 3,
            Self::MediumInterior => 4,
            Self::MediumEnd => 5,
            Self::LongStart => 6,
            Self::LongInterior => 7,
            Self::LongEnd => 8,
        }
    }
}
