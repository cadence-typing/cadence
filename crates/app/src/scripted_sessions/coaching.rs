//! Daily journey on a real temporary SQLite profile. The two history seeds
//! use actual shipped word identities, real key events and the normal writer.
//! Neither a ranking nor a lesson stage is injected.

mod replay;

use super::{Run, UnitSpan, play, play_visible};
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
            target_band: None,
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
    let mut options = crate::cli::Options::defaults();
    let (run, finding) = reopen(profile.path(), &material, &policy, &options, DAY)?;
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
    let first = frame(&run)?;
    assert!(first.contains("More first-pass misses"));
    assert!(first.contains("baseline check"));
    assert!(first.contains("Enter starts your routine"));
    drop(run);

    // Five-minute daily plans without the pad. The existing 15-minute
    // proposal has not been accepted, so it cannot have advanced the check.
    options.minutes = Some(5);
    options.numpad = false;
    through_checks(profile.path(), &material, &policy, &options)
}

fn reopen(
    profile: &Path,
    material: &Material,
    policy: &TrainerPolicy,
    options: &crate::cli::Options,
    day: i64,
) -> TestResult<(Run, cadence_trainer::coaching::Finding)> {
    let basis = crate::session::practice_basis(options, Some(options.layout));
    let (writer, startup) = cadence_runtime::SaveWorker::open(
        Some(profile.to_path_buf()),
        policy.learning.history_window(),
        basis,
        material.word_query(options, policy, basis.layout)?,
        Vec::new(),
    )?;
    writer.finish()?;
    let store = ProgressStore::open_in(profile)?;
    let engine = material
        .build_engine(options, policy, &startup, day)?
        .with_layout(options.layout, crate::session::content_class(options));
    let mut run = Run {
        engine,
        now: 1,
        store,
    };
    run.send(EventKind::StorageReady {
        next_session: startup.next_session,
        day,
        history: startup.history,
    });
    run.send(EventKind::Key(Key::Content(TrainingChar::new(
        'c',
        Layout::Us,
    )?)));
    let view = run.engine.prepare(MonoTick::from_us(1));
    let report = view.pair_report.ok_or("missing daily comparison")?;
    let finding = report.finding.ok_or("missing measured direction")?;
    Ok((run, finding))
}

fn frame(run: &Run) -> TestResult<String> {
    let image = cadence_driver::capture::capture(&run.engine, MonoTick::from_us(run.now), 60, 18);
    image.validate()?;
    let text = image.text();
    println!("{text}\n");
    Ok(text)
}

#[test]
fn interrupted_lesson_does_not_advance_a_check() -> TestResult {
    let profile = tempfile::tempdir()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let material = Material::load()?;
    collect(profile.path(), &material, &policy)?;
    let options = crate::cli::Options::defaults();
    let open = || reopen(profile.path(), &material, &policy, &options, DAY);
    let (mut run, initial) = open()?;
    assert!(!run.send(EventKind::Key(Key::Enter)));
    let mut typed = 0;
    for _ in 0..1000 {
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        let key = match view.screen {
            super::ScreenView::PhaseComplete { .. } => Key::Enter,
            super::ScreenView::Practice { spans, status, .. } => {
                if status.phase_label == "words" {
                    typed += 1;
                    if typed == 100 {
                        break;
                    }
                }
                let cursor = spans
                    .iter()
                    .find(|s| matches!(s, UnitSpan::Cursor { .. }))
                    .ok_or("cursor")?;
                Key::Content(super::unit(cursor.cell_char())?)
            }
            other => return Err(format!("unexpected {other:?}").into()),
        };
        run.now += 200_000;
        assert!(!run.send(EventKind::Key(key)));
    }
    assert_eq!(typed, 100);
    run.send(EventKind::Key(Key::Escape));
    assert!(frame(&run)?.to_lowercase().contains("paused"));
    run.send(EventKind::Key(Key::Content(super::unit('e')?)));
    assert!(run.send(EventKind::Key(Key::Enter)));
    drop(run);
    let (restarted, after) = open()?;
    assert_eq!(after, initial);
    assert!(frame(&restarted)?.contains("Check: 0/20"));
    Ok(())
}

// This learner slips on interior `in` in medium words only. Missing every
// `in` instead also builds strong independent start and long-word signals.
fn interior_slip(_: u64, expected: char, phase: &str, spans: &[UnitSpan]) -> bool {
    if phase != "words" || expected != 'n' {
        return false;
    }
    let Some(at) = spans
        .iter()
        .position(|s| matches!(s, UnitSpan::Cursor { .. }))
    else {
        return false;
    };
    let (left, right) = spans.split_at(at);
    let prefix = left
        .iter()
        .rev()
        .take_while(|s| s.cell_char() != ' ')
        .count();
    let suffix = right.iter().take_while(|s| s.cell_char() != ' ').count();
    prefix >= 2
        && suffix >= 2
        && (5..=8).contains(&(prefix + suffix))
        && left.last().is_some_and(|s| s.cell_char() == 'i')
}

fn through_checks(
    profile: &Path,
    material: &Material,
    policy: &TrainerPolicy,
    options: &crate::cli::Options,
) -> TestResult {
    use cadence_core::chunks::word_pairs::Role;
    use cadence_core::word_window::Verdict;
    use cadence_engine::commands::Action;
    use cadence_trainer::coaching::Next;
    let mut day = DAY;
    let mut roles = Vec::new();
    for _ in 0..14 {
        let (mut run, finding) = reopen(profile, material, policy, options, day)?;
        let offer = run.engine.offers(Action::BeginCoached);
        let screen = frame(&run)?;
        assert!(screen.contains("Pair coach · in"));
        assert_eq!(
            finding.selected.comparison.target.map(TrainingChar::get),
            ['i', 'n'],
            "{finding:?}"
        );
        match finding.next {
            Next::Practise { role, support } => {
                assert!(offer);
                if roles.is_empty() {
                    assert_eq!(support.count, 0);
                }
                let prompt = match role {
                    Role::Baseline => "baseline check",
                    Role::Drill => "Practise this pair",
                    Role::FollowUp => "Later check",
                    Role::Ordinary => return Err("unlabelled offer".into()),
                };
                assert!(screen.contains(prompt), "{screen}");
                roles.push(role);
                assert!(!run.send(EventKind::Key(Key::Enter)));
                play_visible(&mut run, interior_slip)?;
            }
            Next::Later => {
                assert!(!offer);
                assert!(screen.contains("Check again on a later day"));
                assert_eq!(day, DAY);
                assert_eq!(roles.last(), Some(&Role::Drill));
                day += 1;
            }
            Next::Checked {
                before,
                after,
                verdict,
            } => {
                assert!(!offer);
                assert!(screen.contains("No improvement established"));
                assert_eq!(day, DAY + 1);
                assert!(before.sessions >= 2 && after.sessions >= 2);
                assert_eq!(before.attempts, before.misses);
                assert_eq!(after.attempts, after.misses);
                assert_eq!(
                    verdict,
                    Verdict::Compared {
                        fewer_errors: false,
                        faster: None
                    }
                );
                assert_eq!(roles.iter().filter(|&&r| r == Role::Drill).count(), 1);
                roles.dedup();
                assert_eq!(roles, [Role::Baseline, Role::Drill, Role::FollowUp]);
                return Ok(());
            }
            Next::NoMaterial => return Err(format!("no offer after {roles:?}").into()),
        }
    }
    Err(format!("checks unfinished after {roles:?}").into())
}
