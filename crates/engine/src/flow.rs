//! Session flow transitions that are not scoring (plan 0004): pausing for an
//! external reason, ending early into the review, and the interlude grace.
//! None of these forgive a mistake or change a measured figure.
use super::{DomainOutcome, Engine, PauseReason, Screen, Transition};
use cadence_core::progress::ProgressStatus;
use cadence_core::session::{
    SessionClock, SessionEvent, SessionState, SessionStatus, SessionStep, session_settle,
    session_step,
};
use cadence_core::{CoreError, MonoTick};

/// Keys arriving this soon after a phase-complete screen opens were already
/// in flight for the previous exercise (typically the Enter submitting the
/// last numpad entry). Comfortably above a fast typist's inter-key gap,
/// well below a deliberate read-then-continue.
const INTERLUDE_INPUT_GRACE_US: u64 = 700_000;

impl Engine {
    /// The only writer of `session_state`: asks the proved kernel table
    /// (`cadence_kernel::session::step`) and carries out its clock command
    /// and status consequence. An event the table refuses is a typed error,
    /// which the reducer reports as an invalid measurement.
    pub(super) fn transition(
        &mut self,
        at: Option<MonoTick>,
        event: SessionEvent,
    ) -> Result<(), CoreError> {
        let SessionStep::Move {
            next,
            clock,
            outcome,
        } = session_step(self.session_state, event)
        else {
            return Err(super::invalid("illegal session transition"));
        };
        match (clock, at) {
            (SessionClock::Stop, Some(at)) if self.timing.is_running() => self.timing.pause(at)?,
            (SessionClock::Stop, None) if self.timing.is_running() => {
                return Err(super::invalid("clock stop without a timestamp"));
            }
            (SessionClock::Resume, Some(at)) => self.timing.resume(at)?,
            (SessionClock::Resume, None) => {
                return Err(super::invalid("clock resume without a timestamp"));
            }
            (SessionClock::Stop | SessionClock::Keep, _) => {}
        }
        // The proved kernel folds the outcome into the status: completed
        // stays completed, so ending in the closing review keeps it (#49).
        let status = match self.status {
            ProgressStatus::Running => SessionStatus::Open,
            ProgressStatus::Completed => SessionStatus::Completed,
            ProgressStatus::Abandoned => SessionStatus::Abandoned,
        };
        self.status = match session_settle(status, outcome) {
            SessionStatus::Open => ProgressStatus::Running,
            SessionStatus::Completed => ProgressStatus::Completed,
            SessionStatus::Abandoned => ProgressStatus::Abandoned,
        };
        self.session_state = next;
        Ok(())
    }

    /// Pauses running practice for `reason`; an existing pause keeps its reason.
    pub(super) fn pause_for(&mut self, at: MonoTick, reason: PauseReason) -> Result<(), CoreError> {
        if reason == PauseReason::PasteRejected && self.screen == Screen::Practice {
            self.learning.break_timing();
        }
        // Focus loss or a paste during a stall takes over its reason, so
        // the late acknowledgement does not resume this pause (#51).
        if self.session_state == SessionState::Paused
            && self.pause_reason == Some(PauseReason::SavingSlow)
        {
            self.pause_reason = Some(reason);
            return Ok(());
        }
        if self.screen != Screen::Practice || self.session_state != SessionState::Running {
            return Ok(());
        }
        self.transition(Some(at), SessionEvent::Pause)?;
        self.pause_reason = Some(reason);
        if self.in_probe() {
            if reason == PauseReason::PasteRejected {
                self.probe_pasted = true;
            } else {
                self.probe_paused = true;
            }
        }
        self.mark_due();
        Ok(())
    }

    /// Resumes paused practice when it is safe to do so.
    pub(super) fn resume(&mut self, at: MonoTick) -> Result<(), CoreError> {
        if !self.invalid
            && self.viewport == super::ViewportState::Usable
            && !self.save.failed
            && self.pause_reason != Some(PauseReason::SavingSlow)
        {
            self.transition(Some(at), SessionEvent::Resume)?;
            self.pause_reason = None;
        }
        Ok(())
    }

    /// Ctrl-C: during practice or an interlude it ends the session into the
    /// review; elsewhere (start, review, failure, invalid) it exits.
    pub(super) fn interrupt(&mut self, at: MonoTick, t: &mut Transition) -> Result<(), CoreError> {
        let failed = self.save.failed;
        if !self.save.finishing
            && !self.invalid
            && !failed
            && matches!(self.screen, Screen::Practice | Screen::PhaseComplete { .. })
        {
            t.outcome = self.end_early(at)?;
            return Ok(());
        }
        self.request_exit(at, t)
    }

    /// Stops practice, keeps every recorded attempt (the open exercise is
    /// marked interrupted, as on quit) and opens the review. An unfinished
    /// plan is persisted as abandoned, never as completed.
    pub(super) fn end_early(&mut self, at: MonoTick) -> Result<DomainOutcome, CoreError> {
        let was_completed = self.status == ProgressStatus::Completed;
        let in_probe = self.in_probe();
        self.transition(Some(at), SessionEvent::EndEarly)?;
        if let Some(ledger) = self.ledger.as_mut() {
            ledger.mark_interrupted();
        }
        self.record_exercise()?;
        if in_probe {
            self.record_probe(false, true)?;
        }
        let outcome = if was_completed {
            DomainOutcome::SessionSummary
        } else {
            self.ended_early = true;
            DomainOutcome::SessionAbandoned
        };
        self.screen = Screen::Summary;
        self.pause_reason = None;
        self.interlude_opened = None;
        self.mark_due();
        Ok(outcome)
    }

    /// Whether the phase-complete screen has been visible long enough to
    /// accept a deliberate Enter/Esc.
    pub(super) fn interlude_settled(&self, at: MonoTick) -> Result<bool, CoreError> {
        Ok(match self.interlude_opened {
            Some(opened) => at.elapsed_since(opened)?.as_us() >= INTERLUDE_INPUT_GRACE_US,
            None => true,
        })
    }
}

/// A reason a learner can read; internal kinds stay in the typed error.
pub(super) fn describe(error: &CoreError) -> String {
    match error {
        CoreError::InvalidIdentity { reason, .. } => (*reason).to_string(),
        CoreError::ArithmeticOverflow { .. }
        | CoreError::InvalidSubtraction { .. }
        | CoreError::InvalidDenominator
        | CoreError::InvalidBasisPoints { .. }
        | CoreError::IdExhaustion { .. }
        | CoreError::CapacityExhausted { .. }
        | CoreError::BackwardTime { .. } => error.to_string(),
    }
}
