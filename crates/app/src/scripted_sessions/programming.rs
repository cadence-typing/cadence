//! Mixed daily program with real scored sessions, SQLite and restart.
mod cycle;
mod delivery;
use super::{Run, play};
use crate::{Material, cli::Options, session};
use cadence_core::MonoTick;
use cadence_core::code::{Language, Setting};
use cadence_core::progress::{ProgressStatus, Track};
use cadence_data::ProgressStore;
use cadence_engine::{EventKind, Key};
use cadence_trainer::{Phase, TrainerPolicy};
use std::path::Path;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const DAY: i64 = 20_500;

#[test]
fn only_matching_reopened_mixed_material_recommends_a_direction() -> TestResult {
    use cadence_core::{Layout, UtcDay, code::Mode, word_window::Stage};
    use cadence_engine::UnitSpan;
    use cadence_trainer::{
        coaching::{Reason, code::recommend},
        packs::bank::Bank,
    };
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let today = UtcDay::from_days_since_epoch(DAY)?;
    for (language, units) in [(Language::Rust, *b"::"), (Language::Shell, *b"${")] {
        let profile = tempfile::tempdir()?;
        let mut options = Options::defaults();
        options.minutes = Some(5);
        options.pack = Some(crate::cli::PackChoice::Coach(language));
        let bank = Bank::shipped(language)?;
        let query = bank.query(&policy, options.layout, Mode::Pack)?;
        let required = if language == Language::Rust { 2_u32 } else { 3 };
        for seed in 1..=required {
            options.seed = Some(u64::from(seed));
            let mut run = start(profile.path(), &material, &policy, &options, DAY)?;
            super::play_visible(&mut run, |_, expected, _, spans| {
                expected == char::from(units[1])
                    && spans.windows(2).any(|pair| {
                        matches!(pair, [UnitSpan::Correct { unit }, UnitSpan::Cursor { .. }]
                        if *unit == char::from(units[0]))
                    })
            })?;
            drop(run);
            let store = ProgressStore::open_in(profile.path())?;
            let history = store.code_history(query.clone())?;
            let finding = recommend(&policy, &history, today)?;
            if seed < required {
                if seed == 2 {
                    // Shell has 30 misses, but only 16 comparable peer attempts.
                    let (_, own, peers) = history
                        .comparisons()?
                        .into_iter()
                        .find(|(direction, _, _)| direction.units == units)
                        .ok_or("shell target")?;
                    assert_eq!((own.misses, peers.attempts), (30, 16));
                }
                assert_eq!(finding, None);
                continue;
            }
            let found = finding.ok_or_else(|| {
                format!(
                    "missing {language:?} recommendation: {:?}",
                    history.comparisons()
                )
            })?;
            assert_eq!(found.direction.units, units);
            assert_eq!(found.reason, Reason::Accuracy);
            assert_eq!(found.observed.attempts, found.observed.misses);
            assert_eq!(found.observed.sessions, required);
            assert_eq!(found.observed.timed, 0);
            assert_eq!(found.peers.timed_sessions, required);
            assert_eq!(found.stage, Stage::Baseline);
            for other in [
                bank.query(&policy, Layout::Uk, Mode::Pack)?,
                bank.query(&policy, Layout::Us, Mode::Daily)?,
            ] {
                assert!(store.code_history(other)?.comparisons()?.is_empty());
            }
        }
    }
    Ok(())
}

