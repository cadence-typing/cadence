//! Daily journey on a real temporary SQLite profile. The two history seeds
//! use actual shipped word identities, real key events and the normal writer.
//! Neither a ranking nor a lesson stage is injected.

use super::{Run, play};
use crate::Material;
use cadence_core::learning::{PlanRecord, PlannerMode};
use cadence_core::{Layout, MonoTick, TrainingChar};
use cadence_data::ProgressStore;
use cadence_engine::{Engine, EventKind, Key};
use cadence_trainer::{
    Adaptation, ExerciseKind, Lane, Phase, PlannedExercise, PlannedPhase, PlannedWord, SessionPlan,
    TrainerPolicy,
};

use std::path::Path;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const DAY: i64 = 20_500;

fn collect(profile: &Path, material: &Material, policy: &TrainerPolicy) -> TestResult {
    let forms = [
        "think", "winter", "blind", "print", "going", "spine", "since", "finish", "point", "window",
    ];
    let mut block = PlannedExercise::plain(
        cadence_core::validate_target(&forms.join(" "), Layout::Us)?,
        ExerciseKind::Words,
    );
    for form in forms {
        let word = material.pack.by_form(form).ok_or("missing seed word")?;
        block.words.push(PlannedWord {
            id: word.id,
            lane: Lane::Target,
            focus: None,
            due_review: false,
            designation: None,
        });
    }
    let plan = SessionPlan {
        budget_seconds: 30,
        policy_digest: policy.source_digest,
        corpus_digest: cadence_trainer::plan::corpus_digest(&material.pack, &material.prose),
        record: PlanRecord {
            seed: 1,
            mode: PlannerMode::ColdStart,
            focus: vec![],
        },
        adaptation: Adaptation {
            hesitation_ceiling: policy.learning.hesitation_ceiling,
            reinforcement_capacity: 8,
            reinforcements_per_word: 1,
            numeric_gap_entries: 0,
        },
        phases: vec![PlannedPhase {
            phase: Phase::AdaptiveWords,
            seconds: 30,
            exercises: vec![block],
        }],
        probe: cadence_trainer::ProbePlan::NotDue,
        pace: vec![],
        retired_due: 0,
    };
    for _ in 0..2 {
        let store = ProgressStore::open_in(profile)?;
        let startup = store.bootstrap(1)?;
        let engine = Engine::new_plan(plan.clone())?
            .with_layout(Layout::Us, cadence_core::progress::ContentClass::Standard);
        let mut run = Run {
            engine,
            now: 1,
            store,
        };
        run.send(EventKind::StorageReady {
            next_session: startup.next_session,
            day: DAY,
            history: startup.history,
        });
        play(&mut run, |_, expected, _| expected == 'n')?;
    }
    Ok(())
}

#[test]
fn ordinary_history_offers_one_measured_direction() -> TestResult {
    let profile = tempfile::tempdir()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let material = Material::load()?;
    collect(profile.path(), &material, &policy)?;
    let options = crate::cli::Options::defaults();
    let store = ProgressStore::open_in(profile.path())?;
    let basis = crate::session::practice_basis(&options, Some(options.layout));
    let startup = store.bootstrap_for(policy.learning.history_window(), basis)?;
    let engine = material.build_engine(&options, &policy, &startup, DAY)?;
    let mut run = Run {
        engine,
        now: 1,
        store,
    };
    run.send(EventKind::StorageReady {
        next_session: startup.next_session,
        day: DAY,
        history: startup.history,
    });
    run.send(EventKind::Key(Key::Content(TrainingChar::new(
        'c',
        Layout::Us,
    )?)));
    let view = run.engine.prepare(MonoTick::from_us(1));
    let report = view.pair_report.ok_or("missing daily comparison")?;
    let finding = report.finding.ok_or("missing measured direction")?;
    let pair = finding.selected.comparison;
    assert_eq!(pair.target.map(TrainingChar::get), ['i', 'n']);
    assert_eq!(pair.observed.sessions, 2);
    assert!(pair.observed.attempts >= 20);
    assert_eq!(pair.observed.misses, pair.observed.attempts);
    assert_eq!(pair.observed.timed, 0);
    assert!(
        run.engine
            .offers(cadence_engine::commands::Action::BeginCoached)
    );
    Ok(())
}
