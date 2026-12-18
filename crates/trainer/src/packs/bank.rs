//! #115: immutable coaching-bank metadata, decoded postings and selection.
//! Only compiled, corpus-gated files are accepted. Selecting a reserved ID
//! never authorises display of any text.

use std::collections::BTreeMap;

use cadence_core::TextUnitIndex;
pub use cadence_core::chunks::code_pairs::Revision;
use cadence_core::chunks::code_pairs::SNIPPET_UNITS;
use cadence_core::code::{Language, Role};

use super::{decode, fingerprint};

mod admission;
mod catalog;
mod selection;
pub use admission::{CheckScope, PendingCheck, Proposal};
pub use selection::Match;
#[cfg(test)]
mod tests;

/// The complete language-prefixed SHA-256 identity of decoded text. Stable
/// across reordering and bank revisions, unlike an index in a draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SnippetId(&'static str);

impl SnippetId {
    /// Canonical retirement key within the profile.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.0
    }
}

pub use cadence_core::code_history::Bands;

/// Metadata only. In particular logging an entry cannot expose a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    /// Full identity used for ordering and retirement.
    pub id: SnippetId,
    /// Practice, baseline or follow-up.
    pub role: Role,
    /// Authored matching context.
    pub context: &'static str,
    /// Authored template identity.
    pub family: &'static str,
    /// Length and punctuation buckets on decoded bytes.
    pub bands: Bands,
}

struct Snippet {
    metadata: Metadata,
    decoded: String,
}

/// A candidate start position, including possible final, unmatched units.
/// Not an opportunity until the ordered pair predicate accepts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Posting {
    /// Scope of the offset. Never look for the next unit in another snippet.
    pub id: SnippetId,
    /// Zero-based decoded ASCII unit, not a TSV byte offset.
    pub offset: TextUnitIndex,
}

/// A static bank rejected before the first exercise. Never echo payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankError {
    /// Invalid line endings, number of columns or metadata name.
    Format,
    /// A practice/check role appeared in the wrong source.
    Role,
    /// Malformed escape, invalid character or unsupported length.
    Payload,
    /// Decoded bytes disagree with the language-prefixed stable ID.
    Identity,
    /// An item was repeated, even within a single role.
    Duplicate,
    /// A template family crosses a role boundary.
    Family,
    /// A prefix bound or candidate ordinal cannot be represented.
    Prefix,
    /// The owner or material no longer matches the proposed check.
    Binding,
}

impl std::fmt::Display for BankError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid bundled code bank: {self:?}")
    }
}
impl std::error::Error for BankError {}

#[derive(Clone, Copy)]
enum File {
    Practice,
    Reserved,
}

fn name(value: &str) -> bool {
    value
        .split('-')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase()))
}

fn parse(language: Language, file: File, line: &'static str) -> Result<Snippet, BankError> {
    let mut fields = line.split('\t');
    let (Some(id), Some(role), Some(context), Some(family), Some(raw), None) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ) else {
        return Err(BankError::Format);
    };
    if !name(context) || !name(family) {
        return Err(BankError::Format);
    }
    let role = match (file, role) {
        (File::Practice, "practice") => Role::Practice,
        (File::Reserved, "baseline") => Role::Baseline,
        (File::Reserved, "follow-up") => Role::FollowUp,
        (File::Practice | File::Reserved, _) => return Err(BankError::Role),
    };
    let decoded = decode(raw).map_err(|_reason| BankError::Payload)?;
    // First bank encoding: one ASCII byte per training unit, including LF.
    if !SNIPPET_UNITS.contains(&decoded.len())
        || !decoded
            .bytes()
            .all(|b| b == b'\n' || b == b' ' || b.is_ascii_graphic())
    {
        return Err(BankError::Payload);
    }
    if id.split_once('-')
        != Some((
            cadence_core::code::key(language),
            fingerprint(&decoded).to_hex().as_str(),
        ))
    {
        return Err(BankError::Identity);
    }
    Ok(Snippet {
        metadata: Metadata {
            id: SnippetId(id),
            role,
            context,
            family,
            bands: Bands::of(&decoded),
        },
        decoded,
    })
}

