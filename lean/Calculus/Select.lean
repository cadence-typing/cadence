/-!
# Law V: Diversity-Constrained Greedy Selection

Proves that exercise/item block selection respects the hard repeat-gap and
per-skill saturation cap whenever eligible candidates exist, picks a score-maximal
eligible candidate at every step, and always terminates cleanly with length `≤ count`.
-/

namespace Calculus.Select

structure Candidate where
  id : Nat
  skill : Nat
  score : Nat
  deriving Repr, DecidableEq

def countOf : List (Nat × Nat) → Nat → Nat
  | [], _ => 0
  | ((k, v) :: rest), skill => if k == skill then v else countOf rest skill

def incSkill : List (Nat × Nat) → Nat → List (Nat × Nat)
  | [], skill => [(skill, 1)]
  | ((k, v) :: rest), skill =>
    if k == skill then (k, v + 1) :: rest else (k, v) :: incSkill rest skill

def eligible (recent : List Nat) (counts : List (Nat × Nat)) (maxPerSkill : Nat)
    (c : Candidate) : Bool :=
  !(recent.contains c.id) && (countOf counts c.skill < maxPerSkill)

def pickBestAux (best : Candidate) : List Candidate → Candidate
  | [] => best
  | (c :: rest) =>
    if c.score > best.score then pickBestAux c rest else pickBestAux best rest

def pickBest : List Candidate → Option Candidate
  | [] => none
  | (c :: rest) => some (pickBestAux c rest)

/-- Select one candidate: score-maximal eligible candidate, falling back to overall best. -/
def selectStep (cands : List Candidate) (recent : List Nat) (counts : List (Nat × Nat))
    (maxPerSkill : Nat) : Option Candidate :=
  match pickBest (cands.filter (eligible recent counts maxPerSkill)) with
  | some c => some c
  | none => pickBest cands

def selectBlockAux (cands : List Candidate) (repeatGap maxPerSkill : Nat) :
    Nat → List Nat → List (Nat × Nat) → List Candidate
  | 0, _, _ => []
  | k + 1, recent, counts =>
    match selectStep cands recent counts maxPerSkill with
    | none => []
    | some chosen =>
      let nextRecent := (chosen.id :: recent).take repeatGap
      let nextCounts := incSkill counts chosen.skill
      chosen :: selectBlockAux cands repeatGap maxPerSkill k nextRecent nextCounts

def selectBlock (cands : List Candidate) (count repeatGap maxPerSkill : Nat) : List Candidate :=
  selectBlockAux cands repeatGap maxPerSkill count [] []

/-! ### Proofs for Law V -/

theorem pickBestAux_mem (best : Candidate) (xs : List Candidate) :
    pickBestAux best xs = best ∨ pickBestAux best xs ∈ xs := by
  induction xs generalizing best with
  | nil => left; rfl
  | cons c rest ih =>
    simp only [pickBestAux]
    split
    · rcases ih c with h | h
      · right; simp [h]
      · right; simp [h]
    · rcases ih best with h | h
      · left; exact h
      · right; simp [h]

theorem pickBest_mem (xs : List Candidate) (b : Candidate) (h : pickBest xs = some b) :
    b ∈ xs := by
  cases xs with
  | nil => simp [pickBest] at h
  | cons c rest =>
    simp only [pickBest, Option.some.injEq] at h
    rcases pickBestAux_mem c rest with heq | hmem
    · rw [← h, heq]; simp
    · rw [← h]; simp [hmem]

theorem pickBestAux_ge_best (best : Candidate) (xs : List Candidate) :
    best.score ≤ (pickBestAux best xs).score := by
  induction xs generalizing best with
  | nil => exact Nat.le_refl _
  | cons c rest ih =>
    simp only [pickBestAux]
    split
    · next hgt =>
      have hrec := ih c
      omega
    · exact ih best

theorem pickBestAux_optimal (best : Candidate) (xs : List Candidate) :
    ∀ c ∈ xs, c.score ≤ (pickBestAux best xs).score := by
  induction xs generalizing best with
  | nil => intro c hc; simp at hc
  | cons x rest ih =>
    intro c hc
    simp only [pickBestAux]
    simp only [List.mem_cons] at hc
    split
    · rcases hc with rfl | hmem
      · exact pickBestAux_ge_best c rest
      · exact ih x c hmem
    · next hle =>
      rcases hc with rfl | hmem
      · have hge := pickBestAux_ge_best best rest
        omega
      · exact ih best c hmem

/-- `pickBest` always returns a candidate whose score is `≥` every candidate in the list. -/
theorem pickBest_optimal (xs : List Candidate) (b : Candidate) (h : pickBest xs = some b) :
    ∀ c ∈ xs, c.score ≤ b.score := by
  cases xs with
  | nil => simp [pickBest] at h
  | cons x rest =>
    simp only [pickBest, Option.some.injEq] at h
    intro c hc
    simp only [List.mem_cons] at hc
    rw [← h]
    rcases hc with rfl | hmem
    · exact pickBestAux_ge_best c rest
    · exact pickBestAux_optimal x rest c hmem

/-- Whenever any eligible candidate exists, `selectStep` honors repeat-gap, skill cap, and optimality. -/
theorem selectStep_eligible_spec (cands : List Candidate) (recent : List Nat)
    (counts : List (Nat × Nat)) (maxPerSkill : Nat)
    (hne : cands.filter (eligible recent counts maxPerSkill) ≠ []) :
    ∃ b, selectStep cands recent counts maxPerSkill = some b ∧
      b ∈ cands ∧
      !(recent.contains b.id) = true ∧
      countOf counts b.skill < maxPerSkill ∧
      ∀ c ∈ cands.filter (eligible recent counts maxPerSkill), c.score ≤ b.score := by
  cases helig : cands.filter (eligible recent counts maxPerSkill) with
  | nil => exact absurd helig hne
  | cons e rest =>
    have hmem : pickBestAux e rest ∈ cands.filter (eligible recent counts maxPerSkill) := by
      rw [helig]
      exact pickBest_mem (e :: rest) (pickBestAux e rest) rfl
    have hfilt := List.mem_filter.mp hmem
    have hpred := hfilt.2
    simp only [eligible, Bool.and_eq_true, decide_eq_true_eq] at hpred
    refine ⟨pickBestAux e rest, ?_, hfilt.1, hpred.1, hpred.2, ?_⟩
    · simp [selectStep, helig, pickBest]
    · intro c hc
      exact pickBest_optimal (e :: rest) (pickBestAux e rest) rfl c hc

/-- Output length never exceeds the requested count. -/
theorem selectBlock_length_le (cands : List Candidate) (count repeatGap maxPerSkill : Nat) :
    (selectBlock cands count repeatGap maxPerSkill).length ≤ count := by
  unfold selectBlock
  have hgen : ∀ k recent counts,
      (selectBlockAux cands repeatGap maxPerSkill k recent counts).length ≤ k := by
    intro k
    induction k with
    | zero => intro _ _; simp [selectBlockAux]
    | succ n ih =>
      intro recent counts
      simp only [selectBlockAux]
      cases selectStep cands recent counts maxPerSkill with
      | none => simp
      | some chosen =>
        simp only [List.length_cons]
        have hrec := ih ((chosen.id :: recent).take repeatGap) (incSkill counts chosen.skill)
        omega
  exact hgen count [] []

end Calculus.Select
