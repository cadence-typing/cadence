//! The beta.1 scripted run (#66): eight real 5-minute daily plans played
//! through the engine into a temporary profile, with virtual time. Sessions
//! 1 to 6 are typed cleanly, session 7 with frequent slips. The words pace
//! goal rises once enough clean blocks exist, falls after the sloppy
//! session, and the eighth session (after seven completed sessions with
//! prose) carries the transfer probe. With `CADENCE_EVIDENCE_OUT` set, the
//! per-session summary is written there.

mod coaching;
mod programming;

use cadence_core::learning::PaceMove;
use cadence_core::progress::{SaveResult, Track};
use cadence_core::{Layout, MonoTick, TrainingChar};
use cadence_data::ProgressStore;
use cadence_engine::{Engine, EventEnvelope, EventKind, Key, ScreenView, UnitSpan};

struct Run {
    engine: Engine,
    now: u64,
    store: ProgressStore,
}

impl Run {
    fn send(&mut self, kind: EventKind) -> bool {
        let Ok(seq) = self.engine.consumed_events().next() else {
            return true;
        };
        let at = MonoTick::from_us(self.now);
        let mut transition = self.engine.reduce(EventEnvelope { seq, at, kind });
        let mut quit = transition.quit;
        while let Some(checkpoint) = transition.checkpoint.take() {
            let result = self
                .store
                .apply_checkpoint(&checkpoint)
                .map(|_| ())
                .map_err(|e| e.to_string());
            let Ok(seq) = self.engine.consumed_events().next() else {
                return true;
            };
            transition = self.engine.reduce(EventEnvelope {
                seq,
                at,
                kind: EventKind::SaveResult(SaveResult {
                    key: checkpoint.key,
                    result,
                }),
            });
            quit |= transition.quit;
        }
        quit
    }
}

fn unit(c: char) -> Result<TrainingChar, Box<dyn std::error::Error>> {
    Ok(TrainingChar::new(c, Layout::Us)?)
}

/// Plays a session to its end, correcting each injected slip.
fn play(
    run: &mut Run,
    slip: impl Fn(u64, char, &str) -> bool,
) -> Result<(), Box<dyn std::error::Error>> {
    play_visible(run, |key, expected, phase, _| slip(key, expected, phase))
}

/// Simulate errors from visible target text, without inspecting the plan or
/// which positions the coach marked for measurement.
fn play_visible(
    run: &mut Run,
    slip: impl Fn(u64, char, &str, &[UnitSpan]) -> bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut keys = 0_u64;
    for _ in 0..200_000 {
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        let quit = match &view.screen {
            ScreenView::Today { .. } | ScreenView::Summary => run.send(EventKind::Key(Key::Enter)),
            ScreenView::PhaseComplete { .. } => {
                run.now += 1_000_000;
                run.send(EventKind::Key(Key::Enter))
            }
            ScreenView::Practice { spans, status, .. } => {
                run.now += 200_000;
                let next = spans.iter().find_map(|span| match span {
                    UnitSpan::Cursor { expected } => Some(*expected),
                    _ => None,
                });
                match next {
                    None => run.send(EventKind::Key(Key::Enter)),
                    Some(expected) => {
                        keys += 1;
                        if slip(keys, expected, &status.phase_label, spans) {
                            let wrong = if expected == 'x' { 'q' } else { 'x' };
                            run.send(EventKind::Key(Key::Content(unit(wrong)?)));
                            run.now += 200_000;
                            run.send(EventKind::Key(Key::Backspace));
                            run.now += 200_000;
                        }
                        let typed = if expected == '\n' {
                            Key::Enter
                        } else {
                            Key::Content(unit(expected)?)
                        };
                        run.send(EventKind::Key(typed))
                    }
                }
            }
        };
        if quit {
            return Ok(());
        }
    }
    Err("the session did not finish".into())
}

#[test]
fn eight_sessions_show_one_probe_and_a_raised_and_lowered_goal()
-> Result<(), Box<dyn std::error::Error>> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("cadence-scripted-{}-{nanos}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let result = sessions(&dir);
    std::fs::remove_dir_all(&dir)?;
    result
}

