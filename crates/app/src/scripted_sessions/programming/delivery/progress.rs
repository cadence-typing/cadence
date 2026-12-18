//! Per-mode programming Progress over real recorded sessions (#126).
use super::{DAY, Live, Material, TestResult, options, seed};
use cadence_data::ProgressStore;
use cadence_driver::{
    protocol::Protocol,
    trace::{Header, Recorder, replay},
};
use serde_json::{Value, json};
use std::path::Path;

fn record(dir: &Path) -> TestResult<(String, Vec<String>)> {
    let mut host = crate::headless::open_host(dir)?;
    let mut protocol = Protocol::new();
    let mut recorder = Recorder::new(&Header {
        version: env!("CARGO_PKG_VERSION").into(),
        record_content: true,
    });
    let mut frames = Vec::new();
    let mut requests = vec![
        ("hello", json!({})),
        ("resize", json!({"columns":60,"rows":18})),
    ];
    for key in [
        "Left", "p", "capture", "Right", "Up", "Up", "capture", "Right", "capture", "Left", "Down",
        "Up", "capture", "Right", "Right", "capture", "Right", "capture", "Right", "capture",
        "Right", "capture", "Right", "capture", "Right", "capture", "Escape", "capture",
    ] {
        if key == "capture" {
            requests.push(("capture", json!({"format":"both"})));
        } else {
            requests.push((
                "key",
                json!({"key":key,"kind":"press","source":"unverified","modifiers":[]}),
            ));
        }
    }
    requests.push(("quit", json!({"flush":true})));
    for (id, (op, args)) in (1_u64..).zip(requests) {
        let request = serde_json::to_vec(&json!({"v":1,"id":id.to_string(),"op":op,"args":args}))?;
        let reply = protocol.handle(&request, &mut host);
        let response: Value = serde_json::from_str(&reply)?;
        assert_eq!(response["ok"], true, "{reply}");
        if op == "capture" {
            frames.push(
                response["result"]["text"]
                    .as_str()
                    .ok_or("capture missing")?
                    .to_owned(),
            );
        }
        recorder.record(&request, &reply);
    }
    Ok((recorder.text(), frames))
}

#[test]
fn scoped_history_is_read_only_and_replays_at_minimum_size() -> TestResult {
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    let config = |dir: &Path, layout: &str| {
        std::fs::write(
            dir.join("config.toml"),
            format!("[keyboard]\nlayout='{layout}'\n[display]\nhigh_contrast=true\n"),
        )
    };
    let profile = || -> TestResult<_> {
        let dir = tempfile::tempdir()?;
        seed(dir.path(), &material, &policy)?;
        for _ in 0..3 {
            Live::open(dir.path(), &material, &policy, &options(), DAY)?.complete(true)?;
        }
        config(dir.path(), "us")?;
        Ok(dir)
    };
    let first = profile()?;
    let export = |name: &str| -> TestResult<_> {
        let path = first.path().join(name);
        ProgressStore::open_in(first.path())?.export_to(&path)?;
        Ok(serde_json::from_slice::<Value>(&std::fs::read(path)?)?)
    };
    let before = export("before.json")?;
    let (trace, frames) = record(first.path())?;
    let after = export("after.json")?;
    assert_eq!(before["sessions"], after["sessions"]);
    assert_eq!(before["code_checks"], after["code_checks"]);
    for frame in &frames {
        println!("{frame}\n");
    }
    assert!(frames[0].contains("Rust · daily") && frames[0].contains("0 of last"));
    let details = &frames[1];
    assert!(details.contains("Rust · standalone") && details.contains(":: in mapping"));
    assert!(
        details.contains("5 of last 60") && details.contains("0/41") && details.contains("0/20")
    );
    assert!(details.contains("20/50 check IDs retired") && details.contains("Not enough matched"));
    for cue in [
        "Esc back",
        "middle half] ms",
        "excluded gaps",
        "↓ pair",
        "progress",
    ] {
        assert!(details.contains(cue), "missing {cue}: {details}");
    }
    assert!(frames[2].contains("shell · daily") && frames[2].contains("0 of last"));
    assert!(frames[3].contains("Rust · standalone"));
    for (frame, scope) in frames[4..10].iter().zip([
        "shell · standalone",
        "Python · daily",
        "Python · standalone",
        "TypeScript · daily",
        "TypeScript · standalone",
        "Rust · daily",
    ]) {
        assert!(
            frame.contains(scope) && frame.contains("0 of last 60") && frame.contains("Esc back"),
            "{frame}"
        );
    }
    assert_eq!(frames[9], frames[0]);
    assert!(frames[10].contains("Progress · p programming"));
    let fresh = profile()?;
    assert_eq!(
        replay(&trace, &mut crate::headless::open_host(fresh.path())?)
            .map_err(|d| d.report())?
            .len(),
        frames.len()
    );
    config(fresh.path(), "uk")?;
    let (_, changed) = record(fresh.path())?;
    assert!(changed[1].contains("uk layout") && !changed[1].contains("0/41"));
    let backup = first.path().join("backup.sqlite3");
    ProgressStore::open_in(first.path())?.backup_to(&backup)?;
    let restored = tempfile::tempdir()?;
    ProgressStore::restore(restored.path(), &backup)?;
    config(restored.path(), "us")?;
    let (_, historic) = record(restored.path())?;
    assert!(historic[1].contains("disabled after restore") && historic[1].contains("0/41"));
    Ok(())
}
