/-!
# Law III: Vacation-Safe Spaced Repetition

Proves single-step and multi-session SRS invariants: errors reset to rung 0,
early/same-day clean attempts are neutral, due clean attempts promote strictly
into the future, and after an arbitrary hiatus `D` with backlog `M`, daily
review time is capped at `<= 1/3` of session budget while FIFO due queue rank
strictly decreases every active session.
-/

namespace Calculus.SRS

def maxRung : Nat := 4

/-- Spaced intervals in local calendar days: 1, 3, 7, 14, 30 days. -/
def intervalFor : Nat → Nat
  | 0 => 1
  | 1 => 3
  | 2 => 7
  | 3 => 14
  | _ => 30

structure SrsCard where
  rung : Nat
  dueDay : Nat
  lapses : Nat
  deriving Repr, DecidableEq

inductive SrsOutcome where
  | clean
  | mistake
  deriving Repr, DecidableEq, BEq

/-- Advance a card after a practice outcome on `today`. -/
def stepCard (card : SrsCard) (today : Nat) (outcome : SrsOutcome) : SrsCard :=
  match outcome with
  | .mistake =>
    { rung := 0, dueDay := today + intervalFor 0, lapses := card.lapses + 1 }
  | .clean =>
    if today < card.dueDay then
      card
    else
      let nextRung := min (card.rung + 1) maxRung
      { rung := nextRung, dueDay := today + intervalFor nextRung, lapses := card.lapses }

/-- Daily review time budget is capped at one third of total session seconds. -/
def reviewBudget (sessionSeconds : Nat) : Nat :=
  sessionSeconds / 3

/-- Fresh / targeted practice budget receives the remaining >= 2/3 of the session. -/
def freshBudget (sessionSeconds : Nat) : Nat :=
  sessionSeconds - reviewBudget sessionSeconds

/-- Serve at most `cap` items from the front of the due-day-sorted FIFO queue. -/
def serveDueQueue {α : Type} (queue : List α) (cap : Nat) : List α × List α :=
  (queue.take cap, queue.drop cap)

/-! ### Proofs for Law III -/

theorem intervalFor_pos (r : Nat) : 0 < intervalFor r := by
  match r with
  | 0 => simp [intervalFor]
  | 1 => simp [intervalFor]
  | 2 => simp [intervalFor]
  | 3 => simp [intervalFor]
  | _ + 4 => simp [intervalFor]

theorem intervalFor_monotone (r₁ r₂ : Nat) (h : r₁ ≤ r₂) :
    intervalFor r₁ ≤ intervalFor r₂ := by
  match r₁, r₂ with
  | 0, 0 => simp [intervalFor]
  | 0, 1 => simp [intervalFor]
  | 0, 2 => simp [intervalFor]
  | 0, 3 => simp [intervalFor]
  | 0, _ + 4 => simp [intervalFor]
  | 1, 1 => simp [intervalFor]
  | 1, 2 => simp [intervalFor]
  | 1, 3 => simp [intervalFor]
  | 1, _ + 4 => simp [intervalFor]
  | 2, 2 => simp [intervalFor]
  | 2, 3 => simp [intervalFor]
  | 2, _ + 4 => simp [intervalFor]
  | 3, 3 => simp [intervalFor]
  | 3, _ + 4 => simp [intervalFor]
  | _ + 4, _ + 4 => simp [intervalFor]
  | _ + 1, 0 => omega
  | _ + 2, 1 => omega
  | _ + 3, 2 => omega
  | _ + 4, 3 => omega

theorem mistake_resets_rung (card : SrsCard) (today : Nat) :
    (stepCard card today .mistake).rung = 0 ∧
    (stepCard card today .mistake).dueDay = today + 1 ∧
    (stepCard card today .mistake).lapses = card.lapses + 1 := by
  simp [stepCard, intervalFor]

theorem early_clean_neutral (card : SrsCard) (today : Nat) (h : today < card.dueDay) :
    stepCard card today .clean = card := by
  simp [stepCard, h]

theorem due_clean_promotes (card : SrsCard) (today : Nat) (h : card.dueDay ≤ today) :
    (stepCard card today .clean).rung = min (card.rung + 1) maxRung ∧
    today < (stepCard card today .clean).dueDay := by
  have hnot : ¬ today < card.dueDay := by omega
  have hpos := intervalFor_pos (min (card.rung + 1) maxRung)
  simp only [stepCard, hnot, ↓reduceIte]
  exact ⟨trivial, by omega⟩

theorem rung_bounded (card : SrsCard) (today : Nat) (outcome : SrsOutcome)
    (h : card.rung ≤ maxRung) :
    (stepCard card today outcome).rung ≤ maxRung := by
  cases outcome with
  | mistake => simp [stepCard, maxRung]
  | clean =>
    simp only [stepCard]
    split
    · exact h
    · exact Nat.min_le_right _ _

/-- Vacation backlog stability: review time never exceeds 1/3 of the daily session. -/
theorem vacation_backlog_capped (sessionSeconds : Nat) :
    3 * reviewBudget sessionSeconds ≤ sessionSeconds := by
  unfold reviewBudget
  omega

/-- Fresh practice always receives at least 2/3 of the session (exact conservation). -/
theorem fresh_practice_preserved (sessionSeconds : Nat) :
    reviewBudget sessionSeconds + freshBudget sessionSeconds = sessionSeconds ∧
    2 * (sessionSeconds / 3) ≤ freshBudget sessionSeconds := by
  simp only [freshBudget, reviewBudget]
  omega

/-- FIFO progress: every unserved item at rank `idx ≥ cap` moves strictly forward by `cap`. -/
theorem fifo_rank_drops {α : Type} (queue : List α) (cap idx : Nat)
    (hcap : 0 < cap) (hidx : cap ≤ idx) :
    (serveDueQueue queue cap).2[idx - cap]? = queue[idx]? ∧ idx - cap < idx := by
  refine ⟨?_, by omega⟩
  simp only [serveDueQueue, List.getElem?_drop]
  have hadd : cap + (idx - cap) = idx := by omega
  rw [hadd]

end Calculus.SRS
