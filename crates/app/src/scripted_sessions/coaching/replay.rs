//! A recording over measured history needs the same initial facts on replay.
//! Never use the owner's database or teach the CLI to import history from a trace.

use cadence_driver::protocol::Protocol;
use cadence_driver::trace::{Header, Recorder, replay};
use cadence_engine::{EventKind, Key};
use serde_json::{Value, json};

use super::{DAY, Material, TestResult, collect, frame, reopen};

#[test]
fn measured_offer_and_acceptance_match_live_and_replay() -> TestResult {
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    for (minutes, pad) in [(5, false), (15, true)] {
        let seeded = || -> TestResult<_> {
            let dir = tempfile::tempdir()?;
            collect(dir.path(), &material, &policy)?;
            std::fs::write(
                dir.path().join("config.toml"),
                format!("[keyboard]\nnumpad = {pad}\n[session]\nminutes = {minutes}\n"),
            )?;
            Ok(dir)
        };
        let live = seeded()?;
        let mut options = crate::cli::Options::defaults();
        options.numpad = pad;
        options.minutes = Some(minutes);
        let (mut run, _) = reopen(live.path(), &material, &policy, &options, DAY)?;
        let offer = frame(&run)?;
        assert!(offer.contains("baseline check"));
        assert!(!run.send(EventKind::Key(Key::Enter)));
        let started = frame(&run)?;
        drop(run);

        let recording = seeded()?;
        let mut host = crate::headless::open_host(recording.path())?;
        let mut protocol = Protocol::new();
        let mut recorder = Recorder::new(&Header {
            version: env!("CARGO_PKG_VERSION").into(),
            record_content: true,
        });
        let key =
            |key: &str| json!({"key":key,"kind":"press","source":"unverified","modifiers":[]});
        let requests = [
            ("hello", json!({})),
            ("resize", json!({"columns":60,"rows":18})),
            ("key", key("c")),
            ("capture", json!({"format":"both"})),
            ("key", key("Enter")),
            ("snapshot", json!({})),
            ("capture", json!({"format":"both"})),
            ("quit", json!({"flush":true})),
        ];
        let mut expected = [offer, started].into_iter();
        for (index, (op, args)) in requests.into_iter().enumerate() {
            let request =
                serde_json::to_vec(&json!({"v":1,"id":(index+1).to_string(),"op":op,"args":args}))?;
            let reply = protocol.handle(&request, &mut host);
            let response = serde_json::from_str::<Value>(&reply)?;
            assert_eq!(response["ok"], true, "{reply}");
            // Compare raw frames before replay's built-in version handling.
            if op == "capture" {
                assert_eq!(
                    response["result"]["text"].as_str(),
                    expected.next().as_deref()
                );
            }
            recorder.record(&request, &reply);
        }
        drop(host);
        let trace = recorder.text();
        let fresh = seeded()?;
        let captures = replay(&trace, &mut crate::headless::open_host(fresh.path())?)
            .map_err(|d| d.report())?;
        assert_eq!(captures.len(), 2);
        assert!(expected.next().is_none());

        // The same config with no attempts must not reproduce the offer.
        let cold = tempfile::tempdir()?;
        std::fs::copy(
            recording.path().join("config.toml"),
            cold.path().join("config.toml"),
        )?;
        assert!(replay(&trace, &mut crate::headless::open_host(cold.path())?).is_err());
    }
    Ok(())
}
