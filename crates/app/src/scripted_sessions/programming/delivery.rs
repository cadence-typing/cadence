//! Live writer and reducer, with deterministic receipt delivery at boundaries.
mod daily;
mod progress;
mod replay;
mod retirement;
use super::{DAY, Material, Options, Path, TestResult, TrainerPolicy, session};
use crate::{
    cli::PackChoice,
    programming::{Host, attach, receipt},
};
use cadence_core::{
    Layout, MonoTick,
    code::Language,
    word_window::{Stage, Verdict},
};
use cadence_engine::{
    Engine, EventEnvelope, EventKind, Key, ScreenView, UnitSpan,
    programming::{Activity, Receipt, Report},
};
use cadence_runtime::SaveWorker;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

struct Live {
    engine: Engine,
    writer: SaveWorker,
    now: u64,
    retired: BTreeSet<String>,
}
fn wait<T>(
    mut poll: impl FnMut() -> Result<Option<T>, cadence_runtime::WriterError>,
) -> TestResult<T> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some(result) = poll()? {
            return Ok(result);
        }
        std::thread::yield_now();
    }
    Err("writer response deadline".into())
}
impl Live {
    fn open(
        dir: &Path,
        material: &Material,
        policy: &TrainerPolicy,
        options: &Options,
        day: i64,
    ) -> TestResult<Self> {
        let basis = session::practice_basis(options, Some(options.layout));
        let (mut writer, startup) = SaveWorker::open(
            Some(dir.to_owned()),
            policy.learning.history_window(),
            basis,
            material.queries(options, policy, basis.layout)?,
            Vec::new(),
        )?;
        let engine = material
            .build_engine(options, policy, &startup, day)?
            .with_layout(options.layout, session::content_class(options));
        let engine = attach(
            engine,
            options,
            policy,
            &startup,
            day,
            Host::Live(&mut writer),
        )?;
        let mut live = Self {
            engine,
            writer,
            now: 1,
            retired: BTreeSet::new(),
        };
        live.send(EventKind::StorageReady {
            next_session: startup.next_session,
            day,
            history: startup.history,
        })?;
        live.send(EventKind::Resized {
            columns: 60,
            rows: 18,
        })?;
        Ok(live)
    }
    fn view(&self) -> cadence_engine::PreparedView {
        self.engine.prepare(MonoTick::from_us(self.now))
    }
    fn report(&self) -> TestResult<Report> {
        self.view()
            .programming
            .ok_or_else(|| "no programming report".into())
    }
    fn frame(&self) -> TestResult<String> {
        let capture =
            cadence_driver::capture::capture(&self.engine, MonoTick::from_us(self.now), 60, 18);
        capture.validate()?;
        Ok(capture.text())
    }
    fn reduce(&mut self, kind: EventKind) -> TestResult<cadence_engine::Transition> {
        Ok(self.engine.reduce(EventEnvelope {
            seq: self.engine.consumed_events().next()?,
            at: MonoTick::from_us(self.now),
            kind,
        }))
    }
    fn send(&mut self, kind: EventKind) -> TestResult<bool> {
        let mut effects = vec![self.reduce(kind)?];
        let mut quit = false;
        while let Some(mut transition) = effects.pop() {
            quit |= transition.quit;
            if let Some(request) = transition.retirement {
                assert!(self.retired.insert(request.item.key().to_owned()));
                self.writer.try_retire(&request)?;
                let answer = wait(|| self.writer.try_retirement())?;
                let reply = receipt(answer);
                assert_eq!(reply, Receipt::Committed(request));
                let prior = self.view().screen;
                effects.push(self.reduce(EventKind::Retirement(reply.clone()))?);
                effects.push(self.reduce(EventKind::Retirement(reply))?);
                assert_eq!(prior, self.view().screen, "receipt replaced current prompt");
            }
            if transition.checkpoint.is_some() {
                self.writer.try_submit(&mut transition.checkpoint)?;
                let result = wait(|| self.writer.try_result())?;
                assert!(result.result.is_ok(), "{result:?}");
                effects.push(self.reduce(EventKind::SaveResult(result))?);
            }
        }
        Ok(quit)
    }
    fn complete(mut self, miss: bool) -> TestResult<(Report, BTreeSet<String>)> {
        let mut summary = None;
        for _ in 0..30_000 {
            let key = match self.view().screen {
                ScreenView::Today { .. } => Key::Enter,
                ScreenView::PhaseComplete { .. } => {
                    self.now += 1_000_000;
                    Key::Enter
                }
                ScreenView::Summary => {
                    let frame = self.frame()?;
                    println!("{frame}\n");
                    assert!(frame.contains("first pass") && frame.contains("targeted"));
                    if self.view().daily_programming.is_none() {
                        assert!(!frame.contains("No slips on key pairs"));
                        assert!(frame.contains("WPM · code only"), "{frame}");
                    }
                    summary = Some(self.report()?);
                    Key::Enter
                }
                ScreenView::Practice { spans, status, .. } => {
                    self.now += 200_000;
                    let expected = spans.iter().find_map(|span| match span {
                        UnitSpan::Cursor { expected } => Some(*expected),
                        _ => None,
                    });
                    if miss
                        && status.phase_label == "Rust"
                        && expected == Some(':')
                        && spans.windows(2).any(|pair| {
                            matches!(
                                pair,
                                [UnitSpan::Correct { unit: ':' }, UnitSpan::Cursor { .. }]
                            )
                        })
                    {
                        self.send(EventKind::Key(Key::Content(super::super::unit('x')?)))?;
                        self.now += 200_000;
                        self.send(EventKind::Key(Key::Backspace))?;
                        self.now += 200_000;
                    }
                    match expected {
                        Some('\n') | None => Key::Enter,
                        Some(c) => Key::Content(cadence_core::TrainingChar::new(c, Layout::Us)?),
                    }
                }
            };
            if self.send(EventKind::Key(key))? {
                self.writer.finish()?;
                return Ok((summary.ok_or("missing summary")?, self.retired));
            }
        }
        Err("did not finish live session".into())
    }
}
fn options() -> Options {
    let mut options = Options::defaults();
    options.minutes = Some(5);
    options.pack = Some(PackChoice::Coach(Language::Rust));
    options.seed = Some(42);
    options
}
fn seed(dir: &Path, material: &Material, policy: &TrainerPolicy) -> TestResult {
    for number in 1..=2 {
        let mut opts = options();
        opts.seed = Some(number);
        let live = Live::open(dir, material, policy, &opts, DAY)?;
        assert_eq!(live.report()?.activity, Activity::Mixed);
        let (_, ids) = live.complete(true)?;
        assert!(ids.is_empty());
    }
    Ok(())
}

