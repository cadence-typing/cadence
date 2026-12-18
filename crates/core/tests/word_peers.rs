#![cfg(test)]
//! #113: compare the pooled rank index with direct filtering and sorting.

#[path = "word_peers/checks.rs"]
mod checks;

use std::collections::BTreeSet;

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::Track;
use cadence_core::word_window::{Distribution, OrdinaryContext, Quartiles, WordSample};
use cadence_core::{Layout, Micros, SessionId, TextUnitIndex, TrainingChar, WordId};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn sample(
    session: u64,
    seq: u64,
    target: [char; 2],
    role: Role,
    gap: Outcome,
    ceiling: u64,
) -> TestResult<WordSample> {
    let learning = SessionLearning::new(PlanRecord {
        seed: 7,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    let mut pairs = WordPairs::new(Micros::from_us(ceiling))?;
    let [a, b] = target;
    let last = TextUnitIndex::new(1)?;
    pairs.push(WordPair {
        position: last,
        target: [
            TrainingChar::new(a, Layout::Us)?,
            TrainingChar::new(b, Layout::Us)?,
        ],
        word: ServedWord {
            id: WordId::new(seq)?,
            start: TextUnitIndex::new(0)?,
            last,
        },
        role,
        outcome: gap,
    })?;
    let chunk = ObservationChunk::between(seq, Track::Words, &learning, &learning)?
        .with_word_pairs(pairs)?;
    Ok(WordSample::in_chunk(SessionId::new(session)?, &chunk)?
        .next()
        .ok_or("missing sample")?)
}

fn direct(rows: &[WordSample]) -> TestResult<Distribution> {
    let sessions = |rows: &[WordSample]| {
        rows.iter()
            .map(|s| s.session())
            .collect::<BTreeSet<_>>()
            .len()
    };
    let mut timed = Vec::new();
    let mut gaps = Vec::new();
    let mut misses = 0_u32;
    for &sample in rows {
        match sample.pair().outcome {
            Outcome::Timed(us) => {
                timed.push(sample);
                gaps.push(us);
            }
            Outcome::Excluded(Exclusion::Miss) => {
                misses = misses.checked_add(1).ok_or("too many misses")?
            }
            Outcome::Excluded(_) => {}
        }
    }
    gaps.sort();
    let quartiles = if let Some(last) = gaps.len().checked_sub(1) {
        Some(Quartiles {
            lower: gaps[last.checked_div(4).ok_or("quartile")?],
            median: gaps[last.checked_div(2).ok_or("median")?],
            upper: gaps[last
                .checked_mul(3)
                .and_then(|v| v.checked_div(4))
                .ok_or("upper")?],
        })
    } else {
        None
    };
    Ok(Distribution {
        attempts: rows.len().try_into()?,
        sessions: sessions(rows).try_into()?,
        misses,
        timed: timed.len().try_into()?,
        timed_sessions: sessions(&timed).try_into()?,
        gaps: quartiles,
    })
}

#[test]
fn leave_one_direction_out_matches_a_scan_after_independent_evictions() -> TestResult {
    let mut context = OrdinaryContext::default();
    let mut retained = Vec::new();
    let mut seq = 0;
    for (direction, count) in [
        (['t', 'h'], 130),
        (['h', 't'], 32),
        (['e', 'e'], 97),
        (['t', 'e'], 11),
    ] {
        let mut group = Vec::new();
        for i in 0_u64..count {
            seq += 1;
            let gap = match seq % 9 {
                0 => Outcome::Excluded(Exclusion::Miss),
                1 => Outcome::Excluded(Exclusion::Tie),
                _ => Outcome::Timed(Micros::from_us(1 + (seq % 13))),
            };
            let session = i
                .checked_div(6)
                .and_then(|id| id.checked_add(1))
                .ok_or("session")?;
            let row = sample(session, seq, direction, Role::Ordinary, gap, 100)?;
            context.append(row)?;
            group.push(row);
        }
        retained.extend(group.into_iter().rev().take(100));
        let comparisons = context.comparisons()?;
        for result in &comparisons {
            let (own, peers): (Vec<_>, Vec<_>) = retained
                .iter()
                .copied()
                .partition(|s| s.pair().target == result.target);
            assert_eq!(result.observed, direct(&own)?);
            assert_eq!(result.peers, direct(&peers)?);
        }
        assert_eq!(
            comparisons.len(),
            retained
                .iter()
                .map(|s| s.pair().target)
                .collect::<BTreeSet<_>>()
                .len()
        );
    }
    Ok(())
}

#[test]
fn role_and_ceiling_are_not_a_source_of_peers() -> TestResult {
    let mut context = OrdinaryContext::default();
    let miss = Outcome::Excluded(Exclusion::Miss);
    context.append(sample(1, 1, ['a', 'b'], Role::Ordinary, miss, 100)?)?;
    let before = context.clone();
    for (role, ceiling) in [
        (Role::Ordinary, 200),
        (Role::Baseline, 100),
        (Role::Drill, 100),
        (Role::FollowUp, 100),
    ] {
        assert!(
            context
                .append(sample(2, 1, ['b', 'a'], role, miss, ceiling)?)
                .is_err()
        );
        assert_eq!(context, before);
    }
    Ok(())
}
