//! Startup-only projection for programming. The language and mode horizon
//! is independent of daily word practice, ordinary packs and synthetic runs.
use crate::error::read_integer;
use crate::{ProgressStore, StoreError, records};
use cadence_core::code::Mode;
use cadence_core::code_history::{History, Query};
use cadence_core::progress::Evidence;
use cadence_core::{CoreError, SessionId};

/// Startup dependencies; resolve alternate against the same durable read.
#[derive(Default)]
pub struct Queries {
    /// Ordinary daily word history, when applicable.
    pub words: Option<cadence_core::word_window::WordQuery>,
    /// Optional programming projection, already bound to layout and policy.
    pub programming: Option<Programming>,
}

/// No files or trainer dependency in the store. Catalogs are startup inputs.
pub enum Programming {
    /// A fixed language in daily or pack mode.
    Fixed(Query),
    /// Daily rotation needs both possible catalog identities before opening.
    Alternate {
        /// Rust catalog.
        rust: Query,
        /// Shell catalog.
        shell: Query,
    },
}
impl crate::StoreBootstrap {
    /// Resolve the language on the writer before returning startup evidence.
    /// # Errors
    /// Refuses a catalog mismatch or any partial history read.
    pub fn with_queries(self, store: &ProgressStore, queries: Queries) -> Result<Self, StoreError> {
        use cadence_core::code::{Language, Setting, language};
        let mut startup = self.with_words(store, queries.words)?;
        startup.code = match queries.programming {
            None => None,
            Some(Programming::Fixed(query)) => Some(store.code_history(query)?),
            Some(Programming::Alternate { rust, shell }) => {
                let selected = language(Setting::Alternate, startup.prior_language);
                let query = match selected {
                    Some(Language::Rust) => rust,
                    Some(Language::Shell) => shell,
                    None => {
                        return Err(StoreError::InvalidCheckpoint(
                            "missing rotating language".into(),
                        ));
                    }
                };
                if query.mode != Mode::Daily || Some(query.revision.language) != selected {
                    return Err(StoreError::InvalidCheckpoint(
                        "wrong rotating catalog".into(),
                    ));
                }
                Some(store.code_history(query)?)
            }
        };
        Ok(startup)
    }
}

impl ProgressStore {
    /// Stream the most recent matching track receipts in durable order. A
    /// live interruption ages this language without contributing attempts.
    ///
    /// # Errors
    /// Invalid query, missing receipt, damaged chain or invalid projection.
    pub fn code_history(&self, query: Query) -> Result<History, StoreError> {
        let track = query.track();
        let standalone = match query.mode {
            Mode::Daily => false,
            Mode::Pack => true,
            Mode::Track => {
                return Err(StoreError::InvalidCheckpoint(
                    "explicit track has no coach".into(),
                ));
            }
        };
        let limit = i64::try_from(query.sessions.get())
            .map_err(|_width| StoreError::InvalidCheckpoint("invalid code horizon".into()))?;
        let mut history = History::new(query);
        let mut statement = self.connection.prepare(
            "SELECT session_id FROM (
                SELECT s.session_id FROM sessions s JOIN session_tracks t USING(session_id)
                WHERE s.provenance='live' AND t.track=?1 AND
                    ((?2 AND s.content_class='code') OR
                     (NOT ?2 AND s.content_class IN ('standard','operators')))
                ORDER BY s.session_id DESC LIMIT ?3
             ) ORDER BY session_id",
        )?;
        let mut rows = statement.query(rusqlite::params![track.key(), standalone, limit])?;
        let corrupt = |e: CoreError| StoreError::Corrupt(e.to_string());
        while let Some(row) = rows.next()? {
            let raw: i64 = row.get(0)?;
            let id = SessionId::new(read_integer(raw, "session_id")?).map_err(corrupt)?;
            let stored =
                records::load_session(&self.connection, id)?.ok_or(StoreError::StaleSequence)?;
            let checkpoint = &stored.checkpoint;
            let Evidence::Chunked(batch) = &checkpoint.evidence else {
                continue;
            };
            crate::chunk_rows::visit(&self.connection, raw, |chunk| {
                if chunk.seq > batch.through {
                    return Err(StoreError::Corrupt("code chunk past watermark".into()));
                }
                history
                    .append_live(id, &checkpoint.progress, &chunk)
                    .map_err(corrupt)
            })?;
        }
        Ok(history)
    }
}
