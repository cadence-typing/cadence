/-!
# Law II: Unified Skill Lattice & Recency Posterior

Defines a single unified skill space (`chord`, `transition`, `lexeme`) covering
every typing activity (letters, Shift chords, punctuation, code operators, shell
syntax, numbers, numpad). Proves Beta posterior error monotonicity, recency
decay antitonicity, and a strictly positive cold-skill exploration floor so
unseen or newly imported skills are never starved.
-/

namespace Calculus.Skill

inductive SkillKind where
  | chord
  | transition
  | lexeme
  deriving Repr, DecidableEq, BEq

def priorAlpha : Nat := 1
def priorBeta : Nat := 19
def halfLifeSessions : Nat := 7
def coldThreshold : Nat := 12
def explorationScale : Nat := 400

/-- Beta(1, 19) posterior error weakness in basis points (`0..=10000`). -/
def errorPosteriorBps (attempts misses : Nat) : Nat :=
  let m := min misses attempts
  ((m + priorAlpha) * 10000) / (attempts + priorAlpha + priorBeta)

/-- Integer exponential recency decay with half-life `7` sessions. -/
def decayWeight (weight ageSessions : Nat) : Nat :=
  weight / (2 ^ (ageSessions / halfLifeSessions))

/-- Positive exploration bonus for cold / newly imported skills (`attempts < 12`). -/
def explorationBonus (attempts : Nat) : Nat :=
  if attempts < coldThreshold then
    ((coldThreshold - attempts) * explorationScale) / coldThreshold
  else
    0

/-- Unified skill priority score combining error posterior, latency excess, and exploration. -/
def priorityScore (attempts misses latencyExcessBps : Nat) : Nat :=
  errorPosteriorBps attempts misses + latencyExcessBps + explorationBonus attempts

/-! ### Proofs for Law II -/

theorem errorPosteriorBps_le_10000 (attempts misses : Nat) :
    errorPosteriorBps attempts misses ≤ 10000 := by
  unfold errorPosteriorBps priorAlpha priorBeta
  have hm : min misses attempts ≤ attempts := Nat.min_le_right misses attempts
  exact Nat.div_le_of_le_mul (by omega)

/-- Recording a clean attempt never increases posterior error weakness. -/
theorem errorPosteriorBps_antitone_clean (attempts misses : Nat) (h : misses ≤ attempts) :
    errorPosteriorBps (attempts + 1) misses ≤ errorPosteriorBps attempts misses := by
  unfold errorPosteriorBps priorAlpha priorBeta
  have h1 : min misses (attempts + 1) = misses := Nat.min_eq_left (by omega)
  have h2 : min misses attempts = misses := Nat.min_eq_left h
  rw [h1, h2]
  exact Nat.div_le_div_left (by omega) (by omega)

/-- Recording a miss never decreases posterior error weakness. -/
theorem errorPosteriorBps_monotone_miss (attempts misses : Nat) (h : misses ≤ attempts) :
    errorPosteriorBps attempts misses ≤ errorPosteriorBps (attempts + 1) (misses + 1) := by
  unfold errorPosteriorBps priorAlpha priorBeta
  have h1 : min (misses + 1) (attempts + 1) = misses + 1 := Nat.min_eq_left (by omega)
  have h2 : min misses attempts = misses := Nat.min_eq_left h
  rw [h1, h2]
  -- Cross-multiply: ((m+1)*10000)/(a+20) ≤ ((m+2)*10000)/(a+21)
  have hpos1 : 0 < attempts + 1 + 19 := by omega
  have hpos2 : 0 < attempts + 1 + 1 + 19 := by omega
  have hcross : (misses + 1) * 10000 * (attempts + 1 + 1 + 19) ≤
      (misses + 1 + 1) * 10000 * (attempts + 1 + 19) := by
    have hstep : (misses + 1) * (attempts + 21) ≤ (misses + 2) * (attempts + 20) := by
      have : (misses + 1) * (attempts + 21) = misses * attempts + 21 * misses + attempts + 21 := by
        simp [Nat.mul_add, Nat.add_mul]; omega
      have : (misses + 2) * (attempts + 20) = misses * attempts + 20 * misses + 2 * attempts + 40 := by
        simp [Nat.mul_add, Nat.add_mul]; omega
      omega
    have hmul := Nat.mul_le_mul_right 10000 hstep
    simpa [Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm] using hmul
  -- Use q ≤ b / d ↔ q * d ≤ b
  rw [Nat.le_div_iff_mul_le hpos2]
  have hdiv : ((misses + 1) * 10000) / (attempts + 1 + 19) * (attempts + 1 + 19) ≤
      (misses + 1) * 10000 := Nat.div_mul_le_self _ _
  have hmul1 : (((misses + 1) * 10000) / (attempts + 1 + 19)) * (attempts + 1 + 1 + 19) *
      (attempts + 1 + 19) ≤
      (misses + 1) * 10000 * (attempts + 1 + 1 + 19) := by
    have := Nat.mul_le_mul_right (attempts + 1 + 1 + 19) hdiv
    simpa [Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm] using this
  have hchain : (((misses + 1) * 10000) / (attempts + 1 + 19)) * (attempts + 1 + 1 + 19) *
      (attempts + 1 + 19) ≤
      ((misses + 1 + 1) * 10000) * (attempts + 1 + 19) :=
    Nat.le_trans hmul1 hcross
  exact Nat.le_of_mul_le_mul_right hchain hpos1

/-- Recency decay is antitone in session age: older evidence never weighs more. -/
theorem decayWeight_antitone (weight age₁ age₂ : Nat) (h : age₁ ≤ age₂) :
    decayWeight weight age₂ ≤ decayWeight weight age₁ := by
  unfold decayWeight
  have hq : age₁ / halfLifeSessions ≤ age₂ / halfLifeSessions := Nat.div_le_div_right h
  have hpow : 2 ^ (age₁ / halfLifeSessions) ≤ 2 ^ (age₂ / halfLifeSessions) :=
    Nat.pow_le_pow_right (by omega) hq
  have hpos : 0 < 2 ^ (age₁ / halfLifeSessions) := Nat.two_pow_pos _
  exact Nat.div_le_div_left hpow hpos

theorem decayWeight_le_self (weight age : Nat) :
    decayWeight weight age ≤ weight := by
  unfold decayWeight
  exact Nat.div_le_self weight _

theorem decayWeight_halves (weight : Nat) :
    decayWeight weight halfLifeSessions = weight / 2 := by
  simp [decayWeight, halfLifeSessions]

/-- Exploration floor: any skill under `coldThreshold` attempts gets strictly positive bonus. -/
theorem explorationBonus_pos_of_cold (attempts : Nat) (h : attempts < coldThreshold) :
    0 < explorationBonus attempts := by
  unfold explorationBonus coldThreshold explorationScale at *
  simp only [h, ↓reduceIte]
  omega

/-- Cold skills never starve to zero priority. -/
theorem priorityScore_pos_of_cold (attempts misses latencyExcessBps : Nat)
    (h : attempts < coldThreshold) :
    0 < priorityScore attempts misses latencyExcessBps := by
  unfold priorityScore
  have hbon := explorationBonus_pos_of_cold attempts h
  omega

end Calculus.Skill