fn sessions(profile: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let mut options = crate::cli::Options::defaults();
    options.minutes = Some(5);
    let mut summary = Vec::new();
    let mut probes = 0;
    let mut raised = false;
    let mut lowered = false;
    for session in 1..=8_u64 {
        if session == 8 {
            standalone_before_probe(profile, &policy)?;
        }
        let store = ProgressStore::open_in(profile)?;
        let basis = crate::session::practice_basis(&options, Some(options.layout));
        let bootstrap = store.bootstrap_for(policy.learning.history_window(), basis)?;
        let day = 20_400;
        options.seed = Some(session);
        let engine = crate::Material::load()?
            .build_engine(&options, &policy, &bootstrap, day)?
            .with_layout(options.layout, crate::session::content_class(&options));
        let mut run = Run {
            engine,
            now: 1,
            store,
        };
        run.send(EventKind::StorageReady {
            next_session: bootstrap.next_session,
            day,
            history: bootstrap.history.clone(),
        });
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        let words = view
            .learning
            .goals
            .iter()
            .find(|g| g.track == Track::Words)
            .copied();
        if view.learning.probe_today {
            probes += 1;
        }
        raised |= words.is_some_and(|g| g.moved == PaceMove::Raised);
        lowered |= words.is_some_and(|g| g.moved == PaceMove::Lowered);
        summary.push(format!(
            "session {session}: words goal {:?} cpm {:?}; probe today: {}",
            words.map(|g| g.moved),
            words.and_then(|g| g.target_cpm),
            view.learning.probe_today
        ));
        play(&mut run, |keys, _, _| {
            session == 7 && keys.is_multiple_of(8)
        })?;
    }
    if let Some(out) = std::env::var_os("CADENCE_EVIDENCE_OUT") {
        std::fs::write(out, summary.join("\n") + "\n")?;
    }
    let store = ProgressStore::open_in(profile)?;
    let after = store.bootstrap_for(
        60,
        crate::session::practice_basis(&options, Some(options.layout)),
    )?;
    check_reopened_pairs(&store)?;
    assert_eq!(after.probes.shown.len(), 1);
    assert_eq!(after.probes.completed_with_prose_since, 0);
    assert_eq!(probes, 1, "{summary:#?}");
    assert!(raised && lowered, "{summary:#?}");
    Ok(())
}

/// Walk actual durable chunks, not a recomputation from the aggregate counts.
fn check_reopened_pairs(store: &ProgressStore) -> Result<(), Box<dyn std::error::Error>> {
    use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role};
    let mut daily = 0;
    let mut with_misses = 0;
    for session in store.session_history()? {
        let mut timed = false;
        let mut missed = false;
        let mut observed = false;
        store.visit_word_samples(session.checkpoint.key, |sample| {
            let pair = sample.pair();
            assert_eq!(pair.role, Role::Ordinary);
            assert_eq!(sample.session(), session.checkpoint.key.session);
            assert!(pair.position > pair.word.start && pair.position <= pair.word.last);
            observed = true;
            timed |= matches!(pair.outcome, Outcome::Timed(_));
            missed |= pair.outcome == Outcome::Excluded(Exclusion::Miss);
            Ok(())
        })?;
        if session.checkpoint.progress.pack_digest.is_some() {
            assert!(!observed, "a pack left word coaching samples");
        } else {
            assert!(timed, "daily word gaps missing after restart");
            daily += 1;
            if missed {
                with_misses += 1;
            }
        }
    }
    assert_eq!((daily, with_misses), (8, 1));
    Ok(())
}

fn standalone_before_probe(
    profile: &std::path::Path,
    policy: &cadence_trainer::TrainerPolicy,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut options = crate::cli::Options::defaults();
    options.minutes = Some(5);
    options.seed = Some(42);
    let basis = crate::session::practice_basis(&options, Some(options.layout));
    for name in ["code-rust", "code-shell", "code-python", "code-typescript"] {
        options.pack = Some(crate::cli::PackChoice::Plain(name.into()));
        let store = ProgressStore::open_in(profile)?;
        let before = store.bootstrap_for(60, basis)?;
        assert_eq!(before.probes.completed_with_prose_since, 7);
        assert!(before.probes.shown.is_empty());
        let day = 20_400;
        let engine = crate::Material::load()?
            .build_engine(&options, policy, &before, day)?
            .with_layout(options.layout, crate::session::content_class(&options));
        let mut run = Run {
            store,
            engine,
            now: 1,
        };
        run.send(EventKind::StorageReady {
            next_session: before.next_session,
            day,
            history: before.history,
        });
        if name == "code-rust" {
            play(&mut run, |_, _, _| false)?;
        } else {
            run.send(EventKind::Key(Key::Enter));
            run.now += 200_000;
            run.send(EventKind::Key(Key::Content(unit('x')?)));
            run.send(EventKind::Key(Key::Interrupt));
            run.send(EventKind::Key(Key::Enter));
        }
        drop(run);
        let after = ProgressStore::open_in(profile)?.bootstrap_for(60, basis)?;
        assert_eq!(after.next_session.get(), before.next_session.get() + 1);
        assert_eq!(after.history.recent[0].completed, name == "code-rust");
        assert_eq!(after.probes, before.probes);
        assert_eq!(after.learner, before.learner);
        assert_eq!(after.pace_recent, before.pace_recent);
        assert_eq!(after.pace_targets, before.pace_targets);
    }
    Ok(())
}

