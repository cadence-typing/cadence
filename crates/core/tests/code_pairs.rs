#![cfg(test)]
//! Schema 9 code deltas: canonical, text-free, bounded and disjoint.

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::code_pairs::{CodePairs, Purpose, Revision};
use cadence_core::chunks::word_pairs::{Exclusion, Outcome};
use cadence_core::code::{Language, Pair};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::Track;
use cadence_core::retirement::Item;
use cadence_core::{ContentDigest, Micros};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn batch(purpose: Purpose) -> TestResult<CodePairs> {
    Ok(CodePairs::new(
        Item::parse(&format!("rust-{}", "af".repeat(32)))?,
        Revision {
            language: Language::Rust,
            pack: ContentDigest::from_bytes([7; 32]),
            practice: ContentDigest::from_bytes([8; 32]),
            reserved: ContentDigest::from_bytes([9; 32]),
        },
        purpose,
        20,
        Micros::from_us(250_000),
    )?)
}

fn delta(track: Track) -> TestResult<ObservationChunk> {
    let empty = SessionLearning::new(PlanRecord {
        seed: 1,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    Ok(ObservationChunk::between(1, track, &empty, &empty)?)
}

#[test]
fn contiguous_prefix_is_checked_before_mutation_and_digest_matches_storage() -> TestResult {
    let mut pairs = batch(Purpose::Mixed)?;
    let correct = Outcome::Timed(Micros::from_us(250_000));
    assert!(
        delta(Track::CodeRust)?
            .with_code_pairs(pairs.clone())
            .is_err()
    );
    assert!(pairs.push(0, correct).is_err());
    assert!(pairs.push(2, correct).is_err());
    assert!(pairs.push(1, Outcome::Timed(Micros::ZERO)).is_err());
    assert!(
        pairs
            .push(1, Outcome::Timed(Micros::from_us(250_001)))
            .is_err()
    );
    pairs.push(1, correct)?;
    assert!(pairs.push(1, correct).is_err());
    for index in 2..20 {
        pairs.push(index, Outcome::Excluded(Exclusion::Miss))?;
    }
    assert!(pairs.push(20, correct).is_err());
    assert_eq!(pairs.observations().len(), 19);
    for track in [Track::Words, Track::Prose, Track::CodeShell] {
        assert!(delta(track)?.with_code_pairs(pairs.clone()).is_err());
    }
    let chunk = delta(Track::CodeRust)?.with_code_pairs(pairs)?;
    let encoded = chunk.encode()?;
    assert_eq!(
        chunk.digest()?.as_bytes(),
        &<[u8; 32]>::from(Sha256::digest(&encoded))
    );
    let decoded = ObservationChunk::decode(&encoded)?;
    assert_eq!(decoded, chunk);
    let value: Value = serde_json::from_slice(&encoded)?;
    assert_eq!(value["encoding"], 3);
    assert_eq!(value["code_pairs"]["observations"][0], 250000);
    assert_eq!(value["code_pairs"]["observations"][1], "miss");
    assert_eq!(value["code_pairs"]["purpose"], json!(["mixed", null]));
    for (key, wrong) in [
        ("last", json!(18)),
        ("last", json!(300)),
        ("pack", json!("a".repeat(63))),
        ("practice", json!("F".repeat(64))),
        ("reserved", json!("g".repeat(64))),
        ("purpose", json!(["baseline", null])),
        ("observations", json!(["not a reason"])),
        ("observations", json!([0])),
        ("observations", json!([])),
        ("payload", json!("private")),
    ] {
        let mut bad = value.clone();
        bad["code_pairs"][key] = wrong;
        assert!(
            ObservationChunk::decode(&serde_json::to_vec(&bad)?).is_err(),
            "{key}"
        );
    }
    Ok(())
}

#[test]
fn each_directed_role_binds_the_ordered_pair_and_never_folds_into_word_totals() -> TestResult {
    let mut hashes = std::collections::BTreeSet::new();
    for pair in [
        Pair {
            first: b'-',
            second: b'>',
        },
        Pair {
            first: b'=',
            second: b'>',
        },
    ] {
        for purpose in [
            Purpose::Baseline(pair),
            Purpose::Drill(pair),
            Purpose::FollowUp(pair),
        ] {
            let mut rows = batch(purpose)?;
            rows.push(1, Outcome::Excluded(Exclusion::Edit))?;
            let chunk = delta(Track::CodeRust)?.with_code_pairs(rows)?;
            assert!(hashes.insert(chunk.digest()?));
            assert_eq!(ObservationChunk::decode(&chunk.encode()?)?, chunk);
            let mut ordinary = SessionLearning::new(PlanRecord {
                seed: 1,
                mode: PlannerMode::ColdStart,
                focus: vec![],
            });
            let before = ordinary.clone();
            chunk.fold_into(&mut ordinary)?;
            assert_eq!(before, ordinary);
        }
    }
    Ok(())
}
