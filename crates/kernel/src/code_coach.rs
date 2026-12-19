//! Authored code practice and one-use check admission (#115).
//! No indexing over the corpus here. The host decodes, orders by stable ID,
//! supplies the seeded tickets and resolves full identities without truncation.

use crate::transition::{Origin, Scope, eligible};

/// In addition to the shared scope, these identities must agree exactly.
/// Each ordinal is interned in one comparison domain, not a digest prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cohort {
    /// Layout, lane, track, content revision, policy, role and context.
    pub scope: Scope,
    /// Language revision.
    pub language: u64,
    /// Daily versus standalone coaching.
    pub mode: u64,
    /// Full plain-pack digest identity.
    pub pack: u64,
    /// Full authored-bank revision identity.
    pub bank: u64,
}

/// Neither standalone training nor another bank supplies a daily baseline.
#[must_use]
pub fn compatible(origin: Origin, sample: Cohort, required: Cohort) -> bool {
    eligible(origin, sample.scope, required.scope)
        && sample.language == required.language
        && sample.mode == required.mode
        && sample.pack == required.pack
        && sample.bank == required.bank
}

/// Two decoded ASCII target units, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    /// First position.
    pub first: u8,
    /// Immediately following position, possibly the same unit.
    pub second: u8,
}

/// Does this one decoded snippet contain the pair at `offset`? Advancing
/// the offset by one includes overlapping opportunities in `:::`.
#[must_use]
pub fn contains_pair(units: &[u8], offset: usize, pair: Pair) -> bool {
    let Some(first) = units.get(offset) else {
        return false;
    };
    let Some(next) = offset.checked_add(1) else {
        return false;
    };
    let Some(second) = units.get(next) else {
        return false;
    };
    *first == pair.first && *second == pair.second
}

/// Disjoint template banks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Repeatable teaching material.
    Practice,
    /// Fresh pre-drill check.
    Baseline,
    /// Fresh post-drill check.
    FollowUp,
}

/// One position in the stable-ID ordered prefix, with a seeded tie ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Draw {
    /// Index from zero in the ordered candidate list.
    pub index: u32,
    /// Drawn once per candidate by the seeded planner.
    pub ticket: u64,
}

/// Facts for a single practice candidate in the fold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    /// Position and ticket.
    pub draw: Draw,
    /// Bank partition, checked even when there is no incumbent.
    pub role: Role,
    /// Matches the requested target/context or the mixed sample.
    pub matched: bool,
    /// Repeats a recently served family inside the rotation gap.
    pub repeated: bool,
}

/// One step of a bounded fold starting at `None`. Smaller ticket wins,
/// then smaller stable ordinal. An ineligible or exhausted prefix adds no pick.
#[must_use]
pub fn choose(best: Option<Draw>, candidate: Candidate, bound: u32) -> Option<Draw> {
    let draw = candidate.draw;
    if draw.index >= bound
        || !matches!(candidate.role, Role::Practice)
        || !candidate.matched
        || candidate.repeated
    {
        return best;
    }
    if let Some(prior) = best
        && (prior.ticket < draw.ticket
            || (prior.ticket == draw.ticket && prior.index <= draw.index))
    {
        return best;
    }
    Some(draw)
}

/// Stage already selected for a compatible target, including the drill day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStage {
    /// No reserved check requested.
    Practice,
    /// Matched baseline material only.
    Baseline,
    /// Last completed drill day, in session-local calendar days.
    FollowUp(i64),
}

/// A fresh check must still obtain a durable allocation after this filter.
#[must_use]
pub fn check_slot(stage: CheckStage, role: Role, today: i64, matched: bool, retired: bool) -> bool {
    if retired || !matched {
        return false;
    }
    match stage {
        CheckStage::Practice => false,
        CheckStage::Baseline => matches!(role, Role::Baseline),
        CheckStage::FollowUp(day) => today > day && matches!(role, Role::FollowUp),
    }
}

/// One request's ownership, in the active driver's identity space. Profile,
/// bank and item references resolve to full identities for the entire wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    /// Learner profile.
    pub profile: u64,
    /// Bank revision.
    pub bank: u64,
    /// Stable decoded snippet identity, independent of role and revision.
    pub item: u64,
    /// Durable session identity.
    pub session: u64,
    /// Matched check identity.
    pub check: u64,
    /// Non-reused request generation.
    pub generation: u64,
}

fn same(a: Owner, b: Owner) -> bool {
    a.profile == b.profile
        && a.bank == b.bank
        && a.item == b.item
        && a.session == b.session
        && a.check == b.check
        && a.generation == b.generation
}

/// One linear wait per display. A new display needs a separate allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allocation {
    /// No request yet.
    New,
    /// Outstanding, with the complete request identity.
    Waiting(Owner),
    /// Terminal, including on abort or refusal.
    Closed,
}

/// Ordered semantic input to the allocation reducer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Start or retry the identical request.
    Request(Owner),
    /// Acknowledgement of durable retirement for this owner.
    Committed(Owner),
    /// Failed or conflicting allocation.
    Refused(Owner),
    /// Abandon this display permanently.
    Abort,
}

/// Only `Reveal` permits presentation of the pending snippet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// No action, e.g. a stale acknowledgement.
    None,
    /// Ask the sole writer to reserve this identity.
    Retire(Owner),
    /// Matching durable receipt; show this item once.
    Reveal(Owner),
    /// Matching failure; report rather than reveal.
    Unavailable,
}

/// A local decision only: SQLite atomicity, owner reference resolution and
/// restart behavior are separate obligations, not premises about the clock.
#[must_use]
pub fn allocation_step(state: Allocation, event: Event) -> (Allocation, Action) {
    match (state, event) {
        (
            Allocation::Closed,
            Event::Request(_) | Event::Committed(_) | Event::Refused(_) | Event::Abort,
        )
        | (Allocation::New | Allocation::Waiting(_), Event::Abort) => {
            (Allocation::Closed, Action::None)
        }
        (Allocation::New, Event::Request(id)) => (Allocation::Waiting(id), Action::Retire(id)),
        (Allocation::New, Event::Committed(_) | Event::Refused(_)) => (state, Action::None),
        (Allocation::Waiting(id), Event::Request(request)) => {
            if same(id, request) {
                (state, Action::Retire(id))
            } else {
                (state, Action::None)
            }
        }
        (Allocation::Waiting(id), Event::Committed(receipt)) => {
            if same(id, receipt) {
                (Allocation::Closed, Action::Reveal(id))
            } else {
                (state, Action::None)
            }
        }
        (Allocation::Waiting(id), Event::Refused(failure)) => {
            if same(id, failure) {
                (Allocation::Closed, Action::Unavailable)
            } else {
                (state, Action::None)
            }
        }
    }
}
