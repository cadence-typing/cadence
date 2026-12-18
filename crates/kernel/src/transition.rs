//! Shared coaching decisions (#111). Neither the score nor active time
//! depends on whether a gap is admitted for coaching.

use crate::evidence::{Interval, Mark, clean_interval, pair_first_correct};
use crate::first::Slot;
use crate::focus::BASIS;
use crate::pace::attempt_worse;

/// State of the preceding first-match anchor since the previous position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// An unedited first match (still check adjacency and segment).
    First(Mark),
    /// Deleted or retyped, even if the replacement was correct.
    Edited,
    /// Paste, pause, exercise boundary or no anchor.
    Break,
}

/// Facts at the insertion into the second position of a target pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insertion {
    /// Previous position's immutable first result.
    pub previous: Slot,
    /// This position before the insertion.
    pub prior: Slot,
    /// This insertion matches the target.
    pub matched: bool,
    /// Target offset within the exercise.
    pub position: usize,
    /// Active microseconds since start.
    pub active_us: u64,
    /// Current timing-segment ordinal.
    pub segment: u64,
}

/// One opportunity at most. All variants except `Ignore` and `Miss` are
/// first-correct; only `Gap(Timed(_))` enters the timing distribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    /// Retype or no previous attempt.
    Ignore,
    /// At least one first attempt was wrong.
    Miss,
    /// Edit interrupted a first-correct pair.
    Edited,
    /// No uninterrupted anchor.
    Break,
    /// Existing interval decision, preserving its exclusion reason.
    Gap(Interval),
}

/// Decide once at the first attempt of the second unit, never on a repair.
#[must_use]
pub fn observe(key: Insertion, anchor: Anchor, ceiling_us: u64) -> Observation {
    if !matches!(key.prior, Slot::Open) || matches!(key.previous, Slot::Open) {
        return Observation::Ignore;
    }
    if !pair_first_correct(key.previous, key.matched) {
        return Observation::Miss;
    }
    match anchor {
        Anchor::Edited => Observation::Edited,
        Anchor::Break => Observation::Break,
        Anchor::First(mark) => Observation::Gap(clean_interval(
            mark,
            key.position,
            true,
            key.active_us,
            key.segment,
            ceiling_us,
        )),
    }
}

/// Only word and authored code observations have a coaching scope. The
/// adapter maps exact content identities to collision-free local ordinals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    /// Effective layout revision.
    pub layout: u64,
    /// Lane identity.
    pub lane: u64,
    /// Coaching track identity.
    pub track: u64,
    /// Content revision identity.
    pub content: u64,
    /// Measurement policy revision.
    pub policy: u64,
    /// Ordinary, drill, baseline or follow-up identity.
    pub role: u64,
    /// Matched context identity (not the pair itself).
    pub context: u64,
}

/// Source of a persisted observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Live, complete word or authored code session.
    Complete,
    /// Synthetic or replayed.
    Synthetic,
    /// Not a completed session.
    Interrupted,
    /// Imported text, numeric exercise, prose or transfer probe.
    Outside,
}

/// No cross-role, cross-layout or cross-context pooling.
#[must_use]
pub fn eligible(origin: Origin, sample: Scope, required: Scope) -> bool {
    matches!(origin, Origin::Complete)
        && sample.layout == required.layout
        && sample.lane == required.lane
        && sample.track == required.track
        && sample.content == required.content
        && sample.policy == required.policy
        && sample.role == required.role
        && sample.context == required.context
}

/// Count of observations and distinct contributing sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Support {
    /// Opportunities or clean gaps.
    pub count: u32,
    /// Distinct sessions contributing to this count.
    pub sessions: u32,
}

/// Distribution summary supplied by the window, not rounded for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// First opportunities, including misses.
    pub attempts: Support,
    /// Opportunities with at least one first error.
    pub misses: u32,
    /// Clean first-correct intervals only.
    pub clean: Support,
    /// Lower median gap in microseconds; absent for an empty distribution.
    pub median_us: Option<u64>,
}

/// Validated policy, with a positive floor and thresholds in basis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    /// Applied independently to each side and each kind of evidence.
    pub minimum: Support,
    /// Absolute excess in error rate.
    pub error_bp: u64,
    /// Relative excess in median gap.
    pub gap_bp: u64,
}

/// A positive excess, represented as a fraction without rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Excess {
    /// Difference of cross products or of median gaps.
    pub difference: u64,
    /// Product of denominators or peer median, always positive.
    pub base: u64,
}

/// Only recommendations with a measured excess participate in ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Inconsistent window; do not interpret as lack of difficulty.
    Invalid,
    /// No qualified positive signal.
    None,
    /// An absolute error-rate excess.
    Error(Excess),
    /// A relative gap excess.
    Timing(Excess),
}

fn valid_support(x: Support) -> bool {
    x.sessions <= x.count && (x.sessions > 0 || x.count == 0)
}

fn valid_median(clean: Support, median: Option<u64>) -> bool {
    match median {
        None => clean.count == 0,
        Some(gap) => gap > 0 && clean.count > 0,
    }
}

