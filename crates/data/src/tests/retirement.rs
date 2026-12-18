//! Writer races, corruption and offline restore. Crash points run in the
//! separate test-faults persistence campaign.

use super::TestResult;
use crate::{
    ProgressStore, StoreError,
    retirement::{Checks, Outcome},
};
use cadence_core::retirement::{Item, Ordinal, Request, Run};
use cadence_core::{ContentDigest, SessionId};
use std::{collections::BTreeSet, num::NonZeroU64};

fn start(store: &mut ProgressStore) -> Result<(Run, BTreeSet<Item>), Box<dyn std::error::Error>> {
    let Checks::Ready { run, retired } = store.begin_checks(SessionId::FIRST)? else {
        return Err("checks unexpectedly disabled".into());
    };
    Ok((run, retired))
}

fn request(run: Run) -> Result<Request, Box<dyn std::error::Error>> {
    Ok(Request {
        run,
        item: Item::parse(&format!("rust-{}", "a".repeat(64)))?,
        bank: ContentDigest::from_bytes([1; 32]),
        check: ContentDigest::from_bytes([2; 32]),
        ordinal: Ordinal(NonZeroU64::MIN),
    })
}

#[test]
fn language_upgrade_preserves_unscored_receipts_and_rejects_future_items() -> TestResult {
    let home = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(home.path())?;
    let (run, _) = start(&mut store)?;
    let rust = request(run)?;
    assert_eq!(store.retire(&rust)?, Outcome::Recorded);
    let original = crate::retirement::export(&store.connection)?;
    // Schema 9 and 10 have identical tables; only allowed identities differ.
    store
        .connection
        .execute("UPDATE schema_info SET version=9", [])?;
    drop(store);
    let mut migrated = ProgressStore::open_in(home.path())?;
    assert_eq!(
        crate::schema::inspect(&migrated.connection)?,
        crate::SUPPORTED_SCHEMA
    );
    assert_eq!(crate::retirement::export(&migrated.connection)?, original);
    let (next, retired) = start(&mut migrated)?;
    assert_eq!(retired, BTreeSet::from([rust.item]));
    assert_eq!(next.profile, run.profile);
    assert!(next.generation > run.generation);
    for (ordinal, name) in [(1, "python"), (2, "typescript")] {
        let mut newer = request(next)?;
        newer.item = Item::parse(&format!("{name}-{}", "a".repeat(64)))?;
        newer.ordinal = Ordinal(NonZeroU64::new(ordinal).ok_or("ordinal")?);
        assert_eq!(migrated.retire(&newer)?, Outcome::Recorded);
    }
    migrated
        .connection
        .execute("UPDATE schema_info SET version=9", [])?;
    drop(migrated);
    assert!(matches!(
        ProgressStore::open_in(home.path()),
        Err(StoreError::Corrupt(_))
    ));
    Ok(())
}

#[test]
fn only_an_exact_retry_in_the_issuing_run_recovers_a_receipt() -> TestResult {
    let home = tempfile::tempdir()?;
    let other = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(home.path())?;
    let mut foreign = ProgressStore::open_in(other.path())?;
    let (run, initial) = start(&mut store)?;
    assert!(initial.is_empty());
    let first = request(run)?;
    let (other_run, _) = start(&mut foreign)?;
    assert_ne!(other_run.profile, run.profile);
    assert_eq!(foreign.retire(&first)?, Outcome::Refused);
    assert_eq!(store.retire(&first)?, Outcome::Recorded);
    assert_eq!(store.retire(&first)?, Outcome::Replay);
    let mut changed = first.clone();
    changed.check = ContentDigest::from_bytes([3; 32]);
    assert_eq!(store.retire(&changed)?, Outcome::Refused);
    let mut bank = [1; 32];
    bank[31] = 2;
    changed = first.clone();
    changed.bank = ContentDigest::from_bytes(bank);
    assert_eq!(store.retire(&changed)?, Outcome::Refused);
    changed = first.clone();
    changed.item = Item::parse(&format!("shell-{}", "b".repeat(64)))?;
    assert_eq!(store.retire(&changed)?, Outcome::Refused);
    changed.ordinal = Ordinal(NonZeroU64::new(2).ok_or("ordinal")?);
    assert_eq!(store.retire(&changed)?, Outcome::Recorded);
    assert!(store.session_history()?.is_empty());
    drop(store);
    let mut reopened = ProgressStore::open_in(home.path())?;
    assert_eq!(reopened.retire(&first)?, Outcome::Refused);
    let (next, retired) = start(&mut reopened)?;
    assert_eq!(next.profile, run.profile);
    assert_eq!(next.session, run.session);
    assert!(next.generation > run.generation);
    assert_eq!(retired, BTreeSet::from([first.item.clone(), changed.item]));
    assert_eq!(reopened.retire(&first)?, Outcome::Refused);
    assert_eq!(reopened.retire(&request(next)?)?, Outcome::Refused);
    Ok(())
}

