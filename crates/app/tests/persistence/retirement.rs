//! Abort the actual SQLite adapter immediately before COMMIT and immediately
//! after COMMIT but before acknowledgement. No display or fake success here.

use std::num::NonZeroU64;
use std::process::Command;

use cadence_core::retirement::{Item, Ordinal, Request, Run};
use cadence_core::{ContentDigest, SessionId};
use cadence_data::ProgressStore;
use cadence_data::retirement::{Checks, Outcome};

use super::TestResult;

fn request(run: Run) -> Result<Request, Box<dyn std::error::Error>> {
    Ok(Request {
        run,
        ordinal: Ordinal(NonZeroU64::MIN),
        item: Item::parse(&format!("rust-{}", "c".repeat(64)))?,
        bank: ContentDigest::from_bytes([3; 32]),
        check: ContentDigest::from_bytes([4; 32]),
    })
}

#[test]
fn commit_boundary() -> TestResult {
    const CHILD: &str = "CADENCE_RETIREMENT_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut store = ProgressStore::open_in(&std::env::current_dir()?.join("isolated"))?;
        let Checks::Ready { run, .. } = store.begin_checks(SessionId::FIRST)? else {
            return Err("no live run".into());
        };
        let result = store.retire(&request(run)?)?;
        return Err(format!("fault did not fire: {result:?}").into());
    }
    for (point, committed) in [("retirement-commit", false), ("retirement-ack", true)] {
        let dir = tempfile::tempdir()?;
        let output = Command::new(std::env::current_exe()?)
            .args(["--exact", "retirement::commit_boundary", "--nocapture"])
            .current_dir(dir.path())
            .env_clear()
            .env("HOME", dir.path())
            .env(CHILD, "1")
            .env("CADENCE_FAULT_STORE", point)
            .output()?;
        assert!(!output.status.success());
        assert!(
            super::stderr(&output).contains(&format!("test fault: abort at {point} #1")),
            "{output:?}"
        );
        let mut reopened = ProgressStore::open_in(&dir.path().join("isolated"))?;
        assert!(reopened.session_history()?.is_empty());
        let Checks::Ready { run, retired } = reopened.begin_checks(SessionId::FIRST)? else {
            return Err("no live run after crash".into());
        };
        assert_eq!(run.generation.get(), 2);
        let retry = request(run)?;
        assert_eq!(retired.contains(&retry.item), committed);
        assert_eq!(
            reopened.retire(&retry)?,
            if committed {
                Outcome::Refused
            } else {
                Outcome::Recorded
            }
        );
    }
    Ok(())
}