#[test]
fn standalone_code_cannot_move_due_words_pace_or_the_eighth_probe() -> TestResult {
    use cadence_core::progress::ContentClass;
    use std::cell::RefCell;
    let control = tempfile::tempdir()?;
    let extra = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let mut options = Options::defaults();
    options.minutes = Some(5);
    let basis = session::practice_basis(&options, Some(options.layout));
    let read = |dir: &Path| {
        ProgressStore::open_in(dir)?.bootstrap_for(policy.learning.history_window(), basis)
    };
    for seed in 1..=7 {
        options.seed = Some(seed);
        for dir in [control.path(), extra.path()] {
            let mut run = start(dir, &material, &policy, &options, DAY)?;
            play(&mut run, |keys, _, _| seed == 7 && keys.is_multiple_of(8))?;
        }
    }
    let reference = read(control.path())?;
    assert_eq!(reference.probes.completed_with_prose_since, 7);
    for (language, track) in [
        (Language::Rust, Track::CodeRust),
        (Language::Shell, Track::CodeShell),
        (Language::Python, Track::CodePython),
        (Language::TypeScript, Track::CodeTypeScript),
    ] {
        options.pack = Some(crate::cli::PackChoice::Coach(language));
        let mut run = start(extra.path(), &material, &policy, &options, DAY)?;
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        assert_eq!(view.phases.len(), 1);
        assert_eq!(view.phases[0].seconds, 300);
        assert!(!view.learning.probe_today);
        assert!(view.learning.goals.is_empty() && view.learning.focus.is_empty());
        play(&mut run, |key, _, _| key.is_multiple_of(13))?;
        let history = run.store.session_history()?;
        let progress = &history
            .last()
            .ok_or("missing coached pack")?
            .checkpoint
            .progress;
        assert_eq!(progress.content_class, ContentClass::Code);
        assert_eq!(progress.active_micros, 300_000_000);
        assert_eq!(progress.status, ProgressStatus::Completed);
        assert_eq!(progress.tracks.len(), 1);
        let score = &progress.tracks[0];
        assert_eq!(score.track, track);
        assert!(score.deletions > 0 && score.first_correct < score.first_attempted);
        drop(run);
        let after = read(extra.path())?;
        assert_eq!(after.learner, reference.learner);
        assert_eq!(after.pace_recent, reference.pace_recent);
        assert_eq!(after.pace_targets, reference.pace_targets);
        assert_eq!(after.probes, reference.probes);
        assert_eq!(after.prior_language, None);
    }
    options.pack = None;
    options.seed = Some(8);
    let targets = |dir: &Path| -> TestResult<_> {
        let mut run = start(dir, &material, &policy, &options, DAY + 1)?;
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        assert!(view.learning.probe_today);
        let prompts = RefCell::new(Vec::new());
        play(&mut run, |_, c, phase| {
            prompts.borrow_mut().push((phase.to_owned(), c));
            false
        })?;
        Ok((
            view.learning.goals,
            view.learning.focus,
            prompts.into_inner(),
        ))
    };
    assert_eq!(targets(control.path())?, targets(extra.path())?);
    Ok(())
}

fn start(
    dir: &Path,
    material: &Material,
    policy: &TrainerPolicy,
    options: &Options,
    day: i64,
) -> TestResult<Run> {
    let store = ProgressStore::open_in(dir)?;
    let basis = session::practice_basis(options, Some(options.layout));
    let startup = store
        .bootstrap_for(policy.learning.history_window(), basis)?
        .with_queries(&store, material.queries(options, policy, basis.layout)?)?;
    let engine = material
        .build_engine(options, policy, &startup, day)?
        .with_layout(options.layout, session::content_class(options));
    let engine = crate::programming::attach(
        engine,
        options,
        policy,
        &startup,
        day,
        crate::programming::Host::Synthetic,
    )?;
    let mut run = Run {
        engine,
        store,
        now: 1,
    };
    run.send(EventKind::StorageReady {
        next_session: startup.next_session,
        day,
        history: startup.history,
    });
    Ok(run)
}

