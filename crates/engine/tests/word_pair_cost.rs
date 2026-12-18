#![cfg(test)]
//! #112: isolate the batch's allocator counters in their own test process.
//! This measures the actual append and wire format, not renderer latency.

mod support;

use std::alloc::System;

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::word_pairs::{Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::Track;
use cadence_core::{Layout, Micros, TextUnitIndex, TrainingChar, WordId};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn all_second_positions_fit_without_growth_on_admission() -> Result<(), Box<dyn std::error::Error>>
{
    let last = TextUnitIndex::MAXIMUM;
    let word = ServedWord {
        id: WordId::new(u64::MAX)?,
        start: TextUnitIndex::new(0)?,
        last,
    };
    let target = [TrainingChar::new('e', Layout::Us)?; 2];
    let header = SessionLearning::new(PlanRecord {
        seed: 1,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    let base = ObservationChunk::between(1, Track::Words, &header, &header)?;
    // Full-width wire values are deliberate, not a selectable hesitation ceiling.
    let maximum = Micros::from_us(u64::MAX);
    let opening = Region::new(GLOBAL);
    let mut batch = WordPairs::for_exercise(maximum, last)?;
    let reserved = opening.change();
    let typing = Region::new(GLOBAL);
    for offset in 1..=last.get() {
        batch.push(WordPair {
            position: TextUnitIndex::new(offset)?,
            target,
            word,
            role: Role::FollowUp,
            outcome: Outcome::Timed(maximum),
        })?;
    }
    let growth = typing.change();
    assert_eq!(growth.allocations, 0);
    assert_eq!(growth.reallocations, 0);
    assert_eq!(batch.observations().len(), usize::try_from(last.get())?);
    let legacy_bytes = base.encode()?.len();
    let legacy_cost = hash_and_clone(&base)?;
    let chunk = base.with_word_pairs(batch)?;
    assert_eq!(
        hash_and_clone(&chunk)?,
        legacy_cost,
        "neither hashing nor retrying should allocate per observation"
    );
    let bytes = chunk.encode()?;
    eprintln!(
        "{} transitions: {} reserved bytes, {} allocations during append, {} encoded bytes (totals-only: {legacy_bytes})",
        last.get(),
        reserved.bytes_allocated,
        growth.allocations,
        bytes.len()
    );
    assert_eq!(ObservationChunk::decode(&bytes)?, chunk);
    // The engine caps *length* at MAXIMUM, one less opportunity than the
    // codec can represent. Include the separately measured close-and-cut.
    let short = through_reducer(100)?;
    let long = through_reducer(usize::try_from(last.get())?)?;
    assert!(
        long <= short,
        "non-closing key grew from {short} to {long} bytes"
    );
    Ok(())
}

fn hash_and_clone(chunk: &ObservationChunk) -> Result<usize, cadence_core::CoreError> {
    let region = Region::new(GLOBAL);
    let retry = std::hint::black_box(chunk.clone());
    std::hint::black_box(retry.digest()?);
    Ok(region.change().bytes_allocated)
}

fn through_reducer(length: usize) -> Result<usize, Box<dyn std::error::Error>> {
    use cadence_engine::Key;
    use cadence_trainer::{ExerciseKind, Lane, Phase, PlannedWord};
    let mut phase = support::phase(
        ExerciseKind::Words,
        Phase::AdaptiveWords,
        600,
        &[&"e".repeat(length)],
    )?;
    phase.exercises[0].words.push(PlannedWord {
        id: WordId::new(1)?,
        lane: Lane::Target,
        focus: None,
        due_review: false,
        target_band: None,
        designation: None,
    });
    let mut engine = support::engine(vec![phase])?;
    support::ready(&mut engine)?;
    let mut at = 1_u64;
    let start = support::key(&mut engine, at, Key::Enter)?;
    support::settle(&mut engine, &mut at, start)?;
    let mut peak = 0;
    for _ in 1..length {
        at = at.checked_add(100).ok_or("tick overflow")?;
        let key = Region::new(GLOBAL);
        let transition = support::content(&mut engine, at, 'e')?;
        peak = peak.max(key.change().bytes_allocated);
        assert!(transition.checkpoint.is_none());
    }
    let close = Region::new(GLOBAL);
    let transition = support::content(
        &mut engine,
        at.checked_add(100).ok_or("tick overflow")?,
        'e',
    )?;
    let cost = close.change();
    eprintln!(
        "{length} units: peak key {peak} bytes, closing key {} bytes",
        cost.bytes_allocated
    );
    let save = match transition.checkpoint {
        Some(save) => save,
        None => support::checkpoint(support::send(
            &mut engine,
            1_000_000,
            cadence_engine::EventKind::Terminate,
        )?)?,
    };
    let cadence_core::progress::Evidence::Chunked(batch) = save.evidence else {
        return Err("missing chunk evidence".into());
    };
    let pairs = batch.chunks[0].word_pairs().ok_or("missing pair batch")?;
    assert_eq!(pairs.observations().len().checked_add(1), Some(length));
    Ok(peak)
}
