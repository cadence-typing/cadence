//! Use real prior daily sessions and actual committed checks, not a supplied finding.
use super::{
    Activity, DAY, Language, Layout, Live, Material, Options, Stage, TestResult, UnitSpan,
};
use cadence_core::{code::Setting, progress::Track};
use cadence_data::ProgressStore;

#[test]
fn daily_focus_comes_from_daily_history_and_check_prompts_are_durable() -> TestResult {
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    for (language, layout, pad, label, pair, track) in [
        (
            Language::Rust,
            Layout::Us,
            false,
            "Rust",
            *b"::",
            Track::CodeRust,
        ),
        (
            Language::Shell,
            Layout::Uk,
            true,
            "shell",
            *b"${",
            Track::CodeShell,
        ),
        (
            Language::Python,
            Layout::Uk,
            false,
            "Python",
            *b"==",
            Track::CodePython,
        ),
        (
            Language::TypeScript,
            Layout::Us,
            true,
            "TypeScript",
            *b"=>",
            Track::CodeTypeScript,
        ),
    ] {
        let dir = tempfile::tempdir()?;
        let mut options = Options::defaults();
        options.layout = layout;
        options.numpad = pad;
        options.minutes = Some(15);
        options.programming = Setting::Fixed(language);
        let mut ready = false;
        for n in 1..=12 {
            options.seed = Some(n);
            let mut run = super::super::start(dir.path(), &material, &policy, &options, DAY)?;
            let view = run.engine.prepare(cadence_core::MonoTick::from_us(run.now));
            let report = view.programming.ok_or("daily report missing")?;
            if let Some(found) = report.finding {
                assert_eq!(found.direction.units, pair);
                assert_eq!(found.stage, Stage::Baseline);
                assert_eq!(
                    report.activity,
                    Activity::Unavailable,
                    "synthetic owner obtained authority"
                );
                println!(
                    "{language:?} after {} sessions: {} misses in {} attempts vs {} peers",
                    n - 1,
                    found.observed.misses,
                    found.observed.attempts,
                    found.peers.attempts
                );
                ready = true;
                break;
            }
            super::super::super::play_visible(&mut run, |_, expected, phase, spans| {
                phase==label && expected==char::from(pair[1]) && spans.windows(2).any(|p|matches!(p,[UnitSpan::Correct{unit},UnitSpan::Cursor{..}] if *unit==char::from(pair[0])))
            })?;
        }
        assert!(ready, "no {language:?} daily signal");
        let live = Live::open(dir.path(), &material, &policy, &options, DAY)?;
        assert_eq!(live.report()?.activity, Activity::Check);
        let (report, retired) = live.complete(false)?;
        assert!(report.targeted > 0 && report.targeted <= 10);
        assert!(report.shown > report.targeted);
        let store = ProgressStore::open_in(dir.path())?;
        let sessions = store.session_history()?;
        let checkpoint = &sessions.last().ok_or("lost daily session")?.checkpoint;
        let last = &checkpoint.progress;
        assert_eq!(last.active_micros, 900_000_000);
        assert!(
            last.tracks
                .iter()
                .any(|score| score.track == track && score.first_attempted > 0)
        );
        let mut reached = std::collections::BTreeSet::new();
        for chunk in store.session_chunks(checkpoint.key.session)? {
            if let Some(code) = chunk.code_pairs() {
                match code.purpose() {
                    cadence_core::chunks::code_pairs::Purpose::Contrast => (),
                    cadence_core::chunks::code_pairs::Purpose::Baseline(units) => {
                        assert_eq!([units.first, units.second], pair);
                        assert!(retired.contains(code.item().key()));
                        assert!(reached.insert(code.item().key().to_owned()));
                    }
                    other => return Err(format!("unexpected {other:?}").into()),
                }
            }
        }
        assert!(!reached.is_empty());
        assert!(u64::try_from(reached.len())? <= report.targeted);
        assert!(
            retired.len() <= reached.len() + 2,
            "at most an unreached partial and a ready grant"
        );
    }
    Ok(())
}
