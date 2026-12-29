//! Cadence v2 CLI & thin Crossterm event loop.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, UNIX_EPOCH};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use tauten::cap::{MonotonicClock, ReadDir, WallClock, WriteDir};

use cadence::app::{App, AppEvent, Effect};
use cadence::calculus::error_posterior_bps;
use cadence::config::{Config, ConfigFile};
use cadence::corpus::{Corpus, SourceCap};
use cadence::store::{Store, day_from_system_time};
use cadence::tui::{TerminalGuard, paint};

const POLL_INTERVAL: Duration = Duration::from_millis(20);

#[tauten::startup]
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("cadence: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn parent_dir(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

#[tauten::startup]
fn mint_dir_and_file(path: &Path) -> Result<(WriteDir, String), String> {
    let parent = parent_dir(path);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid file path: {}", path.display()))?
        .to_string();
    let dir = WriteDir::open(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    Ok((dir, file_name))
}

#[tauten::startup]
fn mint_source_caps(paths: &[String], home: &Path) -> Vec<SourceCap> {
    let mut caps = Vec::new();
    for raw in paths {
        let resolved = match raw.strip_prefix("~/") {
            Some(rest) => home.join(rest),
            None if raw == "~" => home.to_path_buf(),
            None => PathBuf::from(raw),
        };
        let Ok(meta) = std::fs::metadata(&resolved) else {
            continue;
        };
        if meta.is_dir() {
            if let Ok(dir) = ReadDir::open(&resolved) {
                caps.push(SourceCap::Dir(dir));
            }
        } else if meta.is_file()
            && meta.len() <= cadence::corpus::MAX_FILE_BYTES
            && let Some(name) = resolved.file_name().and_then(|n| n.to_str())
            && let Ok(dir) = ReadDir::open(parent_dir(&resolved))
        {
            caps.push(SourceCap::File {
                dir,
                file_name: name.to_string(),
            });
        }
    }
    caps
}

#[tauten::startup]
fn run() -> Result<(), String> {
    let env_path = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let home = env_path("HOME").unwrap_or_else(|| PathBuf::from("."));
    let mut config_path = env_path("XDG_CONFIG_HOME")
        .unwrap_or_else(|| home.join(".config"))
        .join("cadence/v2.toml");
    let mut db_path = env_path("XDG_DATA_HOME")
        .unwrap_or_else(|| home.join(".local/share"))
        .join("cadence/v2.sqlite");
    let mut args = std::env::args().skip(1);
    let mut cmd: Option<String> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => {
                let p = args.next().ok_or("--config requires a path")?;
                config_path = PathBuf::from(p);
            }
            "--db" => {
                let p = args.next().ok_or("--db requires a path")?;
                db_path = PathBuf::from(p);
            }
            "-h" | "--help" | "help" => {
                print_help();
                return Ok(());
            }
            "-V" | "--version" => {
                println!("cadence {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other if cmd.is_none() => cmd = Some(other.to_string()),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }

    // Mint narrow capabilities once at the #[tauten::startup] boundary (TAU-S050).
    let wall_clock = WallClock::system();
    let monotonic_clock = MonotonicClock::system();
    let (config_dir, name) = mint_dir_and_file(&config_path)?;
    let config_file = ConfigFile::open(&config_dir, name).map_err(|e| e.to_string())?;
    let (db_dir, db_file) = mint_dir_and_file(&db_path)?;

    let config = config_file.load_or_default().map_err(|e| e.to_string())?;
    let store = Store::open_in(&db_dir, &db_file).map_err(|e| e.to_string())?;
    let profile = store.load_snapshot().map_err(|e| e.to_string())?;
    let now = wall_clock.now();
    let today = day_from_system_time(now, jiff::tz::TimeZone::system());

    match cmd.as_deref() {
        Some("stats") => {
            print_stats(&config, &profile, today);
            Ok(())
        }
        Some("config") => {
            let rendered = toml::to_string_pretty(&config).map_err(|e| e.to_string())?;
            println!("# {}\n{rendered}", config_path.display());
            Ok(())
        }
        Some(other) => Err(format!("unknown subcommand '{other}' (try --help)")),
        None => {
            let corpus = Corpus::load_from_caps(
                &mint_source_caps(&config.sources.code, &home),
                &mint_source_caps(&config.sources.prose, &home),
                &mint_source_caps(&config.sources.shell, &home),
            );
            let seed = now.duration_since(UNIX_EPOCH).map_or(1, |d| {
                u64::try_from(d.as_nanos() & u128::from(u64::MAX)).unwrap_or(1)
            });
            let app = App::new(config, profile, corpus, today, seed);
            run_tui(app, &config_file, store, monotonic_clock)
        }
    }
}

fn print_help() {
    println!(
        "cadence v2 — Personal daily typing practice TUI backed by Lean 4 proofs\n\n\
         USAGE:\n  \
           cadence [--config PATH] [--db PATH] [stats | config | --help | --version]\n\n\
         DAILY LOOP:\n  \
           Run `cadence` with no subcommand to launch the calm TUI.\n  \
           Configure local code/prose/shell corpora under `[sources]` in v2.toml."
    );
}

fn print_stats(config: &Config, profile: &cadence::store::ProfileSnapshot, today: u64) {
    let plan = cadence::calculus::plan_daily_session(
        &config.activities,
        &profile.deficits,
        config.daily_seconds(),
    );
    println!("Cadence v2 Profile");
    println!(
        "  Sessions: {} | Tracked skills: {} | Due SRS: {}",
        profile.session_count,
        profile.skills.len(),
        profile.due_items(today, None).len()
    );
    println!(
        "  Today's fair deficit plan ({} min):",
        config.daily_minutes
    );
    for (act, sec) in plan {
        println!("    - {:<22} {}m {:02}s", act.label(), sec / 60, sec % 60);
    }
    let weak = profile.weakest_skills(5);
    if !weak.is_empty() {
        println!("  Weakest skills:");
        for (rec, prio) in weak {
            let err = error_posterior_bps(rec.attempts, rec.misses);
            println!(
                "    - [{}] '{}' err={}.{:02}% ({}/{}) prio={}",
                rec.kind.as_str(),
                rec.key,
                err / 100,
                err % 100,
                rec.misses,
                rec.attempts,
                prio
            );
        }
    }
}

fn run_tui(
    mut app: App,
    config_file: &ConfigFile,
    mut store: Store,
    monotonic_clock: MonotonicClock,
) -> Result<(), String> {
    let mut guard = TerminalGuard::enter().map_err(|e| e.to_string())?;
    let support = guard.text_support();

    let mut last_tick = monotonic_clock.now();

    while !app.should_quit {
        if guard.signaled() {
            let effects = app.handle(AppEvent::Quit);
            apply_effects(effects, &mut store, config_file, &mut app)?;
            break;
        }
        guard
            .draw(|buf, rows| paint(buf, rows, &app, support))
            .map_err(|e| e.to_string())?;

        if event::poll(POLL_INTERVAL).map_err(|e| e.to_string())? {
            let ev = event::read().map_err(|e| e.to_string())?;
            if let Some(app_ev) = translate_event(ev) {
                let now = monotonic_clock.now();
                let delta_us =
                    u64::try_from(now.duration_since(last_tick).as_micros()).unwrap_or(u64::MAX);
                last_tick = now;
                let mut effects = app.handle(AppEvent::Tick { delta_us });
                effects.extend(app.handle(app_ev));
                apply_effects(effects, &mut store, config_file, &mut app)?;
            }
        } else {
            let now = monotonic_clock.now();
            let delta_us =
                u64::try_from(now.duration_since(last_tick).as_micros()).unwrap_or(u64::MAX);
            last_tick = now;
            let effects = app.handle(AppEvent::Tick { delta_us });
            apply_effects(effects, &mut store, config_file, &mut app)?;
        }
    }

    guard.restore().map_err(|e| e.to_string())?;
    Ok(())
}

fn translate_event(ev: Event) -> Option<AppEvent> {
    match ev {
        Event::FocusLost => Some(AppEvent::FocusLost),
        Event::Key(KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press | KeyEventKind::Repeat,
            ..
        }) => {
            if modifiers.contains(KeyModifiers::CONTROL) {
                return if code == KeyCode::Char('c') {
                    Some(AppEvent::Quit)
                } else if code == KeyCode::Char('w') || code == KeyCode::Backspace {
                    Some(AppEvent::DeleteWord)
                } else {
                    None
                };
            }
            if modifiers.contains(KeyModifiers::ALT) && code == KeyCode::Backspace {
                return Some(AppEvent::DeleteWord);
            }
            match code {
                KeyCode::Enter => Some(AppEvent::Enter),
                KeyCode::Backspace => Some(AppEvent::Backspace),
                KeyCode::Tab => Some(AppEvent::Tab),
                KeyCode::Esc => Some(AppEvent::Esc),
                KeyCode::Up => Some(AppEvent::Up),
                KeyCode::Down => Some(AppEvent::Down),
                KeyCode::Left => Some(AppEvent::Left),
                KeyCode::Right => Some(AppEvent::Right),
                KeyCode::Char(ch) => Some(AppEvent::Char(ch)),
                KeyCode::Home
                | KeyCode::End
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::BackTab
                | KeyCode::Delete
                | KeyCode::Insert
                | KeyCode::F(_)
                | KeyCode::Null
                | KeyCode::CapsLock
                | KeyCode::ScrollLock
                | KeyCode::NumLock
                | KeyCode::PrintScreen
                | KeyCode::Pause
                | KeyCode::Menu
                | KeyCode::KeypadBegin
                | KeyCode::Media(_)
                | KeyCode::Modifier(_) => None,
            }
        }
        Event::FocusGained
        | Event::Key(_)
        | Event::Mouse(_)
        | Event::Paste(_)
        | Event::Resize(..) => None,
    }
}

fn apply_effects(
    effects: Vec<Effect>,
    store: &mut Store,
    config_file: &ConfigFile,
    app: &mut App,
) -> Result<(), String> {
    for effect in effects {
        match effect {
            Effect::SaveExercise {
                activity,
                today,
                session_seq,
                observations,
                lexemes,
            } => {
                store
                    .record_exercise(activity, today, session_seq, &observations, &lexemes)
                    .map_err(|e| e.to_string())?;
                app.profile = store.load_snapshot().map_err(|e| e.to_string())?;
            }
            Effect::CommitSession {
                day,
                duration_sec,
                summary,
                per_activity,
                deficits,
                pace_targets,
            } => {
                store
                    .commit_session(
                        day,
                        duration_sec,
                        summary,
                        &per_activity,
                        &deficits,
                        &pace_targets,
                    )
                    .map_err(|e| e.to_string())?;
                app.profile = store.load_snapshot().map_err(|e| e.to_string())?;
                app.replan_today();
            }
            Effect::SaveConfig(cfg) => {
                config_file.save(&cfg).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_caps_use_the_supplied_home_and_skip_oversized_files() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("cli.sh"), "cargo test --locked\n").unwrap();
        std::fs::File::create(home.path().join("large.sh"))
            .unwrap()
            .set_len(cadence::corpus::MAX_FILE_BYTES + 1)
            .unwrap();
        let caps = mint_source_caps(&["~/cli.sh".into(), "~/large.sh".into()], home.path());
        assert_eq!(caps.len(), 1);
        let corpus = Corpus::load_from_caps(&[], &[], &caps);
        assert_eq!(corpus.local_shell_count, 1);
        assert_eq!(parent_dir(Path::new("cli.sh")), Path::new("."));
    }
}
