//! Bind the proved one-wait step to a stream of full storage identities.
//! No text is present here. Neither a request nor a receipt is a permit.

use std::num::NonZeroU64;

use cadence_kernel::code_coach::{Action, Allocation, Event, Owner, allocation_step};

use super::{Item, Ordinal, Request, Run};
use crate::{ContentDigest, CoreError};

/// Content identity of a metadata-only selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// Stable language-prefixed content digest.
    pub item: Item,
    /// Full reserved bank digest.
    pub bank: ContentDigest,
    /// Full check scope digest.
    pub check: ContentDigest,
}

/// Typed input to a display wait. The writer is trusted to report commit
/// truthfully; freshness is never inferred from the reply channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// Start one display, with a new ordinal.
    Begin(Selection),
    /// Reissue the same owner's command after losing an acknowledgement.
    Retry,
    /// Abandon this display, never its durable retirement.
    Abort,
    /// Commit from the single writer, possibly late or repeated.
    Committed(Request),
    /// A conflicting owner or failed transaction, also possibly late.
    Refused(Request),
}

/// A linear permission for the matching bank, never reconstructed on restart.
#[derive(Debug)]
pub struct Permit(Request);

impl Permit {
    /// Binding checked by the bank at admission.
    #[must_use]
    pub const fn owner(&self) -> &Request {
        &self.0
    }
}

/// A single command, owned by the driver until delivered or aborted.
#[derive(Debug)]
#[must_use]
pub enum Command {
    /// Stale input, abort or a closed wait.
    None,
    /// Submit exactly this request to the single writer.
    Retire(Request),
    /// One matching durable acknowledgement has consumed the wait.
    Admit(Permit),
    /// Current request failed. Never reveal its payload.
    Unavailable,
}

/// Ordinals are issued once per writer generation. The driver constructs
/// one stream from a new writer run, never from recovered records.
pub struct Stream {
    run: Run,
    next: Option<NonZeroU64>,
    active: Option<(Request, Allocation)>,
}

// Only the pending request is stored. Each input is compared with that
// request once, so two equivalence classes suffice per non-scalar field.
fn reference(equal: bool) -> u64 {
    // Current is 0, foreign is 1. Only a current reference can be stored.
    u64::from(!equal)
}

fn owner(current: &Request, incoming: &Request) -> Owner {
    Owner {
        profile: reference(current.run.profile == incoming.run.profile),
        item: reference(current.item == incoming.item),
        bank: reference(current.bank == incoming.bank),
        check: reference(current.check == incoming.check && current.ordinal == incoming.ordinal),
        session: incoming.run.session.get(),
        generation: incoming.run.generation.get(),
    }
}

impl Stream {
    /// Start with no pending display. A new run has a new durable generation.
    #[must_use]
    pub const fn new(run: Run) -> Self {
        Self {
            run,
            next: Some(NonZeroU64::MIN),
            active: None,
        }
    }

    /// Translate one full-identity input into the proved action. No caller
    /// can clone a pending stream or a consumed permit.
    ///
    /// # Errors
    /// Reject overlapping displays and exhaustion without replacing a wait.
    pub fn step(&mut self, input: Input) -> Result<Command, CoreError> {
        let current = self.active.as_ref().map(|(pending, _)| pending);
        let event = match input {
            Input::Begin(selection) => {
                if self.active.is_some() {
                    return Err(CoreError::CapacityExhausted {
                        limit: "one pending code check",
                    });
                }
                let number = self.next.ok_or(CoreError::IdExhaustion {
                    kind: "code check",
                    reason: "retire the writer run",
                })?;
                self.next = number.checked_add(1);
                let request = Request {
                    run: self.run,
                    ordinal: Ordinal(number),
                    item: selection.item,
                    bank: selection.bank,
                    check: selection.check,
                };
                let event = Event::Request(owner(&request, &request));
                self.active = Some((request, Allocation::New));
                Some(event)
            }
            Input::Abort => Some(Event::Abort),
            Input::Retry => current.map(|id| Event::Request(owner(id, id))),
            Input::Committed(ack) => current.map(|id| Event::Committed(owner(id, &ack))),
            Input::Refused(ack) => current.map(|id| Event::Refused(owner(id, &ack))),
        };
        let (Some(event), Some((request, state))) = (event, self.active.take()) else {
            return Ok(Command::None);
        };
        let (next, action) = allocation_step(state, event);
        let command = match action {
            Action::None => Command::None,
            Action::Retire(_) => Command::Retire(request.clone()),
            Action::Reveal(_) => Command::Admit(Permit(request.clone())),
            Action::Unavailable => Command::Unavailable,
        };
        if !matches!(next, Allocation::Closed) {
            self.active = Some((request, next));
        }
        Ok(command)
    }
}