#[test]
fn programming_stays_in_budget_and_out_of_explicit_tracks_and_packs() -> TestResult {
    let profile = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let mut options = Options::defaults();
    options.seed = Some(123);
    let plan = |options: &Options| -> TestResult<_> {
        let run = start(profile.path(), &material, &policy, options, DAY)?;
        Ok(run.engine.prepare(MonoTick::from_us(run.now)))
    };
    assert_eq!(plan(&options)?.daily_programming, None);
    for minutes in [5, 10, 15, 20, 30] {
        for pad in [false, true] {
            options.minutes = Some(minutes);
            options.numpad = pad;
            for (language, label) in [
                (Language::Rust, "Rust"),
                (Language::Shell, "shell"),
                (Language::Python, "Python"),
                (Language::TypeScript, "TypeScript"),
            ] {
                options.programming = Setting::Fixed(language);
                let view = plan(&options)?;
                let parts = view.phases;
                assert_eq!(parts.iter().map(|p| p.seconds).sum::<u64>(), minutes * 60);
                assert_eq!(parts.iter().any(|p| p.label == "numpad"), pad);
                let at = parts
                    .iter()
                    .position(|p| p.label == label)
                    .ok_or("language missing")?;
                assert_eq!(parts[at + 1].label, "prose");
                assert_eq!(view.daily_programming, Some((label, parts[at].seconds)));
                if minutes == 15 && pad {
                    assert_eq!(
                        parts.iter().map(|p| p.seconds).collect::<Vec<_>>(),
                        [60, 240, 120, 120, 120, 180, 60]
                    );
                }
            }
        }
    }
    options.track = Some(Phase::AdaptiveWords);
    assert_eq!(plan(&options)?.daily_programming, None);
    options.track = None;
    options.pack = Some(crate::cli::PackChoice::Plain("code-rust".to_owned()));
    let pack = plan(&options)?;
    assert_eq!(pack.daily_programming, None);
    assert_eq!(
        pack.phases.iter().map(|p| p.label).collect::<Vec<_>>(),
        ["prose", "review"]
    );
    Ok(())
}

#[test]
fn a_due_probe_splits_only_prose_and_all_eight_tracks_survive_restart() -> TestResult {
    let profile = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let mut options = Options::defaults();
    options.minutes = Some(5);
    options.programming = Setting::Fixed(Language::Rust);
    for _ in 0..7 {
        let mut run = start(profile.path(), &material, &policy, &options, DAY)?;
        play(&mut run, |_, _, _| false)?;
    }
    options.minutes = Some(15);
    let mut run = start(profile.path(), &material, &policy, &options, DAY + 1)?;
    let view = run.engine.prepare(MonoTick::from_us(run.now));
    assert!(view.learning.probe_today);
    assert_eq!(
        view.phases.iter().map(|p| p.label).collect::<Vec<_>>(),
        [
            "warm-up",
            "words",
            "number row",
            "numpad",
            "Rust",
            "probe",
            "prose",
            "review"
        ]
    );
    assert_eq!(view.phases[4].seconds, 120);
    assert_eq!(view.phases[5].seconds + view.phases[6].seconds, 180);
    play(&mut run, |_, _, _| false)?;
    drop(run);
    let store = ProgressStore::open_in(profile.path())?;
    let sessions = store.session_history()?;
    let last = &sessions
        .last()
        .ok_or("missing integrated probe")?
        .checkpoint
        .progress;
    assert_eq!(last.active_micros, 900_000_000);
    assert_eq!(last.status, ProgressStatus::Completed);
    assert_eq!(last.tracks.len(), 8);
    Ok(())
}

