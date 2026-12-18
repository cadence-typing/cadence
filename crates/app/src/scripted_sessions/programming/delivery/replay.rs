//! Daily plans: drive to the real code phase on separate fresh profiles.
use super::{DAY, EventKind, Key, Live, Material, Options, TestResult};
use cadence_driver::protocol::Protocol;
use cadence_driver::trace::{Header, Recorder, replay};
use serde_json::{Value, json};

#[test]
fn daily_programming_matches_live_headless_and_replay_at_minimum_size() -> TestResult {
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    for (minutes, pad, language, layout, theme) in [
        (5, false, "rust", "us", "light"),
        (15, true, "shell", "uk", "terminal"),
    ] {
        let profile = || -> TestResult<_> {
            let dir = tempfile::tempdir()?;
            std::fs::write(
                dir.path().join("config.toml"),
                format!(
                    "[keyboard]\nnumpad = {pad}\nlayout = \"{layout}\"\n[session]\nminutes = {minutes}\nprogramming = \"{language}\"\n[display]\ntheme = \"{theme}\"\n"
                ),
            )?;
            Ok(dir)
        };
        let dir = profile()?;
        let loaded = cadence_data::config_write::reload(&dir.path().join("config.toml"))
            .map_err(|errors| format!("{errors:?}"))?;
        let options = crate::apply_config(Options::defaults(), &loaded.config);
        let mut live = Live::open(dir.path(), &material, &policy, &options, DAY)?;
        live.engine = live.engine.with_settings(
            &cadence_runtime::config_worker::values(&loaded.config),
            loaded.digest,
        );
        let today = live.frame()?;
        let enter = (
            "key",
            json!({"key":"Enter","kind":"press","source":"unverified","modifiers":[]}),
        );
        let capture = ("capture", json!({"format":"both"}));
        let mut requests = vec![
            ("hello", json!({})),
            ("resize", json!({"columns":60,"rows":18})),
            capture.clone(),
            enter.clone(),
        ];
        live.send(EventKind::Key(Key::Enter))?;
        for phase in live.view().phases {
            if phase.label.eq_ignore_ascii_case(language) {
                break;
            }
            // Active timing starts on the first admitted content key, not Enter.
            live.send(EventKind::Key(Key::Content(super::super::super::unit(
                '1',
            )?)))?;
            requests.push((
                "key",
                json!({"key":"1","kind":"press","source":"unverified","modifiers":[]}),
            ));
            for us in [phase.seconds * 1_000_000, 1_000_000] {
                live.now += us;
                live.send(EventKind::Tick)?;
                requests.push(("advance", json!({"microseconds":us})));
            }
            live.send(EventKind::Key(Key::Enter))?;
            requests.push(enter.clone());
        }
        let prompt = live.frame()?;
        println!("{today}\n{prompt}");
        assert!(prompt.to_ascii_lowercase().contains(language));
        assert_eq!(live.report()?.shown, 1);
        live.send(EventKind::Key(Key::Content(super::super::super::unit(
            'x',
        )?)))?;
        live.send(EventKind::Key(Key::Interrupt))?;
        assert!(live.send(EventKind::Key(Key::Enter))?);
        live.writer.finish()?;
        let store = cadence_data::ProgressStore::open_in(dir.path())?;
        let startup = store.bootstrap(policy.learning.history_window())?;
        assert_eq!(startup.prior_language, None);
        assert_eq!(startup.history.interrupted_sessions, 1);
        requests.extend([capture, ("quit", json!({"flush":true}))]);
        let recording = profile()?;
        let mut host = crate::headless::open_host(recording.path())?;
        let mut protocol = Protocol::new();
        let mut recorder = Recorder::new(&Header {
            version: env!("CARGO_PKG_VERSION").into(),
            record_content: true,
        });
        let mut expected = [today, prompt].into_iter();
        for (seq, (op, args)) in (1_u64..).zip(requests) {
            let request =
                serde_json::to_vec(&json!({"v":1,"id":seq.to_string(),"op":op,"args":args}))?;
            let reply = protocol.handle(&request, &mut host);
            let response: Value = serde_json::from_str(&reply)?;
            assert_eq!(response["ok"], true, "{reply}");
            if op == "capture" {
                assert_eq!(
                    response["result"]["text"].as_str(),
                    expected.next().as_deref()
                );
            }
            recorder.record(&request, &reply);
        }
        assert!(expected.next().is_none());
        let fresh = profile()?;
        let pictures = replay(
            &recorder.text(),
            &mut crate::headless::open_host(fresh.path())?,
        )
        .map_err(|d| d.report())?;
        assert_eq!(pictures.len(), 2);
    }
    Ok(())
}
