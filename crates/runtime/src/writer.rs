//! A single SQLite writer with one reserved command and result slot.
//!
//! Submission never blocks the owner. A worker's terminal outcome remains
//! in the result channel until consumed; a wakeup is not the save fact.
//! Shutdown joins only after the owner has consumed the final receipt.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cadence_core::progress::{Checkpoint, SaveResult};
use cadence_core::retirement::Request as CheckRequest;
use cadence_data::retirement::{Checks, Outcome as Retirement};
use cadence_data::{ProgressStore, StoreBootstrap, StoreError};

/// One in-flight checkpoint, matching the engine's save-state contract.
const SAVE_SLOT_COUNT: usize = 1;
/// One in-flight history query (#81): the engine keeps one per kind.
const HISTORY_SLOT_COUNT: usize = 1;
/// One check pending, independent of ordinary checkpoint and history slots.
const CHECK_SLOT_COUNT: usize = 1;

/// A durable retirement outcome, always accompanied by the complete owner.
pub type CheckAnswer = (CheckRequest, Result<Retirement, StoreError>);

/// What the writer is asked to do. A query never delays a save past the
/// one ahead of it, and its answer has its own channel.
enum Request {
    // Boxed: a checkpoint is far larger than a query.
    Save(Box<Checkpoint>),
    OpenChecks(
        cadence_core::SessionId,
        SyncSender<Result<Checks, StoreError>>,
    ),
    Retire(CheckRequest, SyncSender<CheckAnswer>),
    History(cadence_engine::jobs::JobTicket, usize),
}

/// A history query's answer, with the ticket it answers (#81).
pub type HistoryAnswer = (
    cadence_engine::jobs::JobTicket,
    Result<Vec<cadence_core::progress::HistoryPoint>, String>,
);
/// Startup watchdog is wall time, never practice time.
const STORE_STARTUP_TIMEOUT: Duration = Duration::from_secs(10);

/// Save transport failures, distinct from a database commit rejection.
#[derive(Debug)]
pub enum WriterError {
    /// Database startup failed before entering the terminal.
    Store(StoreError),
    /// A thread could not be created.
    Spawn(std::io::Error),
    /// Store startup did not finish within its watchdog.
    StartupTimeout,
    /// A retirement reply did not arrive during shutdown.
    RetirementTimeout,
    /// The owner has not yet consumed its reserved terminal result.
    Busy,
    /// The writer exited without a terminal result.
    Disconnected,
    /// The worker panicked; no success is fabricated.
    Panicked,
}

impl std::fmt::Display for WriterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Store(error) => error.fmt(f),
            Self::Spawn(error) => write!(f, "cannot start progress writer: {error}"),
            Self::StartupTimeout => f.write_str("progress writer startup timed out"),
            Self::RetirementTimeout => {
                f.write_str("programming retirement not acknowledged during shutdown")
            }
            Self::Busy => f.write_str("progress writer's reserved slot is occupied"),
            Self::Disconnected => {
                f.write_str("progress writer disconnected before acknowledgement")
            }
            Self::Panicked => {
                f.write_str("progress writer panicked; unacknowledged progress is not saved")
            }
        }
    }
}

impl std::error::Error for WriterError {}

/// Owner-side handle. The database and its advisory lock live on the worker.
pub struct SaveWorker {
    requests: SyncSender<Request>,
    results: Receiver<SaveResult>,
    history: Receiver<HistoryAnswer>,
    check: Option<Receiver<CheckAnswer>>,
    thread: JoinHandle<()>,
}

