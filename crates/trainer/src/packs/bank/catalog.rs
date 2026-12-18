//! Bind the v1 target vocabulary to decoded offsets. A history projection
//! receives metadata only, never the bytes of a reserved prompt.

use super::{Bank, BankError};
use cadence_core::code::{Language, Mode, Pair};
use cadence_core::code_history::{Entry, Query};
use cadence_core::{Layout, TextUnitIndex};
use std::collections::BTreeMap;
use std::num::NonZeroUsize;

/// Declared by the v1 coverage contract. No opportunistic mining of every
/// punctuation sequence or string inferred from what the learner typed.
const RUST: &[&[u8; 2]] = &[b"::", b"->", b"=>", b"||", b"!=", b">=", b"<="];
const SHELL: &[&[u8; 2]] = &[b"&&", b"||", b">>", b"$(", b"${"];

const PYTHON: &[&[u8; 2]] = &[b"==", b"!=", b">=", b"<=", b"**"];
const TYPESCRIPT: &[&[u8; 2]] = &[b"=>", b"?.", b"??", b"&&", b"||"];

impl Bank {
    /// Materialize one compact history query, before admission.
    ///
    /// # Errors
    /// Invalid offsets, duplicate direction, explicit non-pack track,
    /// or invalid history horizon.
    pub fn query(
        &self,
        policy: &crate::TrainerPolicy,
        layout: Layout,
        mode: Mode,
    ) -> Result<Query, BankError> {
        if mode == Mode::Track {
            return Err(BankError::Binding);
        }
        let mut entries = BTreeMap::new();
        for (id, item) in &self.items {
            let last = item
                .decoded
                .len()
                .checked_sub(1)
                .ok_or(BankError::Payload)?;
            let last =
                TextUnitIndex::new(u32::try_from(last).map_err(|_width| BankError::Payload)?)
                    .map_err(|_index| BankError::Payload)?;
            entries.insert(
                id.key(),
                Entry {
                    role: item.metadata.role,
                    context: item.metadata.context,
                    bands: item.metadata.bands,
                    last,
                    positions: BTreeMap::new(),
                },
            );
        }
        let targets = match self.revision.language {
            Language::Rust => RUST,
            Language::Shell => SHELL,
            Language::Python => PYTHON,
            Language::TypeScript => TYPESCRIPT,
        };
        for &&[first, second] in targets {
            for posting in self.occurrences(Pair { first, second }) {
                let position = TextUnitIndex::new(
                    posting
                        .offset
                        .get()
                        .checked_add(1)
                        .ok_or(BankError::Payload)?,
                )
                .map_err(|_index| BankError::Payload)?;
                let entry = entries
                    .get_mut(posting.id.key())
                    .ok_or(BankError::Identity)?;
                if position > entry.last
                    || entry.positions.insert(position, [first, second]).is_some()
                {
                    return Err(BankError::Payload);
                }
            }
        }
        Ok(Query {
            revision: self.revision,
            entries,
            layout,
            mode,
            policy: policy.source_digest,
            ceiling: policy.learning.hesitation_ceiling,
            sessions: NonZeroUsize::new(policy.learning.history_sessions)
                .ok_or(BankError::Binding)?,
        })
    }
}
