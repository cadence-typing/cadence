#![cfg(test)]
//! Wire compatibility and per-exercise bounds for #112.

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::{Layout, Micros, TextUnitIndex, TrainingChar, WordId};
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const LEGACY: &[u8] = br#"{"encoding":1,"passages":[],"reinforced":0,"seq":1,"skills":[],"track":"words","words":[]}"#;

fn sample() -> Result<WordPair, Box<dyn std::error::Error>> {
    Ok(WordPair {
        position: TextUnitIndex::new(1)?,
        target: [
            TrainingChar::new('t', Layout::Us)?,
            TrainingChar::new('h', Layout::Us)?,
        ],
        word: ServedWord {
            id: WordId::new(42)?,
            start: TextUnitIndex::new(0)?,
            last: TextUnitIndex::new(3)?,
        },
        role: Role::Ordinary,
        outcome: Outcome::Timed(Micros::from_us(120_000)),
    })
}

#[test]
fn old_bytes_are_unchanged_and_new_rows_bind_the_digest() -> TestResult {
    let legacy = ObservationChunk::decode(LEGACY)?;
    assert_eq!(legacy.encode()?, LEGACY);
    assert_eq!(legacy.word_pairs(), None);
    let mut pairs = WordPairs::new(Micros::from_us(120_000))?;
    assert!(legacy.clone().with_word_pairs(pairs.clone()).is_err());
    pairs.push(sample()?)?;
    let extended = legacy.clone().with_word_pairs(pairs.clone())?;
    assert!(extended.clone().with_word_pairs(pairs).is_err());
    let encoded = extended.encode()?;
    use sha2::{Digest, Sha256};
    assert_eq!(
        extended.digest()?.as_bytes(),
        &<[u8; 32]>::from(Sha256::digest(&encoded))
    );
    assert_eq!(ObservationChunk::decode(&encoded)?, extended);
    assert_ne!(legacy.digest()?, extended.digest()?);
    let mut value: serde_json::Value = serde_json::from_slice(&encoded)?;
    assert_eq!(
        value["word_pairs"]["observations"][0],
        json!([1, "th", 42, 0, 3, "ordinary", 120000])
    );
    for bad in [json!(1), json!(3), json!(null)] {
        value["encoding"] = bad;
        assert!(ObservationChunk::decode(&serde_json::to_vec(&value)?).is_err());
    }
    value["encoding"] = json!(2);
    value["track"] = json!("prose");
    assert!(ObservationChunk::decode(&serde_json::to_vec(&value)?).is_err());
    value["track"] = json!("words");
    for (index, replacement) in [
        (0, json!(0)),
        (0, json!(4)),
        (0, json!(4096)),
        (1, json!("TH")),
        (1, json!("t")),
        (1, json!("t!")),
        (2, json!(0)),
        (3, json!(1)),
        (4, json!(0)),
        (5, json!("unknown")),
        (6, json!(0)),
        (6, json!(120001)),
        (6, json!("unknown")),
    ] {
        let mut corrupt = value.clone();
        corrupt["word_pairs"]["observations"][0][index] = replacement;
        assert!(ObservationChunk::decode(&serde_json::to_vec(&corrupt)?).is_err());
    }
    Ok(())
}

#[test]
fn every_exclusion_round_trips_without_inventing_a_gap() -> TestResult {
    for reason in [
        Exclusion::Miss,
        Exclusion::Edit,
        Exclusion::Break,
        Exclusion::NoAnchor,
        Exclusion::NotAdjacent,
        Exclusion::Pause,
        Exclusion::Tie,
        Exclusion::Backward,
        Exclusion::AboveCeiling,
    ] {
        for role in [Role::Ordinary, Role::Baseline, Role::Drill, Role::FollowUp] {
            let mut pairs = WordPairs::new(Micros::from_us(1_500_000))?;
            pairs.push(WordPair {
                role,
                outcome: Outcome::Excluded(reason),
                ..sample()?
            })?;
            let chunk = ObservationChunk::decode(LEGACY)?.with_word_pairs(pairs)?;
            assert_eq!(ObservationChunk::decode(&chunk.encode()?)?, chunk);
        }
    }
    Ok(())
}

#[test]
fn duplicate_and_conflicting_spans_never_enter_the_batch() -> TestResult {
    let mut pairs = WordPairs::new(Micros::from_us(120_000))?;
    let first = sample()?;
    pairs.push(first)?;
    assert!(pairs.push(first).is_err());
    let second = WordPair {
        position: TextUnitIndex::new(2)?,
        ..first
    };
    assert!(
        pairs.push(second).is_err(),
        "inconsistent overlapping letter"
    );
    let second = WordPair {
        target: [
            TrainingChar::new('h', Layout::Us)?,
            TrainingChar::new('e', Layout::Us)?,
        ],
        ..second
    };
    assert!(
        pairs
            .push(WordPair {
                word: ServedWord {
                    id: WordId::new(7)?,
                    ..second.word
                },
                ..second
            })
            .is_err()
    );
    pairs.push(second)?;
    assert_eq!(pairs.observations(), &[first, second]);
    Ok(())
}

#[test]
fn maximum_target_keeps_all_repeated_letter_opportunities() -> TestResult {
    let mut pairs = WordPairs::new(Micros::from_us(1_500_000))?;
    let base = sample()?;
    for offset in 1..=TextUnitIndex::MAXIMUM.get() {
        pairs.push(WordPair {
            position: TextUnitIndex::new(offset)?,
            word: ServedWord {
                last: TextUnitIndex::MAXIMUM,
                ..base.word
            },
            target: [TrainingChar::new('a', Layout::Us)?; 2],
            outcome: Outcome::Timed(Micros::from_us(1_500_000)),
            ..base
        })?;
    }
    assert_eq!(pairs.observations().len(), 4095);
    let chunk = ObservationChunk::decode(LEGACY)?.with_word_pairs(pairs)?;
    let bytes = chunk.encode()?;
    println!("4095 repeated-letter transitions: {} bytes", bytes.len());
    assert_eq!(ObservationChunk::decode(&bytes)?, chunk);
    Ok(())
}
