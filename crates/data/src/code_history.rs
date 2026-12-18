//! Startup-only projection for programming. The language and mode horizon
//! is independent of daily word practice, ordinary packs and synthetic runs.
use crate::error::read_integer;
use crate::{ProgressStore, StoreError, records};
use cadence_core::code::Mode;
use cadence_core::code_history::{History, Query};
use cadence_core::progress::Evidence;
use cadence_core::{CoreError, SessionId};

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
