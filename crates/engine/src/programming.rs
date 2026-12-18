//! One non-cloning admission stream per live programming phase. A sealed
//! proposal is not a prompt. Late receipts cannot change the open exercise.
use crate::{Engine, Screen, invalid};
use cadence_core::chunks::code_pairs::Purpose;
use cadence_core::code::Language;
use cadence_core::retirement::{Command, Input, Request, Stream};
use cadence_core::{CoreError, SessionId, UtcDay};
use cadence_trainer::coaching::code::Agenda;
pub use cadence_trainer::coaching::code::{Activity, Finding};
use cadence_trainer::packs::bank::{PendingCheck, Proposal};
use cadence_trainer::{ExerciseKind, Phase, PlannedExercise};
use std::collections::VecDeque;

/// Writer facts, not display commands. Errors have the same owner as success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Receipt {
    /// Durable insert or an exact retry of this live request.
    Committed(Request),
    /// Storage refused this request or could not establish durability.
    Refused(Request),
}

/// Bounded programming screen facts. No not-yet-admitted prompt content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    /// Effective language.
    pub language: Language,
    /// Measurement before this session.
    pub finding: Option<Finding>,
    /// Actual activity, not an unfulfilled offer.
    pub activity: Activity,
    /// Exercises presented, including partial and repeat examples.
    pub shown: u64,
    /// Targeted exercises actually opened (not requests or retirements).
    pub targeted: u64,
}

struct Delivery {
    stream: Stream,
    queue: VecDeque<Proposal>,
    pending: Option<PendingCheck>,
    outgoing: Option<Request>,
    ready: Option<PlannedExercise>,
    displaced: Option<PlannedExercise>,
}

pub(super) struct Program {
    session: SessionId,
    day: UtcDay,
    pub(super) report: Report,
    delivery: Option<Delivery>,
}

impl Delivery {
    fn request_next(&mut self) -> Result<(), CoreError> {
        if self.pending.is_some() || self.ready.is_some() {
            return Ok(());
        }
        let Some(proposal) = self.queue.pop_front() else {
            return Ok(());
        };
        let Command::Retire(request) = self
            .stream
            .step(Input::Begin(proposal.selection().clone()))?
        else {
            return Err(invalid("check request not issued"));
        };
        self.pending = Some(
            proposal
                .bind(request.clone())
                .map_err(|_error| invalid("check binding failed"))?,
        );
        self.outgoing = Some(request);
        Ok(())
    }
    fn deliver(&mut self, receipt: Receipt) -> Result<bool, CoreError> {
        let input = match receipt {
            Receipt::Committed(request) => Input::Committed(request),
            Receipt::Refused(request) => Input::Refused(request),
        };
        match self.stream.step(input)? {
            Command::None => Ok(false),
            Command::Retire(_) => Err(invalid("receipt issued a new request")),
            Command::Unavailable => {
                self.pending = None;
                self.queue.clear();
                Ok(true)
            }
            Command::Admit(permit) => {
                let pending = self
                    .pending
                    .take()
                    .ok_or_else(|| invalid("admission without wait"))?;
                if self.ready.is_some() {
                    return Err(invalid("unconsumed programming admission"));
                }
                self.ready = Some(
                    pending
                        .exercise(permit)
                        .map_err(|_error| invalid("check release failed"))?,
                );
                Ok(false)
            }
        }
    }
}

impl Engine {
    /// Frozen seed from the validated plan, not a new random source.
    #[must_use]
    pub const fn plan_seed(&self) -> u64 {
        self.plan.record.seed
    }

