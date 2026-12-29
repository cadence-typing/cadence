//! Honest first-attempt typing ledger mirroring Lean Law I (`Calculus.Ledger`).
//!
//! Guarantees write-once first outcomes under `Insert`, `Backspace`, `DeleteWord`,
//! and `AutoIndent`, score-neutral multiline code auto-indentation, and emits
//! unified skill observations (`Chord`, `Transition`, `Lexeme`) for every activity.

use crate::calculus::SkillKind;
use serde::{Deserialize, Serialize};

/// Whether a target character is scored or structural auto-skipped indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Scored,
    Indent,
}

/// A single character slot in the target text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetToken {
    pub ch: char,
    pub kind: TokenKind,
}

/// Immutable first-attempt outcome for a scored token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Correct,
    Error,
}

/// Non-empty skill key validated by Sovel refinement (`!value.is_empty()`).
#[tauten::refined(!value.is_empty(), serde)]
#[tauten::persisted]
pub struct SkillKey(String);

/// Typing correction policy.
#[tauten::persisted]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CorrectionMode {
    /// Must match the current character before advancing (exact Lean `step` semantics).
    Required,
    /// Cursor advances even on a mistype, while still recording the immutable first error.
    Flow,
}

/// Pure ledger input event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerEvent {
    Insert(char),
    Backspace,
    DeleteWord,
    AutoIndent,
}

/// One motor observation emitted when a scored position is first attempted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillObservation {
    pub key: String,
    pub kind: SkillKind,
    pub correct: bool,
    pub iki_us: u64,
}

/// Visual span rendered by the TUI canvas for one target slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitSpan {
    Correct { expected: char },
    Wrong { expected: char, typed: char },
    Cursor { expected: char, has_error: bool },
    Pending { expected: char },
    AutoIndent { ch: char },
}

/// Completed exercise summary forming a commutative monoid under `combine`.
#[tauten::persisted]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExerciseSummary {
    pub scored: u64,
    pub attempted: u64,
    pub correct: u64,
    pub active_us: u64,
}

impl ExerciseSummary {
    #[must_use]
    pub const fn combine(self, other: Self) -> Self {
        Self {
            scored: self.scored.saturating_add(other.scored),
            attempted: self.attempted.saturating_add(other.attempted),
            correct: self.correct.saturating_add(other.correct),
            active_us: self.active_us.saturating_add(other.active_us),
        }
    }

    #[must_use]
    pub const fn accuracy_bps(self) -> u64 {
        accuracy_bps(self.correct, self.attempted)
    }

    #[must_use]
    pub const fn net_wpm_x10(self) -> u64 {
        net_wpm_x10(self.correct, self.active_us)
    }
}

/// Exact rational floor accuracy in basis points (`0..=10000`).
#[tauten::pure]
#[tauten::ensures(result <= 10_000)]
#[must_use]
pub const fn accuracy_bps(correct: u64, attempted: u64) -> u64 {
    if attempted == 0 {
        return 10_000;
    }
    let num = (correct as u128).saturating_mul(10_000);
    let q = num / (attempted as u128);
    if q > 10_000 { 10_000 } else { q as u64 }
}

/// Exact net WPM in tenths (`wpm * 10`), where 1 word = 5 units and 1 min = 60,000,000 us.
#[tauten::pure]
#[must_use]
pub const fn net_wpm_x10(correct_units: u64, active_us: u64) -> u64 {
    if active_us == 0 {
        return 0;
    }
    let num = (correct_units as u128).saturating_mul(120_000_000);
    let q = num / (active_us as u128);
    if q > u64::MAX as u128 {
        u64::MAX
    } else {
        q as u64
    }
}

/// Build target tokens, optionally marking leading structural indentation after `\n`
/// (and leading spaces on line 0) as `TokenKind::Indent` (score-neutral per Law I).
#[tauten::pure]
#[must_use]
pub fn build_tokens(text: &str, auto_indent: bool) -> Vec<TargetToken> {
    let mut tokens = Vec::with_capacity(text.len());
    let mut at_line_start = true;
    for ch in text.chars() {
        if auto_indent && at_line_start && (ch == ' ' || ch == '\t') {
            tokens.push(TargetToken {
                ch,
                kind: TokenKind::Indent,
            });
        } else {
            tokens.push(TargetToken {
                ch,
                kind: TokenKind::Scored,
            });
            at_line_start = ch == '\n';
        }
    }
    tokens
}

/// Advance cursor across consecutive `.Indent` tokens without touching outcomes.
#[tauten::pure]
#[tauten::requires(cursor <= target.len())]
#[tauten::ensures(result >= cursor && result <= target.len())]
#[must_use]
pub fn skip_indent(target: &[TargetToken], mut cursor: usize) -> usize {
    while let Some(tok) = target.get(cursor) {
        if tok.kind == TokenKind::Indent {
            cursor = cursor.saturating_add(1);
        } else {
            break;
        }
    }
    cursor
}

