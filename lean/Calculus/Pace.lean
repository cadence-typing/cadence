/-!
# Law VI: Adaptive Pace Hysteresis & Honest Comparability

Proves bounded pace updates (`+3%` raise ceiling, `-5%` lower floor, minimum `1` WPM),
accuracy-first gating (pace never raises below the accuracy threshold), hysteresis
stability in the middle band, and equivalence-relation comparability for `Basis`.
-/

namespace Calculus.Pace

structure PaceConfig where
  minAccBps : Nat
  raiseAccBps : Nat
  deriving Repr, DecidableEq

/-- Default pace policy: lower below 96.0%, steady 96.0%..98.0%, raise at >= 98.0%. -/
def defaultConfig : PaceConfig :=
  { minAccBps := 9600, raiseAccBps := 9800 }

def raiseDelta (targetWpm : Nat) : Nat :=
  max 1 ((targetWpm * 3) / 100)

def lowerDelta (targetWpm : Nat) : Nat :=
  max 1 ((targetWpm * 5) / 100)

/-- Compute the next target WPM given current target, observed WPM, and accuracy (bps). -/
def stepPace (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig) : Nat :=
  if targetWpm == 0 then
    max 1 observedWpm
  else if accBps < cfg.minAccBps then
    max 1 (targetWpm - lowerDelta targetWpm)
  else if cfg.raiseAccBps ≤ accBps && targetWpm ≤ observedWpm then
    targetWpm + raiseDelta targetWpm
  else
    targetWpm

/-- Comparable session basis (same activity domain and correction mode). -/
structure Basis where
  activity : Nat
  correctionMode : Nat
  deriving Repr, DecidableEq

def sameBasis (a b : Basis) : Prop := a = b

/-! ### Proofs for Law VI -/

theorem stepPace_pos (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig) :
    0 < stepPace targetWpm observedWpm accBps cfg := by
  unfold stepPace
  cases targetWpm with
  | zero => simp; omega
  | succ t =>
    simp only [Nat.succ_ne_zero, beq_iff_eq, ↓reduceIte]
    split
    · omega
    · split
      · unfold raiseDelta; omega
      · omega

/-- Accuracy-first gating: pace never raises when accuracy is below `raiseAccBps`. -/
theorem stepPace_accuracy_gated (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig)
    (ht : 0 < targetWpm) (hacc : accBps < cfg.raiseAccBps) :
    stepPace targetWpm observedWpm accBps cfg ≤ targetWpm := by
  have hne : (targetWpm == 0) = false := by
    cases targetWpm with
    | zero => omega
    | succ _ => rfl
  simp only [stepPace, hne, Bool.false_eq_true, ↓reduceIte]
  split
  · omega
  · have hnot : ¬ (cfg.raiseAccBps ≤ accBps) := by omega
    simp [hnot]

/-- Pace raise is strictly bounded by `targetWpm + max 1 (3% of targetWpm)`. -/
theorem stepPace_raise_bounded (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig)
    (ht : 0 < targetWpm) :
    stepPace targetWpm observedWpm accBps cfg ≤ targetWpm + raiseDelta targetWpm := by
  have hne : (targetWpm == 0) = false := by
    cases targetWpm with
    | zero => omega
    | succ _ => rfl
  simp only [stepPace, hne, Bool.false_eq_true, ↓reduceIte]
  split
  · omega
  · split <;> omega

/-- Pace lower is bounded by `targetWpm - max 1 (5% of targetWpm)`. -/
theorem stepPace_lower_bounded (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig)
    (ht : 0 < targetWpm) :
    targetWpm - lowerDelta targetWpm ≤ stepPace targetWpm observedWpm accBps cfg := by
  have hne : (targetWpm == 0) = false := by
    cases targetWpm with
    | zero => omega
    | succ _ => rfl
  simp only [stepPace, hne, Bool.false_eq_true, ↓reduceIte]
  split
  · omega
  · split <;> omega

/-- Inside the hysteresis band (`minAccBps ≤ accBps < raiseAccBps`), pace stays steady. -/
theorem stepPace_steady_band (targetWpm observedWpm accBps : Nat) (cfg : PaceConfig)
    (ht : 0 < targetWpm) (hlo : cfg.minAccBps ≤ accBps) (hhi : accBps < cfg.raiseAccBps) :
    stepPace targetWpm observedWpm accBps cfg = targetWpm := by
  have hne : (targetWpm == 0) = false := by
    cases targetWpm with
    | zero => omega
    | succ _ => rfl
  have hnotlo : ¬ accBps < cfg.minAccBps := by omega
  have hnothi : ¬ cfg.raiseAccBps ≤ accBps := by omega
  simp [stepPace, hne, hnotlo, hnothi]

/-- Comparability is an equivalence relation. -/
theorem sameBasis_refl (a : Basis) : sameBasis a a := rfl
theorem sameBasis_symm (a b : Basis) (h : sameBasis a b) : sameBasis b a := h.symm
theorem sameBasis_trans (a b c : Basis) (h1 : sameBasis a b) (h2 : sameBasis b c) :
    sameBasis a c := h1.trans h2

end Calculus.Pace