/// One shipped language. The fixed inputs bound memory to one decoded copy
/// of each snippet and one posting per unit. No private or imported text.
pub struct Bank {
    revision: Revision,
    items: BTreeMap<SnippetId, Snippet>,
    starts: BTreeMap<u8, Vec<Posting>>,
}

impl Bank {
    /// Load before practice. Corpus qualification additionally checks lexical
    /// families, coverage, layout, manifest digests and plain-pack overlap.
    ///
    /// # Errors
    /// Invalid bundled metadata, payload or ID.
    pub fn shipped(language: Language) -> Result<Self, BankError> {
        let (practice, reserved) = match language {
            Language::Rust => (
                include_str!("../../../../corpus/coach-rust-practice-v1.tsv"),
                include_str!("../../../../corpus/coach-rust-reserved-v1.tsv"),
            ),
            Language::Shell => (
                include_str!("../../../../corpus/coach-shell-practice-v1.tsv"),
                include_str!("../../../../corpus/coach-shell-reserved-v1.tsv"),
            ),
            Language::Python => (
                include_str!("../../../../corpus/coach-python-practice-v1.tsv"),
                include_str!("../../../../corpus/coach-python-reserved-v1.tsv"),
            ),
            Language::TypeScript => (
                include_str!("../../../../corpus/coach-typescript-practice-v1.tsv"),
                include_str!("../../../../corpus/coach-typescript-reserved-v1.tsv"),
            ),
        };
        Self::load(language, practice, reserved)
    }

    fn load(
        language: Language,
        practice: &'static str,
        reserved: &'static str,
    ) -> Result<Self, BankError> {
        let mut items = BTreeMap::new();
        let mut families = BTreeMap::new();
        for (file, source) in [(File::Practice, practice), (File::Reserved, reserved)] {
            if source.contains('\r') || !source.ends_with('\n') {
                return Err(BankError::Format);
            }
            for line in source.lines() {
                let item = parse(language, file, line)?;
                let meta = item.metadata;
                if items.insert(meta.id, item).is_some() {
                    return Err(BankError::Duplicate);
                }
                if families
                    .insert(meta.family, meta.role)
                    .is_some_and(|prior| prior != meta.role)
                {
                    return Err(BankError::Family);
                }
            }
        }
        let mut starts = BTreeMap::<u8, Vec<Posting>>::new();
        for (&id, item) in &items {
            for (i, byte) in item.decoded.bytes().enumerate() {
                let position = u32::try_from(i).map_err(|_wide| BankError::Payload)?;
                let offset = TextUnitIndex::new(position).map_err(|_wide| BankError::Payload)?;
                starts.entry(byte).or_default().push(Posting { id, offset });
            }
        }
        let revision = Revision {
            language,
            pack: fingerprint(match language {
                Language::Rust => include_str!("../../../../corpus/code-rust-v1.tsv"),
                Language::Shell => include_str!("../../../../corpus/code-shell-v1.tsv"),
                Language::Python => include_str!("../../../../corpus/code-python-v1.tsv"),
                Language::TypeScript => include_str!("../../../../corpus/code-typescript-v1.tsv"),
            }),
            practice: fingerprint(practice),
            reserved: fingerprint(reserved),
        };
        Ok(Self {
            revision,
            items,
            starts,
        })
    }

    /// Both file identities, never truncated to a numeric prefix.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// The complete stable order, independent of source order.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = Metadata> + '_ {
        self.items.values().map(|item| item.metadata)
    }

    /// Start offsets in stable ID and decoded position order. A single colon
    /// is a candidate start but does not establish the pair `::`.
    #[must_use]
    pub fn starts(&self, first: u8) -> &[Posting] {
        self.starts.get(&first).map_or(&[], Vec::as_slice)
    }
}
