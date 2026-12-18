//! Daily word coaching (#113). Inputs are matched, completed observations
//! and measured slot facts; no clock, lookup or randomness here.

use crate::slots::SlotLane;
use crate::transition::{Support, ready};

/// Upper limits in training units. The final offset is one below the
/// length. These broad bands pool peers of comparable word length.
const SHORT_LAST: u32 = 3;
const MEDIUM_LAST: u32 = 7;

/// Word length band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// Two through four units.
    Short,
    /// Five through eight units.
    Medium,
    /// Nine or more units.
    Long,
}

/// Position of a directed transition within a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// The first pair, including the only pair in a two-letter word.
    Start,
    /// Neither first nor last.
    Interior,
    /// The last pair of a word longer than two units.
    End,
}

/// Comparable word context for pooling peers and matching checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    /// Length band.
    pub band: Band,
    /// Position inside this word.
    pub position: Position,
}

/// Both offsets are zero-based within the same word, not the exercise.
#[must_use]
pub fn context(second: u32, last: u32) -> Option<Context> {
    if second == 0 || second > last {
        return None;
    }
    let band = if last <= SHORT_LAST {
        Band::Short
    } else if last <= MEDIUM_LAST {
        Band::Medium
    } else {
        Band::Long
    };
    let position = if second == 1 {
        Position::Start
    } else if second == last {
        Position::End
    } else {
        Position::Interior
    };
    Some(Context { band, position })
}

/// Evidence needed for this recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// Compare first-pass error fractions.
    Accuracy,
    /// Also compare clean median gaps.
    Timing,
}

/// Support on one side of a matched check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// All eligible first opportunities.
    pub attempts: Support,
    /// Only clean gaps, with their own contributing sessions.
    pub clean: Support,
}

fn sufficient(check: Check, focus: Focus, minimum: Support) -> bool {
    if !ready(check.attempts, minimum) {
        return false;
    }
    match focus {
        Focus::Accuracy => true,
        Focus::Timing => ready(check.clean, minimum),
    }
}

/// One stage per session. A stage does not change mid-exercise, even if
/// the final opportunity needed for a check has just been collected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Still collecting pre-drill evidence.
    Baseline,
    /// Baseline ready, no completed drill yet.
    Drill,
    /// Same day as the drill or a wall-clock rollback.
    Wait,
    /// Check before any further teaching.
    FollowUp,
    /// Both checks ready; use the shared guarded verdict.
    Finished,
}

/// Stage for one requested, compatible target. `drill_day` is the last
/// completed drill after the baseline; days use the session's local offset.
#[must_use]
pub fn stage(
    focus: Focus,
    baseline: Check,
    follow_up: Check,
    minimum: Support,
    drill_day: Option<i64>,
    today: i64,
) -> Stage {
    if !sufficient(baseline, focus, minimum) {
        return Stage::Baseline;
    }
    let Some(day) = drill_day else {
        return Stage::Drill;
    };
    if today <= day {
        return Stage::Wait;
    }
    if sufficient(follow_up, focus, minimum) {
        Stage::Finished
    } else {
        Stage::FollowUp
    }
}

/// Prior use of this word for the lesson, including this plan's prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exposure {
    /// Not in either check, a drill or the current session plan.
    Fresh,
    /// Selected in this session already.
    Planned,
    /// Appeared in a baseline or follow-up.
    Checked,
    /// Appeared in a drill.
    Drilled,
}

/// Inputs to the extra filter on the ordinary word planner's candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    /// Slot from the policy's quota order.
    pub lane: SlotLane,
    /// The word is owed as a FIFO review.
    pub due: bool,
    /// Existing lane, repetition and beginner vocabulary checks passed.
    pub admissible: bool,
    /// Directed target, context and familiarity band match.
    pub matched: bool,
    /// Prior lesson exposure of the proposed word.
    pub exposure: Exposure,
    /// Immediately preceding slot was coach-owned, including across blocks.
    pub adjacent: bool,
    /// Existing target slots owned by this focus in the block.
    pub owned: u32,
    /// Policy cap on focus-owned slots.
    pub cap: u32,
}

/// Whether a candidate can take this slot. Refusal leaves the ordinary
/// planner in control and never creates a new slot or extends a phase.
#[must_use]
pub fn slot(stage: Stage, offer: Offer) -> bool {
    matches!(stage, Stage::Baseline | Stage::Drill | Stage::FollowUp)
        && matches!(offer.lane, SlotLane::Target)
        && !offer.due
        && offer.admissible
        && offer.matched
        && matches!(offer.exposure, Exposure::Fresh)
        && !offer.adjacent
        && offer.owned < offer.cap
}
