#![cfg(test)]
//! Exercise the actual writer, one-wait reducer and bank release boundary.
//! No live display integration is assumed by this test.

use std::collections::BTreeSet;
use std::num::NonZeroU64;
use std::time::{Duration, Instant};

use cadence_core::code::{CheckStage, Language, Mode, Pair, Role};
use cadence_core::retirement::{Command, Input, Item, Ordinal, Request, Run, Stream};
use cadence_core::{ContentDigest, Layout, SessionId, UtcDay};
use cadence_data::retirement::{Checks, Outcome};
use cadence_runtime::{SaveWorker, WriterError};
use cadence_trainer::packs::bank::{Bank, BankError, CheckScope, Match, Proposal};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn writer(profile: &std::path::Path) -> TestResult<(SaveWorker, Run, BTreeSet<Item>)> {
    let (mut worker, startup) = SaveWorker::open(
        Some(profile.to_owned()),
        1,
        Default::default(),
        None,
        vec![],
    )?;
    let Checks::Ready { run, retired } = worker.open_checks(startup.next_session)? else {
        return Err("fresh profile expected".into());
    };
    Ok((worker, run, retired))
}

fn answer(writer: &mut SaveWorker) -> TestResult<(Request, Outcome)> {
    let timeout = Instant::now();
    while timeout.elapsed() < Duration::from_secs(10) {
        if let Some((owner, result)) = writer.try_retirement()? {
            return Ok((owner, result?));
        }
        std::thread::yield_now();
    }
    Err("missing retirement outcome".into())
}

fn scope(bank: &Bank) -> TestResult<CheckScope> {
    let pair = Pair {
        first: b':',
        second: b':',
    };
    let ids: BTreeSet<_> = bank.occurrences(pair).map(|p| p.id).collect();
    let item = bank
        .entries()
        .find(|item| item.role == Role::Baseline && ids.contains(&item.id))
        .ok_or("baseline missing")?;
    Ok(CheckScope {
        mode: Mode::Daily,
        layout: Layout::Us,
        pack: ContentDigest::from_bytes([3; 32]),
        policy: ContentDigest::from_bytes([4; 32]),
        target: Match {
            pair,
            context: item.context,
            bands: item.bands,
        },
        stage: CheckStage::Baseline,
        today: UtcDay::from_days_since_epoch(20_500)?,
    })
}

fn first(bank: &Bank, scope: CheckScope) -> TestResult<Proposal<'_>> {
    let retired = BTreeSet::new();
    let selected = bank
        .check_candidates(scope.target, scope.stage, scope.today, &retired)
        .next()
        .ok_or("missing candidate")?;
    Ok(bank.propose(scope, selected.id, &retired)?)
}

fn issue(stream: &mut Stream, proposal: &Proposal<'_>) -> TestResult<Request> {
    let Command::Retire(owner) = stream.step(Input::Begin(proposal.selection().clone()))? else {
        return Err("no command".into());
    };
    Ok(owner)
}

#[test]
fn lost_reply_recovers_once_then_restart_excludes_without_a_score() -> TestResult {
    let profile = tempfile::tempdir()?;
    let bank = Bank::shipped(Language::Rust)?;
    let scope = scope(&bank)?;
    let (mut worker, run, retired) = writer(profile.path())?;
    assert!(retired.is_empty());
    let mut stream = Stream::new(run);
    let proposal = first(&bank, scope)?;
    let owner = issue(&mut stream, &proposal)?;
    let pending = proposal.bind(owner.clone())?;
    worker.try_retire(pending.owner())?;
    assert!(matches!(worker.try_retire(&owner), Err(WriterError::Busy)));
    let lost = answer(&mut worker)?;
    assert_eq!(lost, (owner.clone(), Outcome::Recorded));
    let Command::Retire(retry) = stream.step(Input::Retry)? else {
        return Err("no retry".into());
    };
    assert_eq!(retry, owner);
    worker.try_retire(&retry)?;
    let (ack, outcome) = answer(&mut worker)?;
    assert_eq!(outcome, Outcome::Replay);
    let Command::Admit(permit) = stream.step(Input::Committed(ack.clone()))? else {
        return Err("no permit".into());
    };
    let prompt = pending.release(permit)?;
    assert!(
        prompt
            .windows(2)
            .any(|pair| pair.iter().all(|unit| unit.get() == ':'))
    );
    assert!(matches!(
        stream.step(Input::Committed(lost.0))?,
        Command::None
    ));
    worker.finish()?;
    let (mut next, new_run, retired) = writer(profile.path())?;
    assert_eq!(run.session, new_run.session);
    assert!(new_run.generation > run.generation);
    let excluded = bank.exclusions(&retired);
    assert_eq!(excluded.len(), 1);
    assert!(excluded.iter().any(|i| i.key() == owner.item.key()));
    assert!(
        bank.check_candidates(scope.target, scope.stage, scope.today, &excluded)
            .all(|m| m.id.key() != owner.item.key())
    );
    let mut restarted = Stream::new(new_run);
    let other = issue(&mut restarted, &first(&bank, scope)?)?;
    assert!(matches!(
        restarted.step(Input::Committed(ack))?,
        Command::None
    ));
    next.try_retire(&other)?;
    let (refusal, outcome) = answer(&mut next)?;
    assert_eq!(outcome, Outcome::Refused);
    assert!(matches!(
        restarted.step(Input::Refused(refusal))?,
        Command::Unavailable
    ));
    next.finish()?;
    Ok(())
}

