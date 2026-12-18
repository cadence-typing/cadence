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
pub struct Programming {
    /// Effective setting for the requested plan; Off still permits Progress.
    pub setting: cadence_core::code::Setting,
    /// Entry point, separate from the scopes that may be inspected.
    pub mode: Mode,
    /// One catalog per shipped language and reporting mode.
    pub catalogs: Vec<Query>,
    /// Same policy floor as the active trainer.
    pub minimum: cadence_core::word_window::Support,
}
impl crate::StoreBootstrap {
    /// Resolve the language on the writer before returning startup evidence.
    /// # Errors
    /// Refuses a catalog mismatch or any partial history read.
    pub fn with_queries(self, store: &ProgressStore, queries: Queries) -> Result<Self, StoreError> {
        let mut startup = self.with_words(store, queries.words)?;
        startup.code = None;
        startup.code_progress.clear();
        let Some(input) = queries.programming else {
            return Ok(startup);
        };
        let selected = cadence_core::code::language(input.setting, startup.prior_language);
        let (retired, restored) = crate::retirement::exclusions(&store.connection)?;
        for query in input.catalogs {
            let active = Some(query.revision.language) == selected && query.mode == input.mode;
            let (history, visited) = store.read_code(query)?;
            let scope = history
                .report(visited, input.minimum, &retired, restored)
                .map_err(|error| StoreError::Corrupt(error.to_string()))?;
            if startup
                .code_progress
                .iter()
                .any(|s| s.track == scope.track && s.mode == scope.mode)
            {
                return Err(StoreError::InvalidCheckpoint(
                    "duplicate programming scope".into(),
                ));
            }
            startup.code_progress.push(scope);
            if active {
                startup.code = Some(history);
            }
        }
        if selected.is_some() && startup.code.is_none() {
            return Err(StoreError::InvalidCheckpoint(
                "missing programming catalog".into(),
            ));
        }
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
        self.read_code(query).map(|(history, _)| history)
    }

    fn read_code(&self, query: Query) -> Result<(History, usize), StoreError> {
        let mut visited = 0_usize;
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
            visited = visited
                .checked_add(1)
                .ok_or_else(|| StoreError::Corrupt("code session count overflow".into()))?;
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
        Ok((history, visited))
    }
}
