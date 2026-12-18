#![cfg(test)]
//! #112: isolate the batch's allocator counters in their own test process.
//! This measures the actual append and wire format, not renderer latency.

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
    let legacy_bytes = base.encode().len();
    let chunk = base.with_word_pairs(batch)?;
    let bytes = chunk.encode();
    eprintln!(
        "{} transitions: {} reserved bytes, {} allocations during append, {} encoded bytes (totals-only: {legacy_bytes})",
        last.get(),
        reserved.bytes_allocated,
        growth.allocations,
        bytes.len()
    );
    assert_eq!(ObservationChunk::decode(&bytes)?, chunk);
    Ok(())
}
