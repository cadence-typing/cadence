//! Read the learner's session horizon in durable sample order. Keep only
//! receipt identities at startup, never another copy of the chunk history.

use std::num::NonZeroUsize;

use cadence_core::CoreError;
use cadence_core::progress::{Checkpoint, Evidence, SaveKey, SessionProgress};
use cadence_core::word_window::{WordHistory, WordQuery, WordSample};

use crate::error::sql_integer;
use crate::{ProgressStore, StoreBootstrap, StoreError, records};

/// The learner and prose share a startup read, but not necessarily the same
/// history length. Refuse a request that could silently truncate a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WordSources {
    pub(crate) keys: Vec<SaveKey>,
    pub(crate) capacity: usize,
}

impl StoreBootstrap {
    /// Complete an optional daily read while the writer still owns startup.
    /// No partially built distribution is returned on failure.
    ///
    /// # Errors
    /// Any failed receipt check, decode or measurement invalidates the read.
    pub fn with_words(
        mut self,
        store: &ProgressStore,
        query: Option<WordQuery>,
    ) -> Result<Self, StoreError> {
        self.words = if let Some(query) = query {
            let horizon = query.sessions;
            let mut book = WordHistory::new(query);
            store.visit_recent_words(&self, horizon, |progress, sample| {
                book.append_live(progress, sample)
            })?;
            Some(book)
        } else {
            None
        };
        Ok(self)
    }
}

impl ProgressStore {
    /// Stream the learner's newest live daily sessions, ordered by durable ID
    /// after selecting by learner age. Quiet, interrupted and older-encoding
    /// sessions still occupy their place. The consumer checks compatibility
    /// and completion; no totals are expanded into invented observations.
    ///
    /// # Errors
    /// Refuses a short bootstrap, changed provenance or receipt, corrupt rows
    /// or an observation the consumer rejects. Discard partial results.
    pub fn visit_recent_words(
        &self,
        startup: &StoreBootstrap,
        horizon: NonZeroUsize,
        mut consume: impl FnMut(&SessionProgress, WordSample) -> Result<(), CoreError>,
    ) -> Result<(), StoreError> {
        let sources = &startup.word_sources;
        if horizon.get() > sources.capacity {
            return Err(StoreError::InvalidCheckpoint(
                "insufficient learner history requested at startup".into(),
            ));
        }
        let mut keys: Vec<_> = sources
            .keys
            .iter()
            .rev()
            .take(horizon.get())
            .copied()
            .collect();
        keys.sort_unstable_by_key(|key| key.session);
        let mut provenance = self
            .connection
            .prepare("SELECT provenance FROM sessions WHERE session_id=?1")?;
        for key in keys {
            let id = sql_integer(key.session.get(), "session_id")?;
            // Synthetic marking can change provenance without a new receipt.
            let origin: String = provenance.query_row([id], |row| row.get(0))?;
            if origin != "live" {
                return Err(StoreError::StaleSequence);
            }
            let checkpoint = self.word_checkpoint(key)?;
            self.visit_checkpoint_words(&checkpoint, |sample| {
                consume(&checkpoint.progress, sample)
            })?;
        }
        Ok(())
    }

    /// Stream one selected session into a private rebuild, in exercise and
    /// target order, without materialising the session's chunk history.
    /// Unlike `visit_recent_words`, this also reads diagnostic synthetic runs.
    ///
    /// # Errors
    /// Missing or stale checkpoint, invalid chain, damaged payload, or an
    /// observation the caller cannot retain. Discard the partial rebuild.
    pub fn visit_word_samples(
        &self,
        key: SaveKey,
        consume: impl FnMut(WordSample) -> Result<(), CoreError>,
    ) -> Result<(), StoreError> {
        self.visit_checkpoint_words(&self.word_checkpoint(key)?, consume)
    }

    fn word_checkpoint(&self, key: SaveKey) -> Result<Checkpoint, StoreError> {
        let stored = records::load_session(&self.connection, key.session)?
            .ok_or(StoreError::StaleSequence)?;
        if stored.checkpoint.key != key {
            return Err(StoreError::StaleSequence);
        }
        Ok(stored.checkpoint)
    }

    fn visit_checkpoint_words(
        &self,
        checkpoint: &Checkpoint,
        mut consume: impl FnMut(WordSample) -> Result<(), CoreError>,
    ) -> Result<(), StoreError> {
        let key = checkpoint.key;
        let Evidence::Chunked(batch) = &checkpoint.evidence else {
            return Ok(());
        };
        let session = sql_integer(key.session.get(), "session_id")?;
        let corrupt = |error: CoreError| StoreError::Corrupt(error.to_string());
        crate::chunk_rows::visit(&self.connection, session, |chunk| {
            if chunk.seq > batch.through {
                return Err(StoreError::Corrupt(
                    "chunk past checkpoint watermark".into(),
                ));
            }
            for sample in WordSample::in_chunk(key.session, &chunk).map_err(corrupt)? {
                consume(sample).map_err(corrupt)?;
            }
            Ok(())
        })
    }
}