#[test]
fn failed_insert_rolls_back_and_exhausted_generation_never_reopens() -> TestResult {
    let home = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(home.path())?;
    let (run, _) = start(&mut store)?;
    let first = request(run)?;
    store.connection.execute_batch("CREATE TRIGGER no_count BEFORE UPDATE OF retired ON check_ledger BEGIN SELECT RAISE(ABORT,'write failed'); END;")?;
    assert!(store.retire(&first).is_err());
    store.connection.execute_batch("DROP TRIGGER no_count;")?;
    assert_eq!(store.retire(&first)?, Outcome::Recorded);
    store
        .connection
        .execute("UPDATE check_ledger SET generation=?1", [i64::MAX])?;
    assert!(matches!(
        store.begin_checks(SessionId::FIRST),
        Err(StoreError::IntegerRange { .. })
    ));
    assert_eq!(store.retire(&first)?, Outcome::Refused);
    Ok(())
}

#[test]
fn backup_export_and_restore_keep_unscored_retirements_but_never_grant_freshness() -> TestResult {
    let home = tempfile::tempdir()?;
    let copy = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(home.path())?;
    let (run, _) = start(&mut store)?;
    let first = request(run)?;
    assert_eq!(store.retire(&first)?, Outcome::Recorded);
    let backup = home.path().join("snapshot");
    store.backup_to(&backup)?;
    ProgressStore::restore(copy.path(), &backup)?;
    let mut restored = ProgressStore::open_in(copy.path())?;
    assert_eq!(restored.begin_checks(SessionId::FIRST)?, Checks::Restored);
    assert_eq!(restored.retire(&first)?, Outcome::Refused);
    let file = copy.path().join("export.json");
    restored.export_to(&file)?;
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(file)?)?;
    let checks = &value["code_checks"];
    assert_eq!(checks["restored"], true);
    assert_eq!(checks["retirements"][0]["item"], first.item.key());
    assert_eq!(checks["retirements"][0]["bank"], first.bank.to_hex());
    assert_eq!(value["sessions"], serde_json::json!([]));
    let original = rusqlite::Connection::open(backup)?;
    assert!(
        !original.query_row("SELECT restored FROM check_ledger", [], |r| r
            .get::<_, bool>(0))?
    );
    Ok(())
}

#[test]
fn validate_receipt_and_count_before_open_or_restore() -> TestResult {
    for damage in [
        "DELETE FROM code_retirements",
        "UPDATE code_retirements SET check_id=zeroblob(32)",
        "UPDATE code_retirements SET item='private text'",
    ] {
        let home = tempfile::tempdir()?;
        let copy = tempfile::tempdir()?;
        let mut store = ProgressStore::open_in(home.path())?;
        let (run, _) = start(&mut store)?;
        assert_eq!(store.retire(&request(run)?)?, Outcome::Recorded);
        store.connection.execute_batch(damage)?;
        drop(store);
        let file = home.path().join(crate::paths::DATABASE_FILE);
        assert!(matches!(
            ProgressStore::open_in(home.path()),
            Err(StoreError::Corrupt(_))
        ));
        assert!(matches!(
            ProgressStore::restore(copy.path(), &file),
            Err(StoreError::Corrupt(_))
        ));
        assert!(!copy.path().join(crate::paths::DATABASE_FILE).exists());
    }
    Ok(())
}

#[test]
fn schema_eight_upgrades_but_a_restored_old_backup_is_not_proof_of_non_exposure() -> TestResult {
    let home = tempfile::tempdir()?;
    let copy = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(home.path())?;
    let checkpoint = super::word_pairs::save(1, true)?;
    store.apply_checkpoint(&checkpoint)?;
    store
        .connection
        .execute_batch(crate::schema::REMOVE_RETIREMENTS)?;
    store
        .connection
        .execute("UPDATE schema_info SET version=8", [])?;
    drop(store);
    let file = home.path().join(crate::paths::DATABASE_FILE);
    assert_eq!(ProgressStore::restore(copy.path(), &file)?.schema, 8);
    let mut upgraded = ProgressStore::open_in(home.path())?;
    let mut restored = ProgressStore::open_in(copy.path())?;
    assert_eq!(upgraded.session_history()?, restored.session_history()?);
    let session = upgraded.bootstrap(1)?.next_session;
    assert!(matches!(
        upgraded.begin_checks(session)?,
        Checks::Ready { .. }
    ));
    assert_eq!(restored.begin_checks(session)?, Checks::Restored);
    Ok(())
}