impl SaveWorker {
    /// Opens a private/profile database on the writer before terminal entry.
    pub fn open(
        profile: Option<PathBuf>,
        learner_window: usize,
        basis: cadence_core::comparison::PracticeBasis,
        queries: cadence_data::Queries,
        audit: Vec<(&'static str, String)>,
    ) -> Result<(Self, StoreBootstrap), WriterError> {
        let (requests, incoming) =
            mpsc::sync_channel(SAVE_SLOT_COUNT + HISTORY_SLOT_COUNT + CHECK_SLOT_COUNT);
        let (answers, history) = mpsc::sync_channel(HISTORY_SLOT_COUNT);
        let (outgoing, results) = mpsc::sync_channel(SAVE_SLOT_COUNT);
        let (startup, ready) = mpsc::sync_channel(SAVE_SLOT_COUNT);
        let thread = thread::Builder::new()
            .name("cadence-progress".to_string())
            .spawn(move || {
                writer_loop(
                    profile,
                    learner_window,
                    (basis, queries, audit),
                    incoming,
                    (outgoing, answers),
                    startup,
                );
            })
            .map_err(WriterError::Spawn)?;
        match ready.recv_timeout(STORE_STARTUP_TIMEOUT) {
            Ok(Ok(bootstrap)) => Ok((
                Self {
                    requests,
                    results,
                    history,
                    check: None,
                    thread,
                },
                bootstrap,
            )),
            Ok(Err(error)) => {
                thread
                    .join()
                    .map_err(|_panic_payload| WriterError::Panicked)?;
                Err(WriterError::Store(error))
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Err(WriterError::StartupTimeout),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(WriterError::Disconnected),
        }
    }

    /// Leaves the checkpoint in its owner's pending slot when submission fails.
    pub fn try_submit(&self, pending: &mut Option<Checkpoint>) -> Result<(), WriterError> {
        let Some(checkpoint) = pending.take() else {
            return Ok(());
        };
        match self.requests.try_send(Request::Save(Box::new(checkpoint))) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(Request::Save(checkpoint))) => {
                *pending = Some(*checkpoint);
                Err(WriterError::Busy)
            }
            Err(TrySendError::Disconnected(Request::Save(checkpoint))) => {
                *pending = Some(*checkpoint);
                Err(WriterError::Disconnected)
            }
            Err(TrySendError::Full(
                Request::History(..) | Request::OpenChecks(..) | Request::Retire(..),
            )) => Err(WriterError::Busy),
            Err(TrySendError::Disconnected(
                Request::History(..) | Request::OpenChecks(..) | Request::Retire(..),
            )) => Err(WriterError::Disconnected),
        }
    }