#[test]
fn actual_commits_precede_ten_unique_checks_then_drill_and_later_comparison() -> TestResult {
    let dir = tempfile::tempdir()?;
    let material = Material::load()?;
    let policy = cadence_trainer::parse_policy(crate::POLICY.as_bytes())?;
    seed(dir.path(), &material, &policy)?;
    let mut ids = BTreeSet::new();
    for (step, day, stage) in [
        (1, DAY, Stage::Baseline),
        (2, DAY, Stage::Baseline),
        (3, DAY, Stage::Drill),
        (4, DAY, Stage::Wait),
        (5, DAY + 1, Stage::FollowUp),
        (6, DAY + 1, Stage::FollowUp),
        (7, DAY + 1, Stage::Finished),
    ] {
        let live = Live::open(dir.path(), &material, &policy, &options(), day)?;
        let frame = live.frame()?;
        println!("{frame}\n");
        let finding = live.report()?.finding.ok_or("lost recommendation")?;
        assert_eq!(finding.stage, stage, "step {step}: {finding:?}");
        assert_eq!(finding.direction.units, *b"::");
        assert!(live.retired.is_empty());
        if stage == Stage::Finished {
            assert_eq!(
                finding.verdict,
                Verdict::Compared {
                    fewer_errors: true,
                    faster: None
                }
            );
            assert_eq!((finding.before.attempts, finding.after.attempts), (20, 20));
        }
        let (report, records) = live.complete(day == DAY)?;
        match stage {
            Stage::Baseline | Stage::FollowUp => {
                assert_eq!(report.targeted, 10);
                assert_eq!(records.len(), 10);
                assert!(ids.is_disjoint(&records));
                ids.extend(records);
            }
            Stage::Drill => {
                assert!(records.is_empty());
                assert!(report.targeted > 0 && report.shown > report.targeted);
            }
            Stage::Wait | Stage::Finished => assert!(records.is_empty()),
        }
    }
    assert_eq!(ids.len(), 40);
    Ok(())
}