/// Walk backward to the start of the previous word (mirrors `Calculus.Ledger.prevWordCursor`).
#[tauten::pure]
#[tauten::requires(cursor <= target.len())]
#[tauten::ensures(result <= cursor)]
#[must_use]
pub fn prev_word_cursor(target: &[TargetToken], cursor: usize) -> usize {
    if cursor == 0 {
        return 0;
    }
    let mut c = cursor.saturating_sub(1);
    while c > 0 {
        let prev = c.saturating_sub(1);
        match target.get(prev) {
            Some(tok) if tok.ch == ' ' || tok.ch == '\n' => return c,
            Some(_) => c = prev,
            None => return c,
        }
    }
    0
}

/// Honest single-exercise typing ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    target: Vec<TargetToken>,
    cursor: usize,
    first_outcome: Vec<Option<Outcome>>,
    typed: Vec<Option<char>>,
    current_wrong: Option<char>,
    correction_mode: CorrectionMode,
    enter_to_submit: bool,
    submitted: bool,
    active_us: u64,
    last_event_us: Option<u64>,
    observations: Vec<SkillObservation>,
}

impl Ledger {
    /// Start a new exercise ledger from pre-built tokens.
    #[must_use]
    pub fn from_tokens(
        target: Vec<TargetToken>,
        correction_mode: CorrectionMode,
        enter_to_submit: bool,
    ) -> Self {
        let len = target.len();
        let cursor = skip_indent(&target, 0);
        Self {
            target,
            cursor,
            first_outcome: vec![None; len],
            typed: vec![None; len],
            current_wrong: None,
            correction_mode,
            enter_to_submit,
            submitted: false,
            active_us: 0,
            last_event_us: None,
            observations: Vec::new(),
        }
    }

    /// Start a new exercise ledger from text.
    #[must_use]
    pub fn new(
        text: &str,
        auto_indent: bool,
        correction_mode: CorrectionMode,
        enter_to_submit: bool,
    ) -> Self {
        Self::from_tokens(
            build_tokens(text, auto_indent),
            correction_mode,
            enter_to_submit,
        )
    }

    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    #[must_use]
    pub fn target(&self) -> &[TargetToken] {
        &self.target
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        if self.enter_to_submit {
            self.submitted
        } else {
            self.cursor >= self.target.len()
        }
    }

    #[must_use]
    pub fn ready_for_submit(&self) -> bool {
        self.enter_to_submit && self.cursor >= self.target.len() && !self.submitted
    }

    #[must_use]
    pub fn scored_units(&self) -> u64 {
        u64::try_from(
            self.target
                .iter()
                .filter(|t| t.kind == TokenKind::Scored)
                .count(),
        )
        .unwrap_or(u64::MAX)
    }

    #[must_use]
    pub fn first_attempted(&self) -> u64 {
        u64::try_from(self.first_outcome.iter().filter(|o| o.is_some()).count()).unwrap_or(u64::MAX)
    }

    #[must_use]
    pub fn first_correct(&self) -> u64 {
        u64::try_from(
            self.first_outcome
                .iter()
                .filter(|o| **o == Some(Outcome::Correct))
                .count(),
        )
        .unwrap_or(u64::MAX)
    }

    #[must_use]
    pub fn active_us(&self) -> u64 {
        self.active_us
    }

    /// Add elapsed active microseconds (ordinary hesitation counts; pauses stop calling this).
    pub fn add_active_us(&mut self, delta_us: u64) {
        self.active_us = self.active_us.saturating_add(delta_us);
    }

    #[must_use]
    pub fn summary(&self) -> ExerciseSummary {
        ExerciseSummary {
            scored: self.scored_units(),
            attempted: self.first_attempted(),
            correct: self.first_correct(),
            active_us: self.active_us,
        }
    }

    /// Observations collected on first-attempt scored slots (chords & transitions).
    #[must_use]
    pub fn observations(&self) -> &[SkillObservation] {
        &self.observations
    }

