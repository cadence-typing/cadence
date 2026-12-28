#![cfg(test)]
//! Real pseudo-terminal smoke test for the compiled `cadence` binary.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use tempfile::TempDir;

#[test]
fn binary_runs_in_real_pty_and_exits_cleanly() {
    let dir = TempDir::new().unwrap();
    let db = dir.path().join("v2.sqlite");
    let cfg = dir.path().join("v2.toml");

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();

    let mut cmd = CommandBuilder::new(env!("CARGO_BIN_EXE_cadence"));
    cmd.args([
        "--db",
        db.to_str().unwrap(),
        "--config",
        cfg.to_str().unwrap(),
    ]);
    cmd.env("TERM", "xterm-256color");

    let mut child = pair.slave.spawn_command(cmd).unwrap();
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().unwrap();
    let mut writer = pair.master.take_writer().unwrap();

    // Wait briefly for DECDHL probe fallback / initial Today paint, then press Enter then Ctrl+C.
    let reader_handle = std::thread::spawn(move || {
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
        out
    });

    std::thread::sleep(Duration::from_millis(350));
    writer.write_all(b"\r").unwrap();
    writer.flush().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    writer.write_all(b"\x03").unwrap();
    writer.flush().unwrap();

    let status = child.wait().unwrap();
    drop(writer);
    drop(pair.master);
    let captured = reader_handle.join().unwrap();

    assert!(status.success(), "cadence exited with {status:?}");
    let text = String::from_utf8_lossy(&captured);
    assert!(
        text.contains("CADENCE v2") || !captured.is_empty(),
        "expected terminal frames to be emitted"
    );
    assert!(db.exists(), "expected SQLite profile to be created");
}
