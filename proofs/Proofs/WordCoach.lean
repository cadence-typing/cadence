import Proofs.Transition

/-! Word planning (#113). The host supplies actual word offsets, disjoint
material and completed check counts, local days, prior use and the ordinary
planner's admission. These theorems do not infer those facts from text. -/

open Aeneas Aeneas.Std Result
open cadence_kernel word_coach

namespace Proofs.WordCoach

/-- Offsets are zero-based within one word; start wins for two units. -/
def contextOf (s l : U32) : Option Context :=
  if s = 0#u32 ∨ s > l then none
  else some {
    band := if l ≤ 3#u32 then .Short else if l ≤ 7#u32 then .Medium else .Long
    position := if s = 1#u32 then .Start else if s = l then .End else .Interior }

theorem context_exact (s l : U32) :
    word_coach.context s l ⦃ r => r = contextOf s l ⦄ := by
  unfold word_coach.context contextOf
  have hs : SHORT_LAST = 3#u32 := by simp [SHORT_LAST]
  have hm : MEDIUM_LAST = 7#u32 := by simp [MEDIUM_LAST]
  simp only [hs, hm]
  repeat' split <;> simp_all [WP.spec_ok]

theorem context_total (s l : U32) :
    word_coach.context s l ⦃ _ => True ⦄ := by
  exact WP.spec_mono (context_exact s l) (fun _ _ => trivial)

def enough (x : Check) (f : word_coach.Focus) (m : transition.Support) : Bool :=
  Transition.supported x.attempts m && match f with
    | .Accuracy => true
    | .Timing => Transition.supported x.clean m

theorem sufficient_eq (x : Check) (f : word_coach.Focus) (m : transition.Support) :
    sufficient x f m = ok (enough x f m) := by
  cases f <;> cases h : Transition.supported x.attempts m <;>
    simp [sufficient, Transition.ready_eq, enough, h]

/-- A later day is necessary for both follow-up and reporting completion. -/
def nextStage (f : word_coach.Focus) (x y : Check) (m : transition.Support)
    (drill : Option I64) (day : I64) : Stage :=
  if enough x f m then
    match drill with
    | none => .Drill
    | some d => if d < day then
        if enough y f m then .Finished else .FollowUp
      else .Wait
  else .Baseline

theorem stage_exact (f : word_coach.Focus) (x y : Check) (m : transition.Support)
    (drill : Option I64) (day : I64) :
    stage f x y m drill day ⦃ r => r = nextStage f x y m drill day ⦄ := by
  unfold stage nextStage
  simp only [sufficient_eq, bind_ok]
  cases h : enough x f m <;> simp [WP.spec_ok]
  cases drill <;> simp [WP.spec_ok]
  split <;> simp_all [WP.spec_ok]
  split <;> simp_all [WP.spec_ok]

theorem stage_total (f : word_coach.Focus) (x y : Check) (m : transition.Support)
    (drill : Option I64) (day : I64) :
    stage f x y m drill day ⦃ _ => True ⦄ := by
  exact WP.spec_mono (stage_exact f x y m drill day) (fun _ _ => trivial)

/-- No reserve, broad, adjacent, already checked/drilled or over-cap slot. -/
theorem slot_exact (s : Stage) (o : Offer) :
    slot s o ⦃ r => (r = true ↔
      (s = .Baseline ∨ s = .Drill ∨ s = .FollowUp) ∧ o.lane = .Target ∧
      o.due = false ∧ o.admissible = true ∧ o.matched = true ∧
      o.exposure = .Fresh ∧ o.adjacent = false ∧ o.owned < o.cap) ⦄ := by
  cases s <;> simp [slot, WP.spec_ok]
  all_goals
    cases h : o.lane <;> simp [WP.spec_ok]
    cases d : o.due <;> simp [WP.spec_ok]
    cases a : o.admissible <;> simp [WP.spec_ok]
    cases m : o.matched <;> simp [WP.spec_ok]
    cases e : o.exposure <;> simp [WP.spec_ok]
    cases g : o.adjacent <;> simp [WP.spec_ok]

theorem slot_total (s : Stage) (o : Offer) : slot s o ⦃ _ => True ⦄ := by
  exact WP.spec_mono (slot_exact s o) (fun _ _ => trivial)

end Proofs.WordCoach