    /// Extract words/lexemes with whether each was typed cleanly on first attempt.
    #[must_use]
    pub fn lexeme_outcomes(&self) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        let mut word = String::new();
        let mut clean = true;
        let mut attempted_any = false;
        for (i, tok) in self.target.iter().enumerate() {
            if tok.kind == TokenKind::Indent || tok.ch.is_whitespace() {
                if word.len() >= 2 && attempted_any {
                    out.push((word.clone(), clean));
                }
                word.clear();
                clean = true;
                attempted_any = false;
            } else {
                word.push(tok.ch);
                match self.first_outcome.get(i).copied().flatten() {
                    Some(Outcome::Correct) => attempted_any = true,
                    Some(Outcome::Error) => {
                        attempted_any = true;
                        clean = false;
                    }
                    None => {}
                }
            }
        }
        if word.len() >= 2 && attempted_any {
            out.push((word, clean));
        }
        out
    }

    /// Submit a completed Enter-submitted (Numpad) exercise.
    pub fn submit(&mut self) -> bool {
        if self.ready_for_submit() {
            self.submitted = true;
            true
        } else {
            false
        }
    }

    /// Apply a pure ledger event at the current cumulative `active_us`.
    pub fn step(&mut self, event: LedgerEvent) {
        let iki_us = self
            .last_event_us
            .map_or(0, |prev| self.active_us.saturating_sub(prev));
        match event {
            LedgerEvent::Insert(ch) => {
                let Some(&tok) = self.target.get(self.cursor) else {
                    return;
                };
                if tok.kind == TokenKind::Indent {
                    self.cursor = skip_indent(&self.target, self.cursor);
                    return;
                }
                let matched = tok.ch == ch;
                let outcome = if matched {
                    Outcome::Correct
                } else {
                    Outcome::Error
                };
                // Write-once first outcome (Law I).
                let is_first = self
                    .first_outcome
                    .get(self.cursor)
                    .is_some_and(Option::is_none);
                if is_first {
                    if let Some(slot) = self.first_outcome.get_mut(self.cursor) {
                        *slot = Some(outcome);
                    }
                    self.record_observations(self.cursor, tok.ch, matched, iki_us);
                }
                self.last_event_us = Some(self.active_us);

                if matched {
                    if let Some(t) = self.typed.get_mut(self.cursor) {
                        *t = Some(ch);
                    }
                    self.current_wrong = None;
                    let c1 = self.cursor.saturating_add(1);
                    self.cursor = if tok.ch == '\n' {
                        skip_indent(&self.target, c1)
                    } else {
                        c1
                    };
                } else {
                    match self.correction_mode {
                        CorrectionMode::Required => {
                            self.current_wrong = Some(ch);
                        }
                        CorrectionMode::Flow => {
                            if let Some(t) = self.typed.get_mut(self.cursor) {
                                *t = Some(ch);
                            }
                            self.current_wrong = None;
                            let c1 = self.cursor.saturating_add(1);
                            self.cursor = if tok.ch == '\n' {
                                skip_indent(&self.target, c1)
                            } else {
                                c1
                            };
                        }
                    }
                }
            }
            LedgerEvent::Backspace => {
                self.current_wrong = None;
                self.cursor = self.cursor.saturating_sub(1);
                if let Some(t) = self.typed.get_mut(self.cursor) {
                    *t = None;
                }
            }
            LedgerEvent::DeleteWord => {
                self.current_wrong = None;
                let next = prev_word_cursor(&self.target, self.cursor);
                for slot in self.typed.get_mut(next..self.cursor).into_iter().flatten() {
                    *slot = None;
                }
                self.cursor = next;
            }
            LedgerEvent::AutoIndent => {
                self.cursor = skip_indent(&self.target, self.cursor);
            }
        }
    }

    fn record_observations(&mut self, idx: usize, ch: char, correct: bool, iki_us: u64) {
        if !ch.is_whitespace() {
            self.observations.push(SkillObservation {
                key: ch.to_string(),
                kind: SkillKind::Chord,
                correct,
                iki_us,
            });
        }
        if idx > 0
            && let Some(prev) = self.target.get(idx.saturating_sub(1))
            && prev.kind == TokenKind::Scored
            && !prev.ch.is_whitespace()
            && !ch.is_whitespace()
        {
            let mut bigram = String::with_capacity(2);
            bigram.push(prev.ch);
            bigram.push(ch);
            self.observations.push(SkillObservation {
                key: bigram,
                kind: SkillKind::Transition,
                correct,
                iki_us,
            });
        }
    }

    /// Build visual spans for the TUI canvas.
    #[must_use]
    pub fn spans(&self) -> Vec<UnitSpan> {
        let mut out = Vec::with_capacity(self.target.len());
        for (i, tok) in self.target.iter().enumerate() {
            if tok.kind == TokenKind::Indent {
                out.push(UnitSpan::AutoIndent { ch: tok.ch });
            } else if i == self.cursor {
                if let Some(wrong_ch) = self.current_wrong {
                    out.push(UnitSpan::Wrong {
                        expected: tok.ch,
                        typed: wrong_ch,
                    });
                } else {
                    out.push(UnitSpan::Cursor {
                        expected: tok.ch,
                        has_error: self.first_outcome.get(i).copied().flatten()
                            == Some(Outcome::Error),
                    });
                }
            } else if i < self.cursor {
                match self.typed.get(i).copied().flatten() {
                    Some(t) if t != tok.ch => out.push(UnitSpan::Wrong {
                        expected: tok.ch,
                        typed: t,
                    }),
                    _ => out.push(UnitSpan::Correct { expected: tok.ch }),
                }
            } else {
                out.push(UnitSpan::Pending { expected: tok.ch });
            }
        }
        out
    }
}

