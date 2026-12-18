//! History membership and actual check inputs; deliberately small support
//! floors isolate binding from the shipped policy test in the trainer.

use std::num::NonZeroUsize;

use super::*;
use cadence_core::ContentDigest;
use cadence_core::progress::{ContentClass, ProgressStatus, SessionProgress, TrackProgress};
use cadence_core::word_window::{
    Lesson, Support, Verdict, WordContext, WordHistory, WordMeasurement, WordQuery,
};

const REVISION: ContentDigest = ContentDigest::from_bytes([9; 32]);
const CONTEXT: WordContext = WordContext::ShortStart;
const FLOOR: Support = Support {
    count: 2,
    sessions: 2,
};
const MISSED: Outcome = Outcome::Excluded(Exclusion::Miss);

fn timed(gap: u64) -> Outcome {
    Outcome::Timed(Micros::from_us(gap))
}

fn history() -> TestResult<WordHistory> {
    Ok(WordHistory::new(WordQuery {
        measurement: WordMeasurement::new(Layout::Us, REVISION, REVISION, Micros::from_us(1000)),
        vocabulary: NonZeroUsize::new(500).ok_or("vocabulary")?,
        sessions: NonZeroUsize::new(60).ok_or("horizon")?,
    }))
}

fn add(
    book: &mut WordHistory,
    session: u64,
    day: i64,
    word: u64,
    role: Role,
    outcome: Outcome,
) -> TestResult {
    let progress = SessionProgress {
        profile: "test".into(),
        day,
        utc_offset_minutes: Some(120),
        layout: Some(Layout::Us),
        content_class: ContentClass::Standard,
        pack_digest: None,
        policy_digest: REVISION.to_hex(),
        corpus_digest: REVISION.to_hex(),
        status: ProgressStatus::Completed,
        active_micros: 1500,
        tracks: vec![TrackProgress {
            track: Track::Words,
            first_correct: 1,
            first_attempted: 2,
            correct_attempts: 1,
            content_attempts: 2,
            deletions: 0,
            overflow_attempts: 0,
            correct_units: 1,
            correct_digits: 0,
            active_micros: 1500,
        }],
    };
    book.append_live(
        &progress,
        sample(session, word, ['i', 'n'], role, outcome, 1000)?,
        CONTEXT,
    )?;
    Ok(())
}

fn lesson(book: &WordHistory) -> TestResult<&Lesson> {
    let pair = [
        TrainingChar::new('i', Layout::Us)?,
        TrainingChar::new('n', Layout::Us)?,
    ];
    Ok(book
        .lesson(CONTEXT, pair)
        .ok_or("expected recorded lesson")?)
}

fn before_drill() -> TestResult<WordHistory> {
    let mut book = history()?;
    add(&mut book, 1, 100, 1, Role::Baseline, timed(200))?;
    add(&mut book, 2, 100, 2, Role::Baseline, timed(220))?;
    Ok(book)
}

#[test]
fn disjoint_later_checks_only_and_no_accuracy_trade_for_speed() -> TestResult {
    let mut book = before_drill()?;
    add(&mut book, 3, 100, 3, Role::Drill, timed(10))?;
    assert!(book.ordinary().is_empty());
    assert_eq!(lesson(&book)?.compare(true, FLOOR)?, Verdict::Unavailable);
    for (day, id) in [(100, 4), (99, 4), (101, 1), (101, 3)] {
        let mut branch = book.clone();
        add(&mut branch, 4, 101, 5, Role::FollowUp, timed(120))?;
        add(&mut branch, 5, day, id, Role::FollowUp, timed(130))?;
        assert_eq!(lesson(&branch)?.compare(true, FLOOR)?, Verdict::Unavailable);
    }
    add(&mut book, 4, 101, 4, Role::FollowUp, timed(120))?;
    assert_eq!(lesson(&book)?.compare(true, FLOOR)?, Verdict::Unavailable);
    add(&mut book, 5, 101, 5, Role::FollowUp, timed(130))?;
    assert_eq!(lesson(&book)?.compare(false, FLOOR)?, Verdict::Unavailable);
    assert_eq!(
        lesson(&book)?.compare(true, FLOOR)?,
        Verdict::Compared {
            fewer_errors: false,
            faster: Some(true)
        }
    );
    add(&mut book, 6, 102, 6, Role::FollowUp, MISSED)?;
    assert_eq!(
        lesson(&book)?.compare(true, FLOOR)?,
        Verdict::Compared {
            fewer_errors: false,
            faster: Some(false)
        }
    );
    add(&mut book, 7, 103, 7, Role::Ordinary, timed(250))?;
    assert_eq!(
        book.ordinary()[&CONTEXT].comparisons()?[0]
            .observed
            .attempts,
        1
    );
    assert_eq!(lesson(&book)?.follow_up().window().samples().len(), 3);
    Ok(())
}

#[test]
fn date_order_alone_cannot_establish_a_check_and_eviction_never_restores_freshness() -> TestResult {
    let mut book = before_drill()?;
    add(&mut book, 3, 112, 3, Role::FollowUp, timed(50))?;
    add(&mut book, 4, 113, 4, Role::FollowUp, timed(50))?;
    add(&mut book, 5, 101, 5, Role::Drill, timed(30))?;
    assert_eq!(lesson(&book)?.compare(true, FLOOR)?, Verdict::Unavailable);
    let mut full = history()?;
    for word in 1..=101 {
        add(&mut full, 1, 110, word, Role::Baseline, timed(200))?;
    }
    let baseline = lesson(&full)?.baseline();
    assert_eq!(baseline.window().samples().len(), 100);
    assert!(baseline.used().contains(&WordId::new(1)?));
    add(&mut full, 2, 111, 102, Role::Baseline, timed(210))?;
    add(&mut full, 3, 111, 103, Role::Drill, timed(50))?;
    add(&mut full, 4, 112, 104, Role::FollowUp, timed(60))?;
    add(&mut full, 5, 113, 1, Role::FollowUp, timed(70))?;
    assert_eq!(lesson(&full)?.compare(true, FLOOR)?, Verdict::Unavailable);
    Ok(())
}
