#![cfg(test)]
//! Numeric and ordering boundaries, independent of coaching eligibility.

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::Track;
use cadence_core::word_window::{Distribution, PairWindow, Quartiles, WordSample};
use cadence_core::{Layout, Micros, SessionId, TextUnitIndex, TrainingChar, WordId};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn chunk(seq: u64, outcomes: &[Outcome], role: Role) -> TestResult<ObservationChunk> {
    let header = SessionLearning::new(PlanRecord {
        seed: 42,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    let base = ObservationChunk::between(seq, Track::Words, &header, &header)?;
    if outcomes.is_empty() {
        return Ok(base);
    }
    let mut rows = WordPairs::new(Micros::from_us(1_500_000))?;
    for (start, outcome) in (0_u32..).step_by(3).zip(outcomes) {
        let last = TextUnitIndex::new(start.checked_add(1).ok_or("position overflow")?)?;
        rows.push(WordPair {
            position: last,
            word: ServedWord {
                id: WordId::new(7)?,
                start: TextUnitIndex::new(start)?,
                last,
            },
            role,
            target: [
                TrainingChar::new('i', Layout::Us)?,
                TrainingChar::new('n', Layout::Us)?,
            ],
            outcome: *outcome,
        })?;
    }
    Ok(base.with_word_pairs(rows)?)
}

fn timed(us: u64) -> Outcome {
    Outcome::Timed(Micros::from_us(us))
}

#[test]
fn errors_and_timing_have_independent_support_and_lower_quartiles() -> TestResult {
    let mut window = PairWindow::default();
    let errors = [
        Exclusion::Miss,
        Exclusion::Tie,
        Exclusion::Edit,
        Exclusion::AboveCeiling,
    ]
    .map(Outcome::Excluded);
    for sample in WordSample::in_chunk(SessionId::FIRST, &chunk(1, &errors, Role::Ordinary)?)? {
        window.append(sample)?;
    }
    assert_eq!(
        window.distribution()?,
        Distribution {
            attempts: 4,
            sessions: 1,
            misses: 1,
            timed: 0,
            timed_sessions: 0,
            gaps: None
        }
    );
    let gaps = [500_100, 200_010, 600_003, 100_001, 300_002, 400_003].map(timed);
    for sample in WordSample::in_chunk(SessionId::new(2)?, &chunk(1, &gaps, Role::Ordinary)?)? {
        window.append(sample)?;
    }
    assert_eq!(
        window.distribution()?,
        Distribution {
            attempts: 10,
            sessions: 2,
            misses: 1,
            timed: 6,
            timed_sessions: 1,
            gaps: Some(Quartiles {
                lower: Micros::from_us(200_010),
                median: Micros::from_us(300_002),
                upper: Micros::from_us(400_003)
            }),
        }
    );
    Ok(())
}

#[test]
fn reject_replays_and_foreign_roles_before_evicting_and_expire_quiet_pairs() -> TestResult {
    let mut window = PairWindow::default();
    let first = SessionId::FIRST;
    let old = chunk(1, &[], Role::Ordinary)?;
    assert_eq!(WordSample::in_chunk(first, &old)?.count(), 0);
    assert!(WordSample::in_chunk(first, &chunk(0, &[], Role::Ordinary)?).is_err());
    let full = chunk(2, &[timed(20); 100], Role::Ordinary)?;
    for sample in WordSample::in_chunk(first, &full)? {
        window.append(sample)?;
    }
    let before = window.clone();
    for bad in [
        full,
        chunk(1, &[timed(1)], Role::Ordinary)?,
        chunk(3, &[timed(12)], Role::Drill)?,
    ] {
        let sample = WordSample::in_chunk(first, &bad)?
            .last()
            .ok_or("no sample")?;
        assert!(window.append(sample).is_err());
        assert_eq!(window, before);
    }
    let second = SessionId::new(2)?;
    let next = chunk(1, &[timed(18)], Role::Ordinary)?;
    window.append(
        WordSample::in_chunk(second, &next)?
            .next()
            .ok_or("missing")?,
    )?;
    assert_eq!(window.samples().len(), 100);
    window.retain_from(second);
    assert_eq!(window.samples().len(), 1);
    let gap = Micros::from_us(18);
    assert_eq!(
        window.distribution()?.gaps,
        Some(Quartiles {
            lower: gap,
            median: gap,
            upper: gap
        })
    );
    window.retain_from(SessionId::new(3)?);
    assert_eq!(window, PairWindow::default());
    Ok(())
}
