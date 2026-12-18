//! #112: exercise the reducer's durable output, not a reconstruction from totals.
use super::*;
use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role, WordPair};

fn start() -> Result<Driver, Error> {
    let mut driver = Driver::new(words_engine()?)?;
    driver.key(0, Key::Enter)?;
    Ok(driver)
}

fn pairs(driver: &Driver) -> Vec<WordPair> {
    driver
        .chunks
        .values()
        .filter_map(|chunk| chunk.word_pairs())
        .flat_map(|batch| batch.observations().iter().copied())
        .collect()
}

#[test]
fn a_repaired_middle_miss_counts_against_both_directions_exactly_once() -> TestResult {
    let mut driver = start()?;
    driver.typed(SECOND, 'c')?;
    driver.typed(1_200_000, 'x')?;
    driver.key(1_300_000, Key::Backspace)?;
    driver.typed(1_500_000, 'a')?;
    driver.typed(1_700_000, 't')?;
    driver.send(2_000_000, EventKind::Terminate)?;
    let score = driver
        .last
        .as_ref()
        .and_then(|save| save.progress.tracks.first())
        .ok_or("missing score")?;
    assert_eq!((score.first_correct, score.first_attempted), (2, 3));
    assert_eq!(
        (
            score.correct_attempts,
            score.content_attempts,
            score.deletions
        ),
        (3, 4, 1)
    );
    let observations = pairs(&driver);
    assert_eq!(observations.len(), 2);
    for (pair, (offset, first, second)) in observations.iter().zip([(1, 'c', 'a'), (2, 'a', 't')]) {
        assert_eq!(pair.position.get(), offset);
        assert_eq!(pair.word.id, WordId::new(1)?);
        assert_eq!(pair.target, [unit(first)?, unit(second)?]);
        assert_eq!(pair.role, Role::Ordinary);
        assert_eq!(pair.outcome, Outcome::Excluded(Exclusion::Miss));
    }
    Ok(())
}

#[test]
fn deleting_a_correct_anchor_is_not_a_clean_gap_or_a_new_opportunity() -> TestResult {
    let mut driver = start()?;
    driver.typed(SECOND, 'c')?;
    driver.typed(1_100_000, 'a')?;
    driver.key(1_200_000, Key::Backspace)?;
    driver.typed(1_300_000, 'a')?;
    driver.typed(1_400_000, 't')?;
    driver.send(2_000_000, EventKind::Terminate)?;
    assert_eq!(
        pairs(&driver)
            .iter()
            .map(|pair| pair.outcome)
            .collect::<Vec<_>>(),
        [
            Outcome::Timed(Micros::from_us(100_000)),
            Outcome::Excluded(Exclusion::Edit)
        ]
    );
    Ok(())
}

#[test]
fn separate_clock_ties_inclusive_ceiling_and_real_hesitation() -> TestResult {
    let mut driver = start()?;
    for (at, c) in [
        (SECOND, 'c'),
        (SECOND, 'a'),
        (2_500_000, 't'),
        (2_600_000, ' '),
        (2_700_000, 'd'),
        (4_200_001, 'o'),
    ] {
        driver.typed(at, c)?;
    }
    driver.send(4_300_000, EventKind::Terminate)?;
    let score = driver
        .last
        .as_ref()
        .and_then(|save| save.progress.tracks.first())
        .ok_or("missing score")?;
    assert!(score.active_micros >= 3_200_001);
    assert_eq!(
        pairs(&driver)
            .iter()
            .map(|pair| pair.outcome)
            .collect::<Vec<_>>(),
        [
            Outcome::Excluded(Exclusion::Tie),
            Outcome::Timed(Micros::from_us(1_500_000)),
            Outcome::Excluded(Exclusion::AboveCeiling)
        ]
    );
    Ok(())
}

#[test]
fn pauses_and_rejected_pastes_break_timing_not_first_correctness() -> TestResult {
    for (event, reason) in [
        (EventKind::Key(Key::Escape), Exclusion::Pause),
        (EventKind::FocusLost, Exclusion::Pause),
        (EventKind::PasteRejected, Exclusion::Break),
    ] {
        let mut driver = start()?;
        driver.typed(SECOND, 'c')?;
        driver.send(1_050_000, event)?;
        driver.key(9_000_000, Key::Escape)?;
        driver.typed(9_100_000, 'a')?;
        driver.send(10_000_000, EventKind::Terminate)?;
        let observations = pairs(&driver);
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].outcome, Outcome::Excluded(reason));
    }
    Ok(())
}

#[test]
fn no_pair_crosses_a_space_or_exercise_and_a_substitution_uses_its_actual_id() -> TestResult {
    let mut driver = start()?;
    driver.typed(SECOND, 'x')?;
    driver.key(1_100_000, Key::Backspace)?;
    for (tick, c) in (1_200_000..).step_by(100_000).zip("cat dogsun cat".chars()) {
        driver.typed(tick, c)?;
    }
    driver.send(3_000_000, EventKind::Terminate)?;
    let rows = pairs(&driver);
    assert_eq!(
        rows.iter()
            .map(|pair| pair.word.id.get())
            .collect::<Vec<_>>(),
        [1, 1, 2, 2, 3, 3, 1, 1]
    );
    assert_eq!(
        rows.iter()
            .map(|pair| pair.position.get())
            .collect::<Vec<_>>(),
        [1, 2, 5, 6, 1, 2, 5, 6]
    );
    Ok(())
}