fn valid(s: Sample) -> bool {
    let a = s.attempts;
    let c = s.clean;
    valid_median(c, s.median_us)
        && valid_support(a)
        && valid_support(c)
        && c.sessions <= a.sessions
        && s.misses <= a.count
        && c.count <= a.count.saturating_sub(s.misses)
        && a.sessions.saturating_sub(c.sessions) <= a.count.saturating_sub(c.count)
}

pub(crate) fn ready(x: Support, floor: Support) -> bool {
    x.count > 0 && x.count >= floor.count && x.sessions >= floor.sessions
}

/// Full-width product. The exact bound is (2^32 - 1)^2 < 2^64.
fn product(x: u32, y: u32) -> u64 {
    // `product_exact` proves the overflow branch unreachable for all inputs.
    u64::from(x).checked_mul(u64::from(y)).unwrap_or(0)
}

fn exceeds(e: Excess, threshold: u64) -> bool {
    e.difference > 0 && !attempt_worse(e.difference, e.base, threshold, BASIS)
}

/// Compare to other pairs only. Negative excesses clip to zero by design:
/// neither a faster nor a more accurate pair is a weakness on that axis.
#[must_use]
pub fn signal(x: Sample, peer: Sample, policy: Policy) -> Signal {
    if !valid(x) || !valid(peer) {
        return Signal::Invalid;
    }
    let floor = policy.minimum;
    if !ready(x.attempts, floor) || !ready(peer.attempts, floor) {
        return Signal::None;
    }
    let a = x.attempts.count;
    let b = peer.attempts.count;
    let errors = Excess {
        difference: product(x.misses, b).saturating_sub(product(peer.misses, a)),
        base: product(a, b),
    };
    if exceeds(errors, policy.error_bp) {
        return Signal::Error(errors);
    }
    if ready(x.clean, floor)
        && ready(peer.clean, floor)
        && let (Some(left), Some(right)) = (x.median_us, peer.median_us)
    {
        let gaps = Excess {
            difference: left.saturating_sub(right),
            base: right,
        };
        if exceeds(gaps, policy.gap_bp) {
            return Signal::Timing(gaps);
        }
    }
    Signal::None
}

/// Tie identity in decoded training-unit order, with direction preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// First target unit.
    pub first: u32,
    /// Second target unit.
    pub second: u32,
    /// Stable context ordinal.
    pub context: u64,
}

fn earlier(a: Target, b: Target) -> bool {
    if a.first != b.first {
        return a.first < b.first;
    }
    if a.second != b.second {
        return a.second < b.second;
    }
    a.context < b.context
}

/// Strict replacement rule for a fold of the signals returned by `signal`.
#[must_use]
pub fn prefer(candidate: Signal, key: Target, incumbent: Signal, other: Target) -> bool {
    let (a, b) = match (candidate, incumbent) {
        (
            Signal::None | Signal::Invalid,
            Signal::None | Signal::Invalid | Signal::Error(_) | Signal::Timing(_),
        ) => return false,
        (Signal::Error(_) | Signal::Timing(_), Signal::None | Signal::Invalid) => return true,
        (Signal::Error(_), Signal::Timing(_)) => return true,
        (Signal::Timing(_), Signal::Error(_)) => return false,
        (Signal::Error(a), Signal::Error(b)) | (Signal::Timing(a), Signal::Timing(b)) => (a, b),
    };
    attempt_worse(b.difference, b.base, a.difference, a.base)
        || (!attempt_worse(a.difference, a.base, b.difference, b.base) && earlier(key, other))
}

/// Host facts about the two independently collected check sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checks {
    /// Same target, scope (apart from role), familiarity and matched roles.
    pub matched: bool,
    /// No shared material between either check or drills.
    pub disjoint: bool,
    /// Local day of the last intervening drill.
    pub drill_day: i64,
    /// Local day of the first follow-up observation.
    pub follow_up_day: i64,
}

/// Results refer to these checks, not forecasts or training efficacy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Corrupt or inconsistent distribution.
    Invalid,
    /// Missing, incompatible or too sparse even for errors.
    Unavailable,
    /// Report error and timing evidence separately.
    Compared {
        /// Strict reduction of the first-error fraction.
        fewer_errors: bool,
        /// Absent without timing support. True requires non-worse accuracy.
        faster: Option<bool>,
    },
}

/// A faster median never earns a speed gain if accuracy fell.
#[must_use]
pub fn verdict(before: Sample, after: Sample, checks: Checks, floor: Support) -> Verdict {
    if !valid(before) || !valid(after) {
        return Verdict::Invalid;
    }
    if !checks.matched
        || !checks.disjoint
        || checks.follow_up_day <= checks.drill_day
        || !ready(before.attempts, floor)
        || !ready(after.attempts, floor)
    {
        return Verdict::Unavailable;
    }
    let a = u64::from(before.misses);
    let b = u64::from(before.attempts.count);
    let c = u64::from(after.misses);
    let d = u64::from(after.attempts.count);
    let fewer_errors = attempt_worse(c, d, a, b);
    let faster = if ready(before.clean, floor) && ready(after.clean, floor) {
        match (before.median_us, after.median_us) {
            (Some(old), Some(new)) => Some(new < old && !attempt_worse(a, b, c, d)),
            (None, None | Some(_)) | (Some(_), None) => None,
        }
    } else {
        None
    };
    Verdict::Compared {
        fewer_errors,
        faster,
    }
}