#[test]
fn missed_letters_and_operators_return_after_reopening() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let policy = crate::parse_policy(crate::POLICY.as_bytes())?;
    let mut options = crate::cli::Options::defaults();
    let basis = crate::session::practice_basis(&options, Some(options.layout));
    for id in 1..=3 {
        let store = ProgressStore::open_in(dir.path())?;
        let before = store.bootstrap_for(60, basis)?;
        assert_eq!(before.learner.sessions.len(), usize::try_from(id - 1)?);
        let day = 20_400 + i64::try_from(id)?;
        options.seed = Some(id);
        let engine = crate::Material::load()?
            .build_engine(&options, &policy, &before, day)?
            .with_layout(options.layout, crate::session::content_class(&options));
        let mut run = Run {
            store,
            engine,
            now: 1,
        };
        run.send(EventKind::StorageReady {
            next_session: before.next_session,
            day,
            history: before.history,
        });
        if id == 3 {
            let learning = run.engine.prepare(MonoTick::from_us(run.now)).learning;
            assert!(learning.due_reviews > 0, "{learning:?}");
            for expected in ['t', '*'] {
                assert!(
                    learning
                        .targets
                        .iter()
                        .flat_map(|g| &g.skills)
                        .any(|s| s.contains(expected)),
                    "{learning:?}"
                );
            }
            assert!(learning.goals.iter().any(|g| g.target_cpm.is_some()));
            break;
        }
        play(&mut run, |_, key, phase| {
            phase != "prose" && matches!(key, 't' | '*')
        })?;
    }
    Ok(())
}

#[test]
fn packs_ignore_a_due_transfer_probe() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let imported = dir.path().join("packs/notes");
    std::fs::create_dir_all(&imported)?;
    std::fs::write(imported.join("passages.txt"), "One note.\nAnother note.\n")?;
    let policy = crate::parse_policy(crate::POLICY.as_bytes())?;
    let store = ProgressStore::open_in(dir.path())?;
    let empty = store.bootstrap(policy.learning.history_window())?;
    let mut due = empty.clone();
    due.probes.completed_with_prose_since = 7;
    due.pace_targets.push((Track::Prose, 211));
    let mut options = crate::cli::Options::defaults();
    options.profile = Some(dir.path().to_owned());
    options.seed = Some(42);
    options.minutes = Some(5);
    options.track = Some(cadence_trainer::Phase::Prose);
    let day = 20_400;
    let material = crate::Material::load()?;
    let daily = material.build_engine(&options, &policy, &due, day)?;
    assert!(daily.prepare(MonoTick::ORIGIN).learning.probe_today);
    for name in [
        "code-rust",
        "code-shell",
        "code-python",
        "code-typescript",
        "notes",
    ] {
        options.pack = Some(crate::cli::PackChoice::Plain(name.into()));
        let mut first = Vec::new();
        for history in [&empty, &due] {
            let mut engine = material.build_engine(&options, &policy, history, day)?;
            let view = engine.prepare(MonoTick::ORIGIN);
            assert!(!view.learning.probe_today && view.learning.goals.is_empty());
            assert!(!view.learning.adaptive && view.learning.focus.is_empty());
            assert_eq!(view.learning.due_reviews, 0);
            assert_eq!(view.phases.iter().map(|p| p.seconds).sum::<u64>(), 300);
            let start = engine.reduce(EventEnvelope {
                seq: engine.consumed_events().next()?,
                at: MonoTick::ORIGIN,
                kind: EventKind::Key(Key::Enter),
            });
            assert!(start.dirty);
            let screen = engine.prepare(MonoTick::ORIGIN).screen;
            assert!(matches!(screen, ScreenView::Practice { .. }));
            first.push((view.phases, screen));
        }
        assert_eq!(first[0], first[1], "{name}");
    }
    // In this valid policy the probe would replace the entire short
    // prose slice. Merely checking for a single phase would miss that.
    let mut full = policy;
    full.session.phase_seconds = vec![60, 120, 120, 180, 360, 60];
    full.benchmark.probe_seconds = 300;
    let pack = material
        .build_engine(&options, &full, &due, day)?
        .prepare(MonoTick::ORIGIN);
    assert_eq!(pack.phases[0].label, "prose");
    options.pack = None;
    let ordinary = material
        .build_engine(&options, &full, &due, day)?
        .prepare(MonoTick::ORIGIN);
    assert!(ordinary.learning.probe_today);
    assert!(ordinary.phases.iter().all(|p| p.label != "prose"));
    Ok(())
}