/// Observable projection of [`Ledger`] used for `tauten::machine::Machine` conformance checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerModelState {
    pub cursor: usize,
    pub scored: u64,
    pub attempted: u64,
    pub correct: u64,
    pub first_outcomes: Vec<Option<Outcome>>,
}

/// Pure Law I ledger state machine verified by `#[derive(tauten::Conform)]`.
#[derive(Debug, Clone, Copy, tauten::Conform)]
pub struct LedgerMachine;

impl tauten::machine::Machine for LedgerMachine {
    type State = (Ledger, LedgerModelState);
    type Event = LedgerEvent;
    type Command = usize;

    fn step(state: &Self::State, event: Self::Event) -> (Self::State, Vec<Self::Command>) {
        let mut next = state.0.clone();
        let before = next.observations().len();
        next.step(event);
        let emitted = next.observations().len().saturating_sub(before);
        let proj = LedgerModelState {
            cursor: next.cursor(),
            scored: next.scored_units(),
            attempted: next.first_attempted(),
            correct: next.first_correct(),
            first_outcomes: next.first_outcome.clone(),
        };
        ((next, proj), vec![emitted])
    }

    fn invariant(state: &Self::State) -> bool {
        let (ref ledger, ref proj) = *state;
        proj.cursor <= ledger.target().len()
            && proj.correct <= proj.attempted
            && proj.attempted <= proj.scored
            && accuracy_bps(proj.correct, proj.attempted) <= 10_000
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauten::machine::{Conform, WorldDriver};

    struct LedgerWorldDriver {
        ledger: Ledger,
        world_emitted: Vec<usize>,
    }

    impl LedgerWorldDriver {
        fn new(ledger: Ledger) -> Self {
            Self {
                ledger,
                world_emitted: Vec::new(),
            }
        }
    }

    impl WorldDriver<LedgerMachine> for LedgerWorldDriver {
        fn state(&self) -> (Ledger, LedgerModelState) {
            let proj = LedgerModelState {
                cursor: self.ledger.cursor(),
                scored: self.ledger.scored_units(),
                attempted: self.ledger.first_attempted(),
                correct: self.ledger.first_correct(),
                first_outcomes: self.ledger.first_outcome.clone(),
            };
            (self.ledger.clone(), proj)
        }

        fn handle(&mut self, event: LedgerEvent) -> Result<(), String> {
            let before = self.ledger.observations().len();
            self.ledger.step(event);
            let emitted = self.ledger.observations().len().saturating_sub(before);
            self.world_emitted.push(emitted);
            Ok(())
        }

        fn drain_world_log(&mut self) -> Vec<usize> {
            std::mem::take(&mut self.world_emitted)
        }
    }

    #[test]
    fn ledger_machine_conformance_and_skill_key_refinement() {
        assert!(SkillKey::try_new(String::new()).is_none());
        let key = SkillKey::try_new("->".to_string()).unwrap();
        assert_eq!(key.get(), "->");
        assert_eq!(SkillKey::PREDICATE_LEAN, "(! (value.length = 0))");

        let init_ledger = Ledger::new("fn a\n  x", true, CorrectionMode::Required, false);
        let init_proj = LedgerModelState {
            cursor: init_ledger.cursor(),
            scored: init_ledger.scored_units(),
            attempted: init_ledger.first_attempted(),
            correct: init_ledger.first_correct(),
            first_outcomes: init_ledger.first_outcome.clone(),
        };
        let events = [
            LedgerEvent::Insert('f'),
            LedgerEvent::Insert('z'), // miss on 'n'
            LedgerEvent::Insert('n'), // fix
            LedgerEvent::Insert(' '),
            LedgerEvent::Insert('a'),
            LedgerEvent::DeleteWord,
            LedgerEvent::Insert('a'),
            LedgerEvent::Insert('\n'),
            LedgerEvent::Insert('x'),
        ];

        let mut driver = LedgerWorldDriver::new(init_ledger.clone());
        let final_state =
            LedgerMachine::verify_conformance((init_ledger, init_proj), &mut driver, &events)
                .unwrap();
        assert_eq!(final_state.1.scored, 6);
        assert_eq!(final_state.1.attempted, 6);
        assert_eq!(final_state.1.correct, 5);
    }
}
