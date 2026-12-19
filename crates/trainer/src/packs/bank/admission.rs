//! A proposal binds metadata only. The one-use release boundary consumes
//! both a pending owner and the matching permit from the allocation reducer.

use std::collections::BTreeSet;

use cadence_core::code::{CheckStage, Language, Mode};
use cadence_core::retirement::{Item, Permit, Request, Selection};
use cadence_core::{ContentDigest, Layout, TrainingChar, UtcDay};

use super::{Bank, BankError, Match, Metadata, Revision, SnippetId};
use crate::packs::{fingerprint, units};

/// Frozen measurement and material inputs. Language and both bank digests
/// come from the compiled bank, not the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckScope {
    /// Daily and standalone checks do not share observations.
    pub mode: Mode,
    /// Effective keyboard layout.
    pub layout: Layout,
    /// Unmodified plain pack revision.
    pub pack: ContentDigest,
    /// Complete measurement policy revision.
    pub policy: ContentDigest,
    /// Authored matching set and directed target.
    pub target: Match,
    /// Baseline or follow-up, including the last completed drill day.
    pub stage: CheckStage,
    /// Current session's local calendar day.
    pub today: UtcDay,
}

impl CheckScope {
    fn digest(self, revision: Revision) -> ContentDigest {
        let mode = match self.mode {
            Mode::Daily => "daily",
            Mode::Track => "track",
            Mode::Pack => "pack",
        };
        let language = match revision.language {
            Language::Rust => "rust",
            Language::Shell => "shell",
        };
        let stage = match self.stage {
            CheckStage::Baseline => "baseline".to_owned(),
            CheckStage::FollowUp(day) => format!("follow-up:{day}"),
            CheckStage::Practice => "practice".to_owned(),
        };
        let target = self.target;
        // All fields are fixed ASCII tokens, canonical decimal numbers or
        // full lowercase digests. The parsed context cannot contain '|'.
        fingerprint(&format!(
            "code-scope-v1|{mode}|{language}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{stage}|{}",
            self.layout.key(),
            self.pack,
            self.policy,
            revision.practice,
            revision.reserved,
            target.pair.first,
            target.pair.second,
            target.context,
            target.bands.length,
            target.bands.symbols,
            self.today.days_since_epoch()
        ))
    }
}

/// An eligible metadata record. No API exposes its text.
pub struct Proposal {
    revision: Revision,
    // Opaque until release. No payload-bearing Debug or Clone on this capability.
    sealed: Box<str>,
    scope: CheckScope,
    selected: Metadata,
    selection: Selection,
}

impl Bank {
    /// Decode only a repeatable ID for a practice list. Reserved IDs always
    /// require a pending check and a permit, including on list wrap.
    pub(crate) fn practice_exercise(
        &self,
        id: SnippetId,
        layout: Layout,
    ) -> Result<crate::PlannedExercise, BankError> {
        let item = self.items.get(&id).ok_or(BankError::Binding)?;
        if item.metadata.role != cadence_core::code::Role::Practice {
            return Err(BankError::Role);
        }
        let target = units(&item.decoded, layout).map_err(|_alphabet| BankError::Payload)?;
        Ok(crate::PlannedExercise::plain(
            target,
            crate::ExerciseKind::Programming(
                self.revision,
                id,
                cadence_core::chunks::code_pairs::Purpose::Mixed,
            ),
        ))
    }

    /// Intersect full retired IDs with the current index. A removed item may
    /// be absent from this revision; a reintroduced ID is still retired.
    pub fn exclusions(&self, retired: &BTreeSet<Item>) -> BTreeSet<SnippetId> {
        self.entries()
            .filter_map(|entry| retired.contains(entry.id.key()).then_some(entry.id))
            .collect()
    }

    /// Bind an eligible metadata record. Never accept an injected metadata
    /// record or a reserved identity in explicit track practice.
    ///
    /// # Errors
    /// An ID which is not a live member of the exact requested set.
    pub fn propose(
        &self,
        scope: CheckScope,
        id: SnippetId,
        retired: &BTreeSet<SnippetId>,
    ) -> Result<Proposal, BankError> {
        if scope.mode == Mode::Track || scope.pack != self.revision.pack {
            return Err(BankError::Binding);
        }
        let selected = self
            .check_candidates(scope.target, scope.stage, scope.today, retired)
            .find(|item| item.id == id)
            .ok_or(BankError::Binding)?;
        let selection = Selection {
            item: Item::parse(id.key()).map_err(|_id| BankError::Identity)?,
            bank: self.revision.reserved,
            check: scope.digest(self.revision),
        };
        Ok(Proposal {
            revision: self.revision,
            sealed: self
                .items
                .get(&id)
                .ok_or(BankError::Binding)?
                .decoded
                .as_str()
                .into(),
            scope,
            selected,
            selection,
        })
    }
}

impl Proposal {
    /// Metadata passed to the pure allocation reducer.
    #[must_use]
    pub const fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Bind to the unique request issued by the active writer run.
    ///
    /// # Errors
    /// A mismatched item, bank revision or check identity.
    pub fn bind(self, request: Request) -> Result<PendingCheck, BankError> {
        if request.item != self.selection.item
            || request.bank != self.selection.bank
            || request.check != self.selection.check
        {
            return Err(BankError::Binding);
        }
        Ok(PendingCheck {
            proposal: self,
            request,
        })
    }
}

/// No cloning or debug rendering of the bank or pending payload.
pub struct PendingCheck {
    proposal: Proposal,
    request: Request,
}

impl PendingCheck {
    /// Release one exercise with the actual material and stage identity.
    /// # Errors
    /// Reject any owner mismatch or an invalid non-check role.
    pub fn exercise(self, permit: Permit) -> Result<crate::PlannedExercise, BankError> {
        use cadence_core::{chunks::code_pairs::Purpose, code::Role};
        let selected = self.proposal.selected;
        let revision = self.proposal.revision;
        let target = self.proposal.scope.target.pair;
        let purpose = match selected.role {
            Role::Baseline => Purpose::Baseline(target),
            Role::FollowUp => Purpose::FollowUp(target),
            Role::Practice => return Err(BankError::Role),
        };
        Ok(crate::PlannedExercise::plain(
            self.release(permit)?,
            crate::ExerciseKind::Programming(revision, selected.id, purpose),
        ))
    }
    /// Only this owner can release the prompt.
    #[must_use]
    pub const fn owner(&self) -> &Request {
        &self.request
    }

    /// One admission, not a reusable display capability. The caller must not
    /// recycle a reserved exercise when an ordinary practice list wraps.
    ///
    /// # Errors
    /// Refuse foreign permits and mismatched material without echoing text.
    pub fn release(self, permit: Permit) -> Result<Vec<TrainingChar>, BankError> {
        if permit.owner() != &self.request || self.request.bank != self.proposal.revision.reserved {
            return Err(BankError::Binding);
        }
        if self.proposal.selected.id.key() != self.request.item.key() {
            return Err(BankError::Binding);
        }
        units(&self.proposal.sealed, self.proposal.scope.layout)
            .map_err(|_alphabet| BankError::Payload)
    }
}
