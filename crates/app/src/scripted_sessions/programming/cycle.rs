//! Exercise the actual setting, durable rotation and ordinary daily planner.
use super::{
    DAY, Language, Material, Options, ProgressStore, Setting, TestResult, Track, play, start,
};
use cadence_core::MonoTick;
use cadence_engine::{EventKind, Key};

#[test]
fn cycle_reopens_in_order_and_never_expands_alternate() -> TestResult {
    let profile = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let file = profile.path().join("config.toml");
    std::fs::write(
        &file,
        "[session]\nminutes=5\nprogramming='cycle'\n[keyboard]\nlayout='uk'\n",
    )?;
    let options = crate::apply_config(
        Options::defaults(),
        &cadence_data::config::Config::load(&file).map_err(|errors| format!("{errors:?}"))?,
    );
    assert_eq!(options.programming, Setting::Cycle);
    let history = [
        Language::Rust,
        Language::Shell,
        Language::Python,
        Language::TypeScript,
        Language::Rust,
    ];
    for (index, language) in history.into_iter().enumerate() {
        let day = DAY + i64::try_from(index)? * 3;
        if language == Language::Python {
            let mut interrupted = start(profile.path(), &material, &policy, &options, day)?;
            interrupted.send(EventKind::Key(Key::Enter));
            interrupted.send(EventKind::Key(Key::Interrupt));
            interrupted.send(EventKind::Key(Key::Enter));
        }
        let mut run = start(profile.path(), &material, &policy, &options, day)?;
        let track = Track::programming(language);
        assert_eq!(
            run.engine
                .prepare(MonoTick::from_us(run.now))
                .daily_programming
                .map(|p| p.0),
            Some(track.label())
        );
        play(&mut run, |_, _, _| false)?;
        drop(run);
        let startup =
            ProgressStore::open_in(profile.path())?.bootstrap(policy.learning.history_window())?;
        assert_eq!(startup.prior_language, Some(language));
        if matches!(language, Language::Python | Language::TypeScript) {
            let mut alternate = Options::defaults();
            alternate.programming = Setting::Alternate;
            alternate.layout = options.layout;
            let two = start(profile.path(), &material, &policy, &alternate, day)?;
            assert_eq!(
                two.engine
                    .prepare(MonoTick::from_us(two.now))
                    .daily_programming
                    .map(|p| p.0),
                Some("Rust")
            );
        }
    }
    Ok(())
}
