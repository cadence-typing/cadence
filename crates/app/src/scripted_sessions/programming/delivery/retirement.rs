//! Exercise real phase boundaries with a delayed or missing acknowledgement.
use super::{
    Activity, DAY, EventKind, Key, Live, Material, Receipt, ScreenView, TestResult, UnitSpan,
    options, receipt, seed, wait,
};
use cadence_core::retirement::Request;
use cadence_data::{ProgressStore, retirement::Outcome};

fn request(live: &mut Live) -> TestResult<Request> {
    let mut transition = live.reduce(EventKind::Key(Key::Enter))?;
    // The initial score checkpoint has its own receipt. It cannot serve as
    // the programming commit even when dispatched on the same reduction.
    assert!(transition.checkpoint.is_some());
    live.writer.try_submit(&mut transition.checkpoint)?;
    let saved = wait(|| live.writer.try_result())?;
    assert!(saved.result.is_ok());
    live.send(EventKind::SaveResult(saved))?;
    assert_eq!(live.report()?.targeted, 0);
    Ok(transition.retirement.ok_or("missing retirement")?)
}
fn advance(live: &mut Live) -> TestResult {
    let prior = live.report()?.shown;
    for _ in 0..=300 {
        let ScreenView::Practice { spans, .. } = live.view().screen else {
            return Err("not practising".into());
        };
        let expected = spans.iter().find_map(|span| match span {
            UnitSpan::Cursor { expected } => Some(*expected),
            _ => None,
        });
        let key = match expected {
            None | Some('\n') => Key::Enter,
            Some(c) => Key::Content(super::super::super::unit(c)?),
        };
        live.now += 200_000;
        assert!(!live.send(EventKind::Key(key))?);
        if live.report()?.shown != prior {
            return Ok(());
        }
    }
    Err("prompt never advanced".into())
}

#[test]
fn real_phase_waits_for_current_commit_and_ignores_aborted_replies() -> TestResult {
    let dir = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    seed(dir.path(), &material, &policy)?;
    let open = || Live::open(dir.path(), &material, &policy, &options(), DAY);
    let mut live = open()?;
    let first = request(&mut live)?;
    live.writer.try_retire(&first)?;
    let reply = wait(|| live.writer.try_retirement())?;
    assert!(matches!(reply.1, Ok(Outcome::Recorded)));
    // Durable but unreplied: no target even after another complete prompt.
    advance(&mut live)?;
    assert_eq!(live.report()?.targeted, 0);
    live.send(EventKind::Key(Key::Interrupt))?;
    live.send(EventKind::Retirement(receipt(reply)))?;
    assert_eq!(live.report()?.targeted, 0);
    assert!(live.send(EventKind::Key(Key::Enter))?);
    live.writer.finish()?;

    let mut restarted = open()?;
    let second = request(&mut restarted)?;
    assert_ne!(first.item, second.item);
    assert_ne!(first.run.generation, second.run.generation);
    for stale in [Receipt::Committed(first.clone()), Receipt::Refused(first)] {
        restarted.send(EventKind::Retirement(stale))?;
        advance(&mut restarted)?;
        assert_eq!(restarted.report()?.targeted, 0);
        assert_eq!(restarted.report()?.activity, Activity::Check);
    }
    restarted.writer.try_retire(&second)?;
    let committed = wait(|| restarted.writer.try_retirement())?;
    restarted.send(EventKind::Retirement(receipt(committed)))?;
    assert_eq!(restarted.report()?.targeted, 0);
    advance(&mut restarted)?;
    assert_eq!(restarted.report()?.targeted, 1);
    let frame = restarted.frame()?;
    assert!(frame.contains("Baseline check"), "{frame}");
    restarted.send(EventKind::Key(Key::Interrupt))?;
    assert!(restarted.send(EventKind::Key(Key::Enter))?);
    restarted.writer.finish()?;
    Ok(())
}

#[test]
fn lost_boundary_grants_exhaust_a_real_bank_without_awarding_checks() -> TestResult {
    let dir = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    seed(dir.path(), &material, &policy)?;
    let mut retired = std::collections::BTreeSet::new();
    // At most the 30 Rust mapping baseline IDs in the shipped coverage table.
    for _ in 0..=30 {
        let mut live = Live::open(dir.path(), &material, &policy, &options(), DAY)?;
        let report = live.report()?;
        let finding = report.finding.ok_or("lost mixed support")?;
        assert_eq!(finding.before.attempts, 0);
        if report.activity == Activity::Unavailable {
            assert!(!retired.is_empty());
            assert!(live.frame()?.contains("No fresh check available"));
            let (summary, issued) = live.complete(false)?;
            assert_eq!(summary.targeted, 0);
            assert!(issued.is_empty());
            return Ok(());
        }
        let owner = request(&mut live)?;
        assert!(retired.insert(owner.item.clone()));
        live.writer.try_retire(&owner)?;
        let committed = wait(|| live.writer.try_retirement())?;
        assert!(matches!(committed.1, Ok(Outcome::Recorded)));
        live.send(EventKind::Key(Key::Content(super::super::super::unit(
            'x',
        )?)))?;
        live.now += 300_000_000;
        live.send(EventKind::Retirement(receipt(committed)))?;
        assert_eq!(live.report()?.targeted, 0);
        assert!(matches!(
            live.view().screen,
            ScreenView::PhaseComplete { .. }
        ));
        live.now += 1_000_000;
        live.send(EventKind::Key(Key::Enter))?;
        assert!(live.send(EventKind::Key(Key::Enter))?);
        live.writer.finish()?;
    }
    Err("exhausted check bank still offers a check".into())
}

#[test]
fn refused_and_restored_checks_keep_practice_but_never_claim_a_target() -> TestResult {
    let dir = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    seed(dir.path(), &material, &policy)?;
    let mut live = Live::open(dir.path(), &material, &policy, &options(), DAY)?;
    let owner = request(&mut live)?;
    live.send(EventKind::Retirement(Receipt::Refused(owner.clone())))?;
    live.send(EventKind::Retirement(Receipt::Committed(owner)))?;
    advance(&mut live)?;
    assert_eq!(live.report()?.activity, Activity::Unavailable);
    assert_eq!(live.report()?.targeted, 0);
    live.send(EventKind::Key(Key::Interrupt))?;
    assert!(live.send(EventKind::Key(Key::Enter))?);
    live.writer.finish()?;
    let backup = dir.path().join("before.sqlite3");
    ProgressStore::open_in(dir.path())?.backup_to(&backup)?;
    let restored = tempfile::tempdir()?;
    ProgressStore::restore(restored.path(), &backup)?;
    let fallback = Live::open(restored.path(), &material, &policy, &options(), DAY)?;
    assert_eq!(fallback.report()?.activity, Activity::Unavailable);
    assert!(fallback.frame()?.contains("No fresh check available"));
    let (report, retired) = fallback.complete(true)?;
    assert!(retired.is_empty());
    assert_eq!(report.targeted, 0);
    Ok(())
}
