//! Complete wire-independent identities for the writer's one-use code checks.
//! These contain no snippet text and confer no display permission.

mod delivery;
pub use delivery::{Command, Input, Permit, Selection, Stream};

use std::num::NonZeroU64;

use crate::{ContentDigest, CoreError, SessionId};

/// A language-prefixed SHA-256 of the decoded units, independent of bank
/// version and check role. The offline corpus validator verifies the hash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Item(String);

impl std::borrow::Borrow<str> for Item {
    fn borrow(&self) -> &str {
        self.key()
    }
}

impl Item {
    /// Parse the exact canonical v1 bank identity without accepting arbitrary
    /// strings in persisted learning data.
    ///
    /// # Errors
    /// Unknown language, wrong length, non-ASCII or noncanonical digest.
    pub fn parse(key: &str) -> Result<Self, CoreError> {
        let digest = key
            .split_once('-')
            .and_then(|(prefix, hex)| crate::code::parse(prefix).map(|_| hex));
        if digest.is_some_and(|hex| {
            hex.len() == 64 && hex.bytes().all(|c| matches!(c,b'0'..=b'9'|b'a'..=b'f'))
        }) {
            Ok(Self(key.to_owned()))
        } else {
            Err(CoreError::InvalidIdentity {
                kind: "code check",
                reason: "invalid stable item identity",
            })
        }
    }

    /// Language encoded by this canonical stable ID.
    ///
    /// # Errors
    /// Reject an inconsistent in-memory identity rather than guessing a language.
    pub fn language(&self) -> Result<crate::code::Language, CoreError> {
        self.key()
            .split_once('-')
            .and_then(|(prefix, _)| crate::code::parse(prefix))
            .ok_or(CoreError::InvalidIdentity {
                kind: "code check",
                reason: "invalid language",
            })
    }

    /// Exact cross-revision key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.0
    }
}

/// One database-scoped opening, durably advanced even without any score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Full database identity, not a path or display name.
    pub profile: ContentDigest,
    /// Session proposed by the startup writer.
    pub session: SessionId,
    /// Monotonic writer generation, never inferred from the session number.
    pub generation: NonZeroU64,
}

/// A distinct display request within the run, reused only for an exact retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ordinal(pub NonZeroU64);

/// Full immutable owner of a proposed retirement. Compare the entire value
/// when a success or failure returns; a session number alone is not enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Issuing database, session and generation.
    pub run: Run,
    /// Distinct request within this generation.
    pub ordinal: Ordinal,
    /// Stable content across banks.
    pub item: Item,
    /// Full SHA-256 of the reserved bank.
    pub bank: ContentDigest,
    /// Digest of the complete check scope, including the practice revision.
    pub check: ContentDigest,
}
