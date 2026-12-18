#![cfg(test)]
//! Built-binary boundaries for authored programming practice.

use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn binary(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cadence"));
    command
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("TZ", "UTC")
        .env("PATH", "/usr/bin:/bin")
        .current_dir(home);
    command
}

#[test]
fn invalid_coach_selections_never_open_storage() -> TestResult {
    for (args, diagnostic) in [
        (vec!["--coach"], "--coach requires"),
        (vec!["--coach", "--pack", "notes"], "--coach requires"),
        (
            vec!["--pack", "code-rust", "--coach", "--track", "words"],
            "cannot be combined",
        ),
        (
            vec!["--coach", "--pack", "code-rust", "--coach"],
            "duplicate --coach",
        ),
        (
            vec!["--coach", "--pack", "code-shell", "doctor", "--json"],
            "only to practice",
        ),
    ] {
        let dir = tempfile::tempdir()?;
        let result = binary(dir.path()).args(args).output()?;
        assert!(!result.status.success());
        let reason = String::from_utf8(result.stderr)?;
        assert!(reason.contains(diagnostic), "{reason}");
        assert!(dir.path().read_dir()?.next().is_none());
    }
    Ok(())
}

fn requests(rows: Vec<(&str, Value)>) -> TestResult<String> {
    let mut text = String::new();
    for (index, (op, args)) in (1_u64..).zip(rows) {
        text.push_str(&serde_json::to_string(
            &json!({"v":1,"id":index.to_string(),"op":op,"args":args}),
        )?);
        text.push('\n');
    }
    Ok(text)
}

fn headless(home: &Path, profile: &Path, script: String, record: bool) -> TestResult<Vec<Value>> {
    let req = home.join("requests.jsonl");
    std::fs::write(&req, script)?;
    let mut command = binary(home);
    command
        .arg("headless")
        .arg("--profile-dir")
        .arg(profile)
        .arg("--script")
        .arg(req);
    if record {
        command
            .arg("--record")
            .arg(home.join("trace.jsonl"))
            .arg("--record-content");
    }
    let result = command.output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut replies = Vec::new();
    for line in std::str::from_utf8(&result.stdout)?.lines() {
        let reply: Value = serde_json::from_str(line)?;
        assert_eq!(reply["ok"], true, "{reply}");
        replies.push(reply["result"].clone());
    }
    Ok(replies)
}

fn press(key: &str) -> (&'static str, Value) {
    (
        "key",
        json!({"key":key,"kind":"press","modifiers":[],"source":"unverified"}),
    )
}

#[test]
fn authored_pack_scenarios_replay_the_real_prompt_and_score() -> TestResult {
    for (name, label) in [
        ("coach-rust", "Rust"),
        ("coach-shell", "shell"),
        ("coach-python", "Python"),
        ("coach-typescript", "TypeScript"),
    ] {
        let root = tempfile::tempdir()?;
        let dir = root.path();
        let script = requests(vec![
            ("hello", json!({"scenario":name})),
            ("resize", json!({"columns":60,"rows":18})),
            ("capture", json!({"format":"text"})),
            press("Enter"),
            ("capture", json!({"format":"both"})),
            ("text", json!({"text":"xx","inter_key_microseconds":200000})),
            ("snapshot", json!({})),
            ("quit", json!({"flush":true})),
        ])?;
        let replies = headless(dir, &dir.join("profile"), script, true)?;
        let today = replies[2]["text"].as_str().ok_or("missing Today")?;
        assert!(today.contains(label) && today.contains("Mixed code sample"));
        assert!(!today.contains("warm-up"));
        assert!(
            replies[4]["text"]
                .as_str()
                .ok_or("missing capture")?
                .contains(label)
        );
        let scored = &replies[6]["tracks"][0];
        assert_eq!(scored["track"], label, "{scored}");
        assert_eq!(scored["first_pass"]["attempted"], "2");
        let replay = binary(dir)
            .arg("replay")
            .arg(dir.join("trace.jsonl"))
            .arg("--read-only")
            .output()?;
        assert!(
            replay.status.success(),
            "{}",
            String::from_utf8_lossy(&replay.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&replay.stdout)?["replayed"],
            true
        );
    }
    Ok(())
}

#[test]
fn settings_save_and_disable_the_next_daily_phase_across_restarts() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path();
    let profile = home.join("profile");
    std::fs::create_dir(&profile)?;
    let config = profile.join("config.toml");
    std::fs::write(&config, "# retained\n[session]\nminutes = 15\n")?;
    let index = cadence_core::settings::KEYS
        .iter()
        .position(|entry| entry.name == "session.programming")
        .ok_or("setting")?;
    for (key, expected, before) in [
        ("Right", "rust", None),
        ("Left", "off", Some("Rust")),
        ("Right", "rust", None),
        ("Right", "shell", Some("Rust")),
        ("Right", "alternate", Some("shell")),
        ("Right", "python", Some("Rust")),
        ("Right", "typescript", Some("Python")),
        ("Right", "cycle", Some("TypeScript")),
        ("Right", "off", Some("Rust")),
    ] {
        let mut actions = vec![
            ("hello", json!({})),
            ("resize", json!({"columns":60,"rows":18})),
            ("capture", json!({"format":"text"})),
            press("s"),
        ];
        actions.extend((0..index).map(|_| press("Down")));
        actions.extend([
            press(key),
            press("Enter"),
            ("capture", json!({"format":"text"})),
            ("quit", json!({"flush":true})),
        ]);
        let replies = headless(home, &profile, requests(actions)?, false)?;
        let today = replies[2]["text"].as_str().ok_or("Today")?;
        for name in ["Rust", "shell", "Python", "TypeScript"] {
            assert_eq!(
                today.contains(&format!("{name} · 2:00")),
                before == Some(name),
                "{today}"
            );
        }
        let file = std::fs::read_to_string(&config)?;
        assert!(file.contains("# retained"));
        assert!(
            file.contains(&format!("programming = \"{expected}\"")),
            "{file}"
        );
    }
    let after = headless(
        home,
        &profile,
        requests(vec![
            ("hello", json!({})),
            ("capture", json!({"format":"text"})),
            ("quit", json!({"flush":true})),
        ])?,
        false,
    )?;
    assert!(!after[1]["text"].as_str().ok_or("Today")?.contains("Rust"));
    Ok(())
}
