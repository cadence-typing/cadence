//! #113: full receipt, learner age, live provenance and measurement identity.

use std::num::NonZeroUsize;

use cadence_core::chunks::word_pairs::Role;
use cadence_core::progress::{ContentClass, ProgressStatus, SessionProgress, Track};
use cadence_core::word_window::{WordContext, WordMeasurement};
use cadence_core::{ContentDigest, Layout, Micros, SessionId};

use super::{TestResult, rekey, word_pairs::save};
use crate::{ProgressStore, StoreError};

const CORPUS: ContentDigest = ContentDigest::from_bytes([42; 32]);
const POLICY: ContentDigest = ContentDigest::from_bytes([71; 32]);
const CEILING: Micros = Micros::from_us(1_500_000);

fn record(
    store: &mut ProgressStore,
    id: u64,
    day: i64,
    pairs: bool,
    change: impl FnOnce(&mut SessionProgress),
) -> TestResult {
    let checkpoint = save(id, pairs)?;
    let mut progress = checkpoint.progress.clone();
    progress.day = day;
    progress.layout = Some(Layout::Us);
    progress.corpus_digest = CORPUS.to_hex();
    progress.policy_digest = POLICY.to_hex();
    change(&mut progress);
    let save = rekey(&checkpoint, 1, progress)?;
    assert!(store.apply_checkpoint(&save)?.created);
    assert!(!store.apply_checkpoint(&save)?.created);
    Ok(())
}

#[test]
fn learner_age_selects_membership_but_durable_identity_orders_the_read() -> TestResult {
    let profile = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(profile.path())?;
    record(&mut store, 1, 10, true, |_| {})?;
    record(&mut store, 2, 12, true, |_| {})?;
    record(&mut store, 3, 11, true, |p| {
        p.content_class = ContentClass::Operators
    })?;
    record(&mut store, 4, 13, false, |_| {})?;
    record(&mut store, 5, 14, true, |p| {
        p.status = ProgressStatus::Abandoned
    })?;
    record(&mut store, 6, 15, true, |_| {})?;
    store.mark_synthetic(SessionId::new(6)?)?;
    drop(store);
    let mut store = ProgressStore::open_in(profile.path())?;
    let startup = store.bootstrap(6)?;
    let mut visited = Vec::new();
    let mut admitted = Vec::new();
    let requested = WordMeasurement::new(Layout::Us, CORPUS, POLICY, CEILING);
    let horizon = NonZeroUsize::new(4).ok_or("zero")?;
    let at = WordContext::ShortStart;
    store.visit_recent_words(&startup, horizon, |progress, sample| {
        visited.push(sample.session().get());
        if requested.accepts_live(progress, sample, at, at, Role::Ordinary) {
            admitted.push(sample.session().get());
        }
        Ok(())
    })?;
    // Session 4 supplies no invented samples, but it still ages session 1
    // out. Neither retries nor session 6 can move that boundary.
    assert_eq!(visited, [2, 3, 5]);
    assert_eq!(admitted, [2, 3]);
    assert!(
        store
            .visit_recent_words(&store.bootstrap(3)?, horizon, |_, _| Ok(()))
            .is_err()
    );
    store.mark_synthetic(SessionId::new(2)?)?;
    assert!(matches!(
        store.visit_recent_words(&startup, horizon, |_, _| Ok(())),
        Err(StoreError::StaleSequence)
    ));
    Ok(())
}

#[test]
fn every_measurement_coordinate_is_bound_without_truncating_digests() -> TestResult {
    let profile = tempfile::tempdir()?;
    let mut store = ProgressStore::open_in(profile.path())?;
    record(&mut store, 1, 1, true, |_| {})?;
    let startup = store.bootstrap(1)?;
    let at = WordContext::ShortStart;
    let wanted = WordMeasurement::new(Layout::Us, CORPUS, POLICY, CEILING);
    let mut visited = false;
    store.visit_recent_words(&startup, NonZeroUsize::MIN, |progress, sample| {
        visited = true;
        let accepts = |p: &SessionProgress| wanted.accepts_live(p, sample, at, at, Role::Ordinary);
        assert!(accepts(progress));
        for role in [Role::Baseline, Role::Drill, Role::FollowUp] {
            assert!(!wanted.accepts_live(progress, sample, at, at, role));
        }
        assert!(!wanted.accepts_live(progress, sample, at, WordContext::ShortEnd, Role::Ordinary));
        for status in [ProgressStatus::Running, ProgressStatus::Abandoned] {
            assert!(!accepts(&SessionProgress {
                status,
                ..progress.clone()
            }));
        }
        for layout in [None, Some(Layout::Uk), Some(Layout::Custom)] {
            assert!(!accepts(&SessionProgress {
                layout,
                ..progress.clone()
            }));
        }
        for content_class in [ContentClass::Code, ContentClass::Imported] {
            assert!(!accepts(&SessionProgress {
                content_class,
                ..progress.clone()
            }));
        }
        assert!(!accepts(&SessionProgress {
            pack_digest: Some(POLICY.to_hex()),
            ..progress.clone()
        }));
        let mut different = progress.clone();
        different.tracks[0].track = Track::Benchmark;
        assert!(!accepts(&different));
        let changed = |digest: ContentDigest| {
            let mut bytes = *digest.as_bytes();
            bytes[31] ^= 1;
            ContentDigest::from_bytes(bytes)
        };
        for query in [
            WordMeasurement::new(Layout::Us, changed(CORPUS), POLICY, CEILING),
            WordMeasurement::new(Layout::Us, CORPUS, changed(POLICY), CEILING),
            WordMeasurement::new(Layout::Us, CORPUS, POLICY, Micros::from_us(1_499_999)),
        ] {
            assert!(!query.accepts_live(progress, sample, at, at, Role::Ordinary));
        }
        Ok(())
    })?;
    assert!(visited);
    Ok(())
}