    /// Bind one prepared programming agenda to an existing phase at startup.
    /// # Errors
    /// Reject a stale writer, wrong program, empty list or reserved repeat.
    pub fn with_programming(
        mut self,
        agenda: Agenda,
        language: Language,
        session: SessionId,
        day: UtcDay,
    ) -> Result<Self, CoreError> {
        if self.program.is_some() || self.storage.is_some() {
            return Err(invalid("programming already started"));
        }
        let phase = match language {
            Language::Rust => Phase::CodeRust,
            Language::Shell => Phase::CodeShell,
        };
        let part = self
            .plan
            .phases
            .iter_mut()
            .find(|p| p.phase == phase)
            .ok_or_else(|| invalid("programming phase missing"))?;
        if let Some(list) = agenda.repeatable {
            if list.is_empty() {
                return Err(invalid("empty programming agenda"));
            }
            for exercise in &list {
                Self::validate_exercise(exercise, phase)?;
                if !matches!(
                    exercise.kind,
                    ExerciseKind::Programming(_, _, Purpose::Drill(_) | Purpose::Contrast)
                ) {
                    return Err(invalid("invalid repeatable agenda"));
                }
            }
            part.exercises = list;
        }
        let delivery = if let Some((run, queue)) = agenda.checks {
            if run.session != session || queue.is_empty() || agenda.activity != Activity::Check {
                return Err(invalid("wrong programming run"));
            }
            Some(Delivery {
                stream: Stream::new(run),
                queue,
                pending: None,
                ready: None,
                outgoing: None,
                displaced: None,
            })
        } else {
            None
        };
        self.program = Some(Box::new(Program {
            session,
            day,
            report: Report {
                language,
                finding: agenda.finding,
                activity: agenda.activity,
                shown: 0,
                targeted: 0,
            },
            delivery,
        }));
        Ok(self)
    }

    pub(super) fn validate_program(&self, session: SessionId, day: i64) -> Result<(), CoreError> {
        if self
            .program
            .as_ref()
            .is_some_and(|p| p.session != session || p.day.days_since_epoch() != day)
        {
            return Err(invalid("stale programming agenda"));
        }
        Ok(())
    }

    pub(super) fn open_program(&mut self) -> Result<(), CoreError> {
        let Some(program) = self.program.as_mut() else {
            return Ok(());
        };
        let Some(phase) = self.plan.phases.get_mut(self.phase_index) else {
            return Err(invalid("missing phase"));
        };
        if !matches!(phase.phase, Phase::CodeRust | Phase::CodeShell) {
            return Ok(());
        }
        let slot = phase
            .exercises
            .get_mut(self.exercise_index)
            .ok_or_else(|| invalid("missing code slot"))?;
        if let Some(delivery) = &mut program.delivery {
            if let Some(exercise) = delivery.ready.take() {
                Self::validate_exercise(&exercise, phase.phase)?;
                if delivery.displaced.is_some() {
                    return Err(invalid("previous check still open"));
                }
                delivery.displaced = Some(std::mem::replace(slot, exercise));
            }
            delivery.request_next()?;
        }
        let increment = |n: u64| {
            n.checked_add(1)
                .ok_or_else(|| invalid("programming count overflow"))
        };
        program.report.shown = increment(program.report.shown)?;
        if matches!(
            slot.kind,
            ExerciseKind::Programming(
                _,
                _,
                Purpose::Drill(_) | Purpose::Baseline(_) | Purpose::FollowUp(_)
            )
        ) {
            program.report.targeted = increment(program.report.targeted)?;
        }
        Ok(())
    }

    /// Restore the displaced repeatable slot before advancing or wrapping.
    pub(super) fn close_program(&mut self) -> Result<(), CoreError> {
        if let Some(original) = self
            .program
            .as_mut()
            .and_then(|p| p.delivery.as_mut())
            .and_then(|d| d.displaced.take())
        {
            let slot = self
                .plan
                .phases
                .get_mut(self.phase_index)
                .and_then(|p| p.exercises.get_mut(self.exercise_index))
                .ok_or_else(|| invalid("missing reserved slot"))?;
            *slot = original;
        }
        Ok(())
    }

    pub(super) fn program_receipt(&mut self, receipt: Receipt) -> Result<(), CoreError> {
        // Expiry is reduced before the event: even a success arriving at the
        // exact deadline must leave the sealed prompt unopened.
        if self.screen != Screen::Practice || self.save.finishing || self.invalid {
            return Ok(());
        }
        if let Some(program) = &mut self.program
            && let Some(delivery) = &mut program.delivery
            && delivery.deliver(receipt)?
        {
            program.report.activity = Activity::Unavailable;
        }
        Ok(())
    }
    pub(super) fn program_effect(&mut self) -> Result<Option<Request>, CoreError> {
        let Some(program) = &mut self.program else {
            return Ok(None);
        };
        let Some(delivery) = &mut program.delivery else {
            return Ok(None);
        };
        if program.report.shown > 0
            && (self.screen != Screen::Practice || self.save.finishing || self.invalid)
        {
            if !matches!(delivery.stream.step(Input::Abort)?, Command::None) {
                return Err(invalid("unexpected check abort"));
            }
            program.delivery = None;
            return Ok(None);
        }
        Ok(delivery.outgoing.take())
    }
}
