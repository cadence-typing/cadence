//! Differential against a frozen ordinary plan. The integrated application
//! journey independently exercises history, ranking and actual delivery.

use super::*;
use crate::coaching::Reason;
use crate::{PlanInputs, ProseBank, WordBand, build_session_plan, parse_policy};
use cadence_core::word_window::{Comparison, PairWindow};
use cadence_core::{Layout, TrainingChar};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn only_admissible_slots_change_and_a_spent_pool_returns_the_ordinary_plan() -> TestResult {
    let policy = parse_policy(include_bytes!("../../../../../policies/trainer-v5.toml"))?;
    let pack = WordPack::from_tsv(
        include_str!("../../../../../corpus/words-en-v2.tsv"),
        20_000,
        Layout::Us,
    )?;
    let learner = LearnerModel::cold(&policy);
    let prose = ProseBank::from_tsv("s\tThis is a passage.\n", "s\tA Book\tAn Author\n", 1)?;
    let inputs = PlanInputs {
        pack: &pack,
        prose: &prose,
        learner: &learner,
        probes: None,
        pace: None,
        numeric: crate::numeric::NumericOptions::default(),
    };
    let mut ordinary = build_session_plan(&policy, inputs, 9, &[], 900)?;
    let words = ordinary
        .phases
        .iter_mut()
        .find(|p| p.phase == Phase::AdaptiveWords)
        .ok_or("missing words")?;
    let mut targets = words
        .exercises
        .iter_mut()
        .flat_map(|e| &mut e.words)
        .filter(|w| w.lane == Lane::Target);
    // Model both protected allocations and a held-out review. Lowered-pace
    // tests check which turns the selector itself protects.
    targets.next().ok_or("first target")?.target_band = Some(WordBand::Core);
    targets.next().ok_or("next target")?.due_review = true;
    let baseline = words.exercises.clone();
    let observed = PairWindow::default().distribution()?;
    let target = [
        TrainingChar::new('i', Layout::Us)?,
        TrainingChar::new('n', Layout::Us)?,
    ];
    let selected = Recommendation {
        context: WordContext::MediumInterior,
        comparison: Comparison {
            target,
            observed,
            peers: observed,
        },
        reason: Reason::Accuracy,
    };
    let lesson = Lesson::default();
    let draw = Draw {
        policy: &policy,
        pack: &pack,
        learner: &learner,
        selected,
        lesson: &lesson,
        stage: Stage::Baseline,
        role: Role::Baseline,
    };
    let prepared = draw.prepare(&ordinary)?.ok_or("no prepared alternative")?;
    assert_eq!(prepared, draw.prepare(&ordinary)?.ok_or("repeat draw")?);
    let mut unavailable: BTreeSet<_> = ordinary
        .phases
        .iter()
        .flat_map(|p| &p.exercises)
        .flat_map(|e| &e.words)
        .map(|w| w.id)
        .collect();
    let mut adjacent = false;
    assert_eq!(baseline.len(), prepared.len());
    for (old, new) in baseline.iter().zip(&prepared) {
        assert_eq!(new.units, block_units(&pack, &new.words)?);
        assert_eq!(old.words.len(), new.words.len());
        let mut count = 0;
        for (prior, served) in old.words.iter().zip(&new.words) {
            if let Some(mark) = served.designation {
                assert!(!adjacent && !prior.due_review);
                assert_eq!(prior.lane, Lane::Target);
                assert_eq!(prior.target_band, Some(WordBand::Common));
                assert!(unavailable.insert(served.id));
                let word = pack.word(served.id).ok_or("word")?;
                assert_eq!(word.band, WordBand::Common);
                let second = usize::try_from(mark.second.get())?;
                assert_eq!(word.units.get(second - 1..=second), Some(target.as_slice()));
                assert!(second >= 2 && second + 1 < word.units.len());
                assert!((5..=8).contains(&word.units.len()));
                count += 1;
            } else {
                assert_eq!(prior, served);
            }
            adjacent = served.designation.is_some();
        }
        assert!(count <= policy.selection.maximum_focus_owned_target_slots);
    }
    let mut spent = draw.cursor(&ordinary);
    spent
        .planned
        .extend(spent.pool.iter().map(|mark| mark.word));
    let mut unchanged = baseline.clone();
    for block in &mut unchanged {
        assert!(!draw.block(&mut spent, block)?);
    }
    assert_eq!(unchanged, baseline);
    let mut missing = draw;
    missing.selected.comparison.target = [
        TrainingChar::new('q', Layout::Us)?,
        TrainingChar::new('x', Layout::Us)?,
    ];
    assert_eq!(missing.prepare(&ordinary)?, None);
    Ok(())
}