    /// Establish a fresh writer generation during startup only, before any
    /// key admission. Never call from a key handler or during a wait.
    ///
    /// # Errors
    /// Rejects outstanding work, store failure or a lost worker.
    pub fn open_checks(&mut self, session: cadence_core::SessionId) -> Result<Checks, WriterError> {
        if self.check.is_some() {
            return Err(WriterError::Busy);
        }
        let (send, recv) = mpsc::sync_channel(CHECK_SLOT_COUNT);
        self.requests
            .try_send(Request::OpenChecks(session, send))
            .map_err(submission_error)?;
        recv.recv_timeout(STORE_STARTUP_TIMEOUT)
            .map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => WriterError::StartupTimeout,
                mpsc::RecvTimeoutError::Disconnected => WriterError::Disconnected,
            })?
            .map_err(WriterError::Store)
    }

    /// Nonblocking submission. The driver retains the request on failure.
    ///
    /// # Errors
    /// No second request until the previous reply has been consumed.
    pub fn try_retire(&mut self, request: &CheckRequest) -> Result<(), WriterError> {
        if self.check.is_some() {
            return Err(WriterError::Busy);
        }
        let (send, recv) = mpsc::sync_channel(CHECK_SLOT_COUNT);
        self.requests
            .try_send(Request::Retire(request.clone(), send))
            .map_err(submission_error)?;
        self.check = Some(recv);
        Ok(())
    }

    /// Receive the exact owner even on a storage error. Nonblocking.
    ///
    /// # Errors
    /// Failure of the owning worker, never a fabricated successful reply.
    pub fn try_retirement(&mut self) -> Result<Option<CheckAnswer>, WriterError> {
        let Some(wait) = &self.check else {
            return Ok(None);
        };
        match wait.try_recv() {
            Ok(result) => {
                self.check = None;
                Ok(Some(result))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(WriterError::Disconnected),
        }
    }

    /// Drain an aborted phase only after terminal restoration. Normal
    /// admission uses `try_retirement`, never this blocking teardown.
    /// # Errors
    /// Lost or stalled writer. The caller must treat this as unacknowledged.
    pub fn drain_retirement(&mut self) -> Result<Option<CheckAnswer>, WriterError> {
        let Some(reply) = self.check.take() else {
            return Ok(None);
        };
        reply
            .recv_timeout(STORE_STARTUP_TIMEOUT)
            .map(Some)
            .map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => WriterError::RetirementTimeout,
                mpsc::RecvTimeoutError::Disconnected => WriterError::Disconnected,
            })
    }

    /// Asks for the newest `limit` sessions' history (#81).
    ///
    /// # Errors
    /// Busy or disconnected.
    pub fn try_query(
        &self,
        ticket: cadence_engine::jobs::JobTicket,
        limit: usize,
    ) -> Result<(), WriterError> {
        self.requests
            .try_send(Request::History(ticket, limit))
            .map_err(|error| match error {
                TrySendError::Full(_) => WriterError::Busy,
                TrySendError::Disconnected(_) => WriterError::Disconnected,
            })
    }

    /// One history answer, if any.
    ///
    /// # Errors
    /// The writer stopped.
    pub fn try_history(&self) -> Result<Option<HistoryAnswer>, WriterError> {
        match self.history.try_recv() {
            Ok(answer) => Ok(Some(answer)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(WriterError::Disconnected),
        }
    }

    /// Consumes at most one retained terminal result without waiting.
    pub fn try_result(&self) -> Result<Option<SaveResult>, WriterError> {
        match self.results.try_recv() {
            Ok(result) => Ok(Some(result)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(WriterError::Disconnected),
        }
    }

    /// Closes the writer after all required acknowledgements were consumed.
    /// Never call while a dispatched checkpoint is still outstanding.
    pub fn finish(self) -> Result<(), WriterError> {
        let Self {
            requests,
            results,
            history,
            check,
            thread,
        } = self;
        drop(requests);
        drop(history);
        // Disconnecting results also unblocks publication on abnormal exit.
        drop(results);
        thread
            .join()
            .map_err(|_panic_payload| WriterError::Panicked)?;
        if check.is_some() {
            return Err(WriterError::Busy);
        }
        Ok(())
    }
}

fn submission_error(error: TrySendError<Request>) -> WriterError {
    match error {
        TrySendError::Full(_) => WriterError::Busy,
        TrySendError::Disconnected(_) => WriterError::Disconnected,
    }
}

/// The test-only slow-save fault: `CADENCE_FAULT_SLOW_SAVE="SEQ:MS"`.
#[cfg(feature = "test-faults")]
fn slow_save_fault() -> Option<(u64, std::time::Duration)> {
    let value = std::env::var("CADENCE_FAULT_SLOW_SAVE").ok()?;
    let (sequence, millis) = value.split_once(':')?;
    Some((
        sequence.parse().ok()?,
        std::time::Duration::from_millis(millis.parse().ok()?),
    ))
}

fn writer_loop(
    profile: Option<PathBuf>,
    learner_window: usize,
    (basis, queries, audit): (
        cadence_core::comparison::PracticeBasis,
        cadence_data::Queries,
        Vec<(&'static str, String)>,
    ),
    requests: Receiver<Request>,
    (results, answers): (SyncSender<SaveResult>, SyncSender<HistoryAnswer>),
    startup: SyncSender<Result<StoreBootstrap, StoreError>>,
) {
    let opened = ProgressStore::open(profile.as_deref()).and_then(|mut store| {
        // The first chosen layout adopts the history recorded before
        // layouts existed (#77).
        let next = store.bootstrap(1)?.next_session;
        if let Some(layout) = basis.layout {
            store.adopt_unspecified(layout, next)?;
        }
        // Score-affecting settings changes are recorded at the session they
        // first apply to (#79).
        store.audit_settings(next, &audit)?;
        let bootstrap = store
            .bootstrap_for(learner_window, basis)?
            .with_queries(&store, queries)?;
        Ok((store, bootstrap))
    });
    let mut store = match opened {
        Ok((store, bootstrap)) => {
            if startup.send(Ok(bootstrap)).is_err() {
                return;
            }
            store
        }
        Err(error) => {
            if startup.send(Err(error)).is_err() {
                return;
            }
            return;
        }
    };
    #[cfg(feature = "test-faults")]
    let slow = slow_save_fault();
    while let Ok(request) = requests.recv() {
        let checkpoint = match request {
            Request::Save(checkpoint) => *checkpoint,
            Request::OpenChecks(session, reply) => {
                if reply.send(store.begin_checks(session)).is_err() {
                    return;
                }
                continue;
            }
            Request::Retire(owner, reply) => {
                let result = store.retire(&owner);
                if reply.send((owner, result)).is_err() {
                    return;
                }
                continue;
            }
            Request::History(ticket, limit) => {
                let answer = store
                    .history_points(limit)
                    .map_err(|error| error.to_string());
                if answers.send((ticket, answer)).is_err() {
                    return;
                }
                continue;
            }
        };
        let key = checkpoint.key;
        #[cfg(feature = "test-faults")]
        if let Some((sequence, delay)) = slow
            && key.sequence.get() == sequence
        {
            thread::sleep(delay);
        }
        let outcome = store
            .apply_checkpoint(&checkpoint)
            .map(|_| ())
            .map_err(|e| e.to_string());
        // Blocking is permitted on this worker, never on the owner thread.
        // The complete key accompanies failures as well as successes.
        if results
            .send(SaveResult {
                key,
                result: outcome,
            })
            .is_err()
        {
            return;
        }
    }
}
