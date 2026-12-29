import Calculus
import Audit.Refinements

/-! The native practice laws imply the checks emitted from the Rust refinements.
This relates bounds, not the implementations of the Rust and Lean algorithms. -/

namespace Cadence
open Calculus

theorem accuracy_accepted (correct attempted : Nat) (h : correct ≤ attempted) :
    calculus_BasisPoints_check (Ledger.accuracyBps correct attempted) = true :=
  decide_eq_true (Ledger.accuracyBps_le_10000 correct attempted h)

theorem posterior_accepted (attempts misses : Nat) :
    calculus_BasisPoints_check (Skill.errorPosteriorBps attempts misses) = true :=
  decide_eq_true (Skill.errorPosteriorBps_le_10000 attempts misses)

theorem rung_preserved (card : SRS.SrsCard) (today : Nat) (outcome : SRS.SrsOutcome)
    (valid : calculus_SrsRung_check card.rung = true) :
    calculus_SrsRung_check (SRS.stepCard card today outcome).rung = true :=
  decide_eq_true (SRS.rung_bounded card today outcome (of_decide_eq_true valid))

theorem pace_accepted (target observed accuracy : Nat) (cfg : Pace.PaceConfig) :
    calculus_PaceTargetWpm_check (Pace.stepPace target observed accuracy cfg) = true :=
  decide_eq_true (Pace.stepPace_pos target observed accuracy cfg)

-- An accidentally permissive check must not satisfy the gate just by accepting all inputs.
theorem first_invalid_rejected :
    calculus_BasisPoints_check 10001 = false ∧
    calculus_SrsRung_check (SRS.maxRung + 1) = false ∧
    calculus_PaceTargetWpm_check 0 = false := by decide

end Cadence