#[test]
fn daily_programming_rotates_on_real_completions_only_and_errors_stay_separate() -> TestResult {
    let profile = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let file = profile.path().join("config.toml");
    std::fs::write(
        &file,
        "[session]\nminutes=5\nprogramming='alternate'\n[keyboard]\nnumpad=false\n",
    )?;
    let options = crate::apply_config(
        Options::defaults(),
        &cadence_data::config::Config::load(&file).map_err(|errors| format!("{errors:?}"))?,
    );
    let basis = session::practice_basis(&options, Some(options.layout));
    for (index, (label, track)) in [
        ("Rust", Track::CodeRust),
        ("shell", Track::CodeShell),
        ("shell", Track::CodeShell),
        ("Rust", Track::CodeRust),
    ]
    .into_iter()
    .enumerate()
    {
        // A backward calendar change must not override the last session ID.
        let mut run = start(
            profile.path(),
            &material,
            &policy,
            &options,
            DAY - i64::try_from(index)?,
        )?;
        let view = run.engine.prepare(MonoTick::from_us(run.now));
        let (language, seconds) = view.daily_programming.ok_or("daily phase missing")?;
        assert_eq!(language, label);
        let image =
            cadence_driver::capture::capture(&run.engine, MonoTick::from_us(run.now), 60, 18);
        image.validate()?;
        let text = image.text();
        assert!(
            text.contains("programming off") && text.contains(label),
            "{text}"
        );
        if index == 0 {
            println!("{text}");
        }
        if index == 3 {
            run.send(EventKind::Key(Key::Enter));
            run.send(EventKind::Key(Key::Interrupt));
            run.send(EventKind::Key(Key::Enter));
            drop(run);
            assert_eq!(
                ProgressStore::open_in(profile.path())?
                    .bootstrap(1)?
                    .prior_language,
                Some(Language::Shell)
            );
            continue;
        }
        play(&mut run, |n, unit, phase| {
            phase == label && n % 7 == 0 && unit != '\n'
        })?;
        drop(run);
        let mut store = ProgressStore::open_in(profile.path())?;
        let history = store.session_history()?;
        let latest = history
            .iter()
            .max_by_key(|s| s.checkpoint.key.session.get())
            .ok_or("missing checkpoint")?;
        let progress = &latest.checkpoint.progress;
        assert_eq!(progress.status, ProgressStatus::Completed);
        assert_eq!(progress.active_micros, 300_000_000);
        let code = progress
            .tracks
            .iter()
            .find(|row| row.track == track)
            .ok_or("no code track")?;
        assert_eq!(code.active_micros, seconds * 1_000_000);
        assert!(
            code.first_attempted > 0
                && code.first_correct < code.first_attempted
                && code.deletions > 0
        );
        let chunks = store.session_chunks(latest.checkpoint.key.session)?;
        let mut timed = 0;
        let mut misses = 0;
        let mut attempts = 0;
        for chunk in chunks.iter().filter(|chunk| chunk.track == track) {
            use cadence_core::chunks::word_pairs::{Exclusion, Outcome};
            let pairs = chunk.code_pairs().ok_or("missing programming evidence")?;
            assert!(chunk.skills.is_empty() && chunk.words.is_empty());
            assert_eq!(
                pairs.purpose(),
                cadence_core::chunks::code_pairs::Purpose::Mixed
            );
            let bank = cadence_trainer::packs::bank::Bank::shipped(pairs.revision().language)?;
            assert_eq!(bank.revision(), pairs.revision());
            assert!(bank.entries().any(|e| e.id.key() == pairs.item().key()
                && e.role == cadence_core::code::Role::Practice));
            attempts += pairs.observations().len() + 1;
            for sample in pairs.observations() {
                match sample {
                    Outcome::Timed(gap) => {
                        assert_eq!(gap.as_us(), 200_000);
                        timed += 1;
                    }
                    Outcome::Excluded(Exclusion::Miss) => misses += 1,
                    Outcome::Excluded(_) => {}
                }
            }
        }
        assert!(timed > 0 && misses > 0);
        // A partially reached final snippet can end after just one unit.
        assert!(
            code.first_attempted >= u64::try_from(attempts)?
                && code.first_attempted <= u64::try_from(attempts + 1)?
        );
        let learning = latest.learning.as_ref().ok_or("no learning")?;
        assert!(learning.skills.values().all(|skill| skill.errors == 0));
        assert!(learning.pace.iter().all(|pace| pace.track != track));
        assert!(
            store
                .bootstrap_for(60, basis)?
                .pace_recent
                .iter()
                .flat_map(|s| &s.tracks)
                .all(|t| t.track != track)
        );
        if index == 1 {
            store.mark_synthetic(latest.checkpoint.key.session)?;
        }
    }
    Ok(())
}
