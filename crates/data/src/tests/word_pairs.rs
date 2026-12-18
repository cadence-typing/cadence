//! Schema 7 → 8 mixed-version durability (#112).

use cadence_core::chunks::word_pairs::{Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::chunks::{GENESIS, chain};
use cadence_core::learning::{KeyLane, PlanRecord, PlannerMode, SessionLearning, Skill, SkillKey};
use cadence_core::progress::{Checkpoint, Evidence, ProgressStatus, Track};
use cadence_core::{Layout, Micros, TextUnitIndex, TrainingChar, WordId};
use rusqlite::Connection;

use super::{TestResult, checkpoint, chunked};
use crate::{ProgressStore, SUPPORTED_SCHEMA, StoreError, paths::DATABASE_FILE};

pub(super) fn save(id: u64, extended: bool) -> Result<Checkpoint, Box<dyn std::error::Error>> {
    let mut base = checkpoint(id, 1, ProgressStatus::Completed)?;
    let track = base.progress.tracks.first_mut().ok_or("missing track")?;
    track.track = Track::Words;
    track.correct_digits = 0;
    let mut totals = SessionLearning::new(PlanRecord {
        seed: 7,
        mode: PlannerMode::ColdStart,
        focus: Vec::new(),
    });
    let a = TrainingChar::new('t', Layout::Us)?;
    let b = TrainingChar::new('h', Layout::Us)?;
    let key = SkillKey {
        lane: KeyLane::Main,
        skill: Skill::Bigram(a, b),
    };
    let gap = Micros::from_us(117_000);
    totals.observe_skill(key, false, Some(gap))?;
    totals.observe_word(WordId::new(4)?, false)?;
    let Evidence::Chunked(mut batch) = chunked(&[totals])? else {
        return Err("expected chunked evidence".into());
    };
    if extended {
        let mut pairs = WordPairs::new(Micros::from_us(1_500_000))?;
        pairs.push(WordPair {
            position: TextUnitIndex::new(1)?,
            target: [a, b],
            word: ServedWord {
                id: WordId::new(4)?,
                start: TextUnitIndex::new(0)?,
                last: TextUnitIndex::new(2)?,
            },
            role: Role::Ordinary,
            outcome: Outcome::Timed(gap),
        })?;
        let chunk = batch
            .chunks
            .pop()
            .ok_or("missing chunk")?
            .with_word_pairs(pairs)?;
        batch.chain = chain(GENESIS, chunk.digest()?);
        batch.chunks.push(chunk);
    }
    Ok(Checkpoint::new(
        base.key.session,
        base.key.sequence,
        base.progress,
        Evidence::Chunked(batch),
    )?)
}

#[test]
fn migration_preserves_old_bytes_and_mixed_backup_export_and_replay() -> TestResult {
    let source = tempfile::tempdir()?;
    let target = tempfile::tempdir()?;
    let old = save(1, false)?;
    let new = save(2, true)?;
    let bytes = {
        let mut store = ProgressStore::open_in(source.path())?;
        store.apply_checkpoint(&old)?;
        store
            .connection
            .execute_batch(crate::schema::REMOVE_RETIREMENTS)?;
        // Schema 8 is a reader boundary only. The fixture contains exclusively v1 rows.
        store
            .connection
            .execute("UPDATE schema_info SET version=7", [])?;
        store.session_chunks(old.key.session)?[0].encode()?
    };
    let mut store = ProgressStore::open_in(source.path())?;
    assert_eq!(crate::schema::inspect(&store.connection)?, SUPPORTED_SCHEMA);
    assert!(!store.apply_checkpoint(&old)?.created);
    assert_eq!(store.session_chunks(old.key.session)?[0].encode()?, bytes);
    assert!(store.apply_checkpoint(&new)?.created);
    assert!(!store.apply_checkpoint(&new)?.created);
    let batch = store.session_chunks(new.key.session)?;
    assert_eq!(batch.len(), 1);
    assert_eq!(
        batch[0]
            .word_pairs()
            .ok_or("missing pairs")?
            .observations()
            .len(),
        1
    );
    let backup = source.path().join("copy.db");
    store.backup_to(&backup)?;
    ProgressStore::restore(target.path(), &backup)?;
    let reopened = ProgressStore::open_in(target.path())?;
    assert_eq!(reopened.session_history()?, store.session_history()?);
    assert_eq!(
        reopened.session_chunks(old.key.session)?[0].encode()?,
        bytes
    );
    assert_eq!(reopened.session_chunks(new.key.session)?, batch);
    let file = target.path().join("mixed.json");
    reopened.export_to(&file)?;
    let export: serde_json::Value = serde_json::from_slice(&std::fs::read(file)?)?;
    assert_eq!(export["schema_version"], SUPPORTED_SCHEMA);
    let sessions = export["sessions"].as_array().ok_or("missing sessions")?;
    for (session, encoding) in [(old, 1), (new, 2)] {
        let row = sessions
            .iter()
            .find(|row| row["session_id"] == session.key.session.get())
            .ok_or("missing session")?;
        assert_eq!(row["digest"], session.key.digest.to_hex());
        assert_eq!(row["chunks"][0]["payload"]["encoding"], encoding);
    }
    Ok(())
}

fn exercises(id: u64, count: u64) -> Result<Checkpoint, Box<dyn std::error::Error>> {
    let base = save(id, true)?;
    let Evidence::Chunked(mut batch) = base.evidence else {
        return Err("expected chunks".into());
    };
    let template = batch.chunks.pop().ok_or("missing chunk")?;
    batch.chain = GENESIS;
    for seq in 1..=count {
        let mut next = template.clone();
        next.seq = seq;
        batch.chain = chain(batch.chain, next.digest()?);
        batch.chunks.push(next);
    }
    batch.through = count;
    let mut progress = base.progress;
    let track = progress.tracks.first_mut().ok_or("missing track")?;
    let units = count.checked_mul(3).ok_or("unit count overflow")?;
    track.first_correct = units;
    track.first_attempted = units;
    track.correct_attempts = units;
    track.content_attempts = units;
    track.deletions = 0;
    track.overflow_attempts = 0;
    track.correct_units = units;
    track.active_micros = count.checked_mul(900_000).ok_or("clock overflow")?;
    progress.active_micros = track.active_micros;
    Ok(Checkpoint::new(
        base.key.session,
        base.key.sequence,
        progress,
        Evidence::Chunked(batch),
    )?)
}

#[test]
fn streamed_rebuild_matches_incremental_eviction_across_reopen_and_retries() -> TestResult {
    use cadence_core::word_window::{PairWindow, WordSample};
    let profile = tempfile::tempdir()?;
    let sessions = [save(1, false)?, exercises(2, 60)?, exercises(3, 65)?];
    let mut incremental = PairWindow::default();
    {
        let mut store = ProgressStore::open_in(profile.path())?;
        for checkpoint in &sessions {
            assert!(store.apply_checkpoint(checkpoint)?.created);
            assert!(!store.apply_checkpoint(checkpoint)?.created);
            let Evidence::Chunked(batch) = &checkpoint.evidence else {
                return Err("expected chunks".into());
            };
            for chunk in &batch.chunks {
                for sample in WordSample::in_chunk(checkpoint.key.session, chunk)? {
                    incremental.append(sample)?;
                }
            }
        }
    }
    let reopened = ProgressStore::open_in(profile.path())?;
    let mut rebuilt = PairWindow::default();
    let mut seen = 0;
    for checkpoint in &sessions {
        reopened.visit_word_samples(checkpoint.key, |sample| {
            seen += 1;
            rebuilt.append(sample)
        })?;
    }
    assert_eq!(seen, 125);
    assert_eq!(rebuilt, incremental);
    assert_eq!(rebuilt.samples().len(), 100);
    assert_eq!(
        rebuilt
            .samples()
            .filter(|s| s.session() == sessions[1].key.session)
            .count(),
        35
    );
    assert_eq!(rebuilt.distribution()?.timed_sessions, 2);
    let mut stale = sessions[2].key;
    stale.digest = sessions[1].key.digest;
    assert_eq!(
        reopened.visit_word_samples(stale, |_| panic!("stale sample")),
        Err(StoreError::StaleSequence)
    );
    Ok(())
}

#[test]
fn damaged_payload_or_wrong_reader_version_cannot_replace_a_valid_profile() -> TestResult {
    let source = tempfile::tempdir()?;
    let target = tempfile::tempdir()?;
    let old = save(1, false)?;
    let new = save(2, true)?;
    ProgressStore::open_in(target.path())?.apply_checkpoint(&old)?;
    let backup = source.path().join("copy.db");
    {
        let mut store = ProgressStore::open_in(source.path())?;
        store.apply_checkpoint(&new)?;
        store.backup_to(&backup)?;
        store
            .connection
            .execute_batch(crate::schema::REMOVE_RETIREMENTS)?;
        store
            .connection
            .execute("UPDATE schema_info SET version=7", [])?;
    }
    assert!(matches!(
        ProgressStore::open_in(source.path()),
        Err(StoreError::Corrupt(_))
    ));
    let source_db = Connection::open(source.path().join(DATABASE_FILE))?;
    assert_eq!(crate::schema::inspect(&source_db)?, 7);
    for damage in [
        "UPDATE observation_chunks SET track='prose'",
        "UPDATE observation_chunks SET payload=x'00'",
    ] {
        let copy = source.path().join("broken.db");
        std::fs::copy(&backup, &copy)?;
        {
            let db = Connection::open(&copy)?;
            db.execute_batch("DROP TRIGGER observation_chunks_are_append_only_update")?;
            db.execute(damage, [])?;
        }
        assert!(matches!(
            ProgressStore::restore(target.path(), &copy),
            Err(StoreError::Corrupt(_))
        ));
        let target_store = ProgressStore::open_in(target.path())?;
        assert_eq!(target_store.session_history()?[0].checkpoint.key, old.key);
    }
    Ok(())
}