#[test]
fn every_owner_field_fences_both_outcomes_and_an_abort_consumes_the_ordinal() -> TestResult {
    let profile = tempfile::tempdir()?;
    let bank = Bank::shipped(Language::Rust)?;
    let scope = scope(&bank)?;
    let (mut worker, run, _) = writer(profile.path())?;
    let mut stream = Stream::new(run);
    let proposal = first(&bank, scope)?;
    let abandoned = issue(&mut stream, &proposal)?;
    worker.try_retire(&abandoned)?;
    assert!(matches!(stream.step(Input::Abort)?, Command::None));
    let current = issue(&mut stream, &proposal)?;
    assert_ne!(abandoned.ordinal, current.ordinal);
    assert!(issue(&mut stream, &proposal).is_err());
    let (late, outcome) = answer(&mut worker)?;
    assert_eq!(outcome, Outcome::Recorded);
    assert!(matches!(
        stream.step(Input::Committed(late))?,
        Command::None
    ));
    let altered = |digest: ContentDigest| {
        let mut bytes = *digest.as_bytes();
        bytes[31] ^= 1;
        ContentDigest::from_bytes(bytes)
    };
    let second = NonZeroU64::new(2).ok_or("second")?;
    let c = &current;
    for stale in [
        Request {
            run: Run {
                profile: altered(run.profile),
                ..run
            },
            ..c.clone()
        },
        Request {
            run: Run {
                generation: second,
                ..run
            },
            ..c.clone()
        },
        Request {
            run: Run {
                session: SessionId::new(2)?,
                ..run
            },
            ..c.clone()
        },
        Request {
            ordinal: Ordinal(NonZeroU64::MIN),
            ..c.clone()
        },
        Request {
            bank: altered(c.bank),
            ..c.clone()
        },
        Request {
            check: altered(c.check),
            ..c.clone()
        },
        Request {
            item: Item::parse(&format!("shell-{}", "e".repeat(64)))?,
            ..c.clone()
        },
    ] {
        assert_ne!(&stale, c);
        assert!(matches!(
            stream.step(Input::Refused(stale.clone()))?,
            Command::None
        ));
        assert!(matches!(
            stream.step(Input::Committed(stale))?,
            Command::None
        ));
    }
    worker.try_retire(c)?;
    let (refused, outcome) = answer(&mut worker)?;
    assert_eq!(outcome, Outcome::Refused);
    assert!(matches!(
        stream.step(Input::Refused(refused))?,
        Command::Unavailable
    ));
    assert!(matches!(
        stream.step(Input::Committed(current))?,
        Command::None
    ));
    worker.finish()?;
    Ok(())
}

#[test]
fn permit_cannot_cross_a_mode_or_another_binding() -> TestResult {
    let profile = tempfile::tempdir()?;
    let bank = Bank::shipped(Language::Rust)?;
    let scope = scope(&bank)?;
    let (mut worker, run, _) = writer(profile.path())?;
    let mut stream = Stream::new(run);
    let daily = first(&bank, scope)?;
    let standalone = first(
        &bank,
        CheckScope {
            mode: Mode::Pack,
            ..scope
        },
    )?;
    let daily_owner = issue(&mut stream, &daily)?;
    assert_eq!(standalone.selection().item, daily_owner.item);
    assert_ne!(standalone.selection().check, daily_owner.check);
    assert!(matches!(
        standalone.bind(daily_owner.clone()),
        Err(BankError::Binding)
    ));
    let mut other = daily_owner.clone();
    other.ordinal = Ordinal(NonZeroU64::new(2).ok_or("second")?);
    let pending = daily.bind(other)?;
    worker.try_retire(&daily_owner)?;
    let (ack, outcome) = answer(&mut worker)?;
    assert_eq!(outcome, Outcome::Recorded);
    let Command::Admit(permit) = stream.step(Input::Committed(ack))? else {
        return Err("no permit".into());
    };
    assert!(matches!(pending.release(permit), Err(BankError::Binding)));
    worker.finish()?;
    Ok(())
}
