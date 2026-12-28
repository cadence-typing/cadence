/-!
# Law IV: Multi-Activity Fair Daily Scheduler

Combines:
1. **D'Hondt incremental apportionment** over feasible activity minimums: proves
   exact budget conservation (`∑ alloc = budget`), minimum preservation
   (`minSec ≤ alloc`), and **budget monotonicity (zero Alabama paradox)**:
   increasing daily budget by 1 second never decreases any activity's allocation.
2. **Multi-day cumulative deficit tracking**: proves exact deficit conservation
   across sessions and strict deficit gain whenever a positive-share activity is
   skipped, guaranteeing starvation-free coverage of all typing activities.
-/

namespace Calculus.Schedule

structure ActivitySpec where
  id : Nat
  weight : Nat
  minSec : Nat
  deriving Repr, DecidableEq

structure AllocSlot where
  id : Nat
  weight : Nat
  minSec : Nat
  alloc : Nat
  deriving Repr, DecidableEq

def sumMin (specs : List ActivitySpec) : Nat :=
  (specs.map (·.minSec)).sum

def sumAlloc (slots : List AllocSlot) : Nat :=
  (slots.map (·.alloc)).sum

/-- D'Hondt priority comparison: `a.weight / (a.extra + 1) > b.weight / (b.extra + 1)`. -/
def beats (a b : AllocSlot) : Bool :=
  let ea := (a.alloc - a.minSec) + 1
  let eb := (b.alloc - b.minSec) + 1
  a.weight * eb > b.weight * ea

def bestIdxAux : List AllocSlot → Nat → Nat → AllocSlot → Nat
  | [], _, bestIdx, _ => bestIdx
  | (s :: rest), curIdx, bestIdx, bestSlot =>
    if beats s bestSlot then
      bestIdxAux rest (curIdx + 1) curIdx s
    else
      bestIdxAux rest (curIdx + 1) bestIdx bestSlot

def bestIdx : List AllocSlot → Nat
  | [] => 0
  | (s :: rest) => bestIdxAux rest 1 0 s

def incAt : List AllocSlot → Nat → List AllocSlot
  | [], _ => []
  | (s :: rest), 0 => { s with alloc := s.alloc + 1 } :: rest
  | (s :: rest), n + 1 => s :: incAt rest n

def apportionStep (slots : List AllocSlot) : List AllocSlot :=
  incAt slots (bestIdx slots)

def apportionSteps : List AllocSlot → Nat → List AllocSlot
  | slots, 0 => slots
  | slots, k + 1 => apportionStep (apportionSteps slots k)

def initSlots (specs : List ActivitySpec) : List AllocSlot :=
  specs.map (fun s => { id := s.id, weight := s.weight, minSec := s.minSec, alloc := s.minSec })

/-- Fair, house-monotone apportionment of `budget` seconds across `specs`. -/
def apportion (specs : List ActivitySpec) (budget : Nat) : List AllocSlot :=
  apportionSteps (initSlots specs) (budget - sumMin specs)

/-- Pointwise non-decreasing allocation relation across two schedules. -/
def PointwiseLe : List AllocSlot → List AllocSlot → Prop
  | [], [] => True
  | (a :: as), (b :: bs) =>
    a.id = b.id ∧ a.minSec = b.minSec ∧ a.alloc ≤ b.alloc ∧ PointwiseLe as bs
  | _, _ => False

/-- Multi-day cumulative deficit row (`shareBps` sums to `10000`). -/
structure DeficitRow where
  id : Nat
  shareBps : Nat
  deficit : Int
  deriving Repr, DecidableEq

def updateDeficitRow (row : DeficitRow) (servedSec budgetSec : Nat) : DeficitRow :=
  { row with
    deficit := row.deficit + Int.ofNat (budgetSec * row.shareBps) - Int.ofNat (servedSec * 10000) }

def updateDeficits : List DeficitRow → List Nat → Nat → List DeficitRow
  | [], _, _ => []
  | (r :: rs), [], budget => updateDeficitRow r 0 budget :: updateDeficits rs [] budget
  | (r :: rs), (s :: ss), budget => updateDeficitRow r s budget :: updateDeficits rs ss budget

def sumDeficits : List DeficitRow → Int
  | [] => 0
  | (r :: rs) => r.deficit + sumDeficits rs

/-! ### Proofs for Law IV -/

theorem bestIdxAux_lt (xs : List AllocSlot) (curIdx bestIdx : Nat) (bestSlot : AllocSlot)
    (hbest : bestIdx < curIdx) :
    bestIdxAux xs curIdx bestIdx bestSlot < curIdx + xs.length := by
  induction xs generalizing curIdx bestIdx bestSlot with
  | nil => simp [bestIdxAux]; omega
  | cons x xs ih =>
    simp only [bestIdxAux]
    split
    · have h := ih (curIdx + 1) curIdx x (by omega)
      simp only [List.length_cons]
      omega
    · have h := ih (curIdx + 1) bestIdx bestSlot (by omega)
      simp only [List.length_cons]
      omega

theorem bestIdx_lt (xs : List AllocSlot) (hne : xs ≠ []) :
    bestIdx xs < xs.length := by
  cases xs with
  | nil => contradiction
  | cons x rest =>
    simpa [bestIdx, Nat.add_comm] using bestIdxAux_lt rest 1 0 x (by omega)

theorem incAt_length (xs : List AllocSlot) (idx : Nat) :
    (incAt xs idx).length = xs.length := by
  induction xs generalizing idx with
  | nil => simp [incAt]
  | cons x xs ih =>
    cases idx with
    | zero => simp [incAt]
    | succ n => simp [incAt, ih n]

theorem incAt_sum (xs : List AllocSlot) (idx : Nat) (hlt : idx < xs.length) :
    sumAlloc (incAt xs idx) = sumAlloc xs + 1 := by
  induction xs generalizing idx with
  | nil => simp at hlt
  | cons x xs ih =>
    cases idx with
    | zero =>
      simp [incAt, sumAlloc]
      omega
    | succ n =>
      have hlt' : n < xs.length := by simp at hlt; omega
      have hrec := ih n hlt'
      simp only [incAt, sumAlloc, List.map_cons, List.sum_cons] at hrec ⊢
      omega

theorem incAt_pointwiseLe (xs : List AllocSlot) (idx : Nat) :
    PointwiseLe xs (incAt xs idx) := by
  induction xs generalizing idx with
  | nil => trivial
  | cons x xs ih =>
    cases idx with
    | zero =>
      simp only [incAt, PointwiseLe, true_and]
      refine ⟨Nat.le_succ x.alloc, ?_⟩
      clear ih
      induction xs with
      | nil => trivial
      | cons y ys ihy => exact ⟨rfl, rfl, Nat.le_refl _, ihy⟩
    | succ n =>
      exact ⟨rfl, rfl, Nat.le_refl _, ih n⟩

theorem incAt_preserves_mins (xs : List AllocSlot) (idx : Nat)
    (h : ∀ s ∈ xs, s.minSec ≤ s.alloc) :
    ∀ s ∈ incAt xs idx, s.minSec ≤ s.alloc := by
  induction xs generalizing idx with
  | nil => intro s hs; simp [incAt] at hs
  | cons x xs ih =>
    cases idx with
    | zero =>
      intro s hs
      simp only [incAt, List.mem_cons] at hs
      rcases hs with rfl | hmem
      · have hx := h x (by simp)
        dsimp; omega
      · exact h s (by simp [hmem])
    | succ n =>
      intro s hs
      simp only [incAt, List.mem_cons] at hs
      rcases hs with rfl | hmem
      · exact h s (by simp)
      · exact ih n (fun y hy => h y (by simp [hy])) s hmem

theorem apportionSteps_length (slots : List AllocSlot) (k : Nat) :
    (apportionSteps slots k).length = slots.length := by
  induction k with
  | zero => rfl
  | succ n ih =>
    simp [apportionSteps, apportionStep, incAt_length, ih]

theorem apportionSteps_sum (slots : List AllocSlot) (k : Nat) (hne : slots ≠ []) :
    sumAlloc (apportionSteps slots k) = sumAlloc slots + k := by
  induction k with
  | zero => simp [apportionSteps]
  | succ n ih =>
    simp only [apportionSteps, apportionStep]
    have hlen : (apportionSteps slots n).length = slots.length := apportionSteps_length slots n
    have hne' : apportionSteps slots n ≠ [] := by
      intro hemp
      rw [hemp] at hlen
      cases slots with
      | nil => contradiction
      | cons _ _ => simp at hlen
    have hidx : bestIdx (apportionSteps slots n) < (apportionSteps slots n).length :=
      bestIdx_lt _ hne'
    rw [incAt_sum _ _ hidx, ih]
    omega

theorem initSlots_sum (specs : List ActivitySpec) :
    sumAlloc (initSlots specs) = sumMin specs := by
  induction specs with
  | nil => simp [initSlots, sumAlloc, sumMin]
  | cons x xs ih =>
    simp only [initSlots, sumAlloc, sumMin, List.map_cons, List.sum_cons] at ih ⊢
    omega

theorem initSlots_mins (specs : List ActivitySpec) :
    ∀ s ∈ initSlots specs, s.minSec ≤ s.alloc := by
  intro s hs
  simp only [initSlots, List.mem_map] at hs
  rcases hs with ⟨sp, _, rfl⟩
  exact Nat.le_refl _

/-- Exact budget conservation: allocated seconds always sum to `budget`. -/
theorem apportion_sum_exact (specs : List ActivitySpec) (budget : Nat)
    (hne : specs ≠ []) (hfeas : sumMin specs ≤ budget) :
    sumAlloc (apportion specs budget) = budget := by
  unfold apportion
  have hne' : initSlots specs ≠ [] := by
    cases specs with
    | nil => contradiction
    | cons _ _ => simp [initSlots]
  rw [apportionSteps_sum (initSlots specs) (budget - sumMin specs) hne', initSlots_sum]
  omega

/-- Minimum viable slice preservation: every activity receives at least `minSec`. -/
theorem apportion_keeps_minimums (specs : List ActivitySpec) (budget : Nat) :
    ∀ s ∈ apportion specs budget, s.minSec ≤ s.alloc := by
  unfold apportion
  have hgen : ∀ k, ∀ s ∈ apportionSteps (initSlots specs) k, s.minSec ≤ s.alloc := by
    intro k
    induction k with
    | zero => exact initSlots_mins specs
    | succ n ih => exact incAt_preserves_mins _ _ ih
  exact hgen (budget - sumMin specs)

/-- House monotonicity (Zero Alabama Paradox): +1 budget never lowers any activity's slice. -/
theorem apportion_monotone_budget (specs : List ActivitySpec) (budget : Nat)
    (hfeas : sumMin specs ≤ budget) :
    PointwiseLe (apportion specs budget) (apportion specs (budget + 1)) := by
  unfold apportion
  have hsub : budget + 1 - sumMin specs = (budget - sumMin specs) + 1 := by omega
  rw [hsub]
  simp only [apportionSteps, apportionStep]
  exact incAt_pointwiseLe _ _

theorem sumDeficits_update_aux (rows : List DeficitRow) (served : List Nat) (budget : Nat)
    (hlen : rows.length = served.length) :
    sumDeficits (updateDeficits rows served budget) =
      sumDeficits rows + Int.ofNat (budget * (rows.map (·.shareBps)).sum) -
      Int.ofNat (served.sum * 10000) := by
  induction rows generalizing served with
  | nil =>
    cases served with
    | nil => simp [updateDeficits, sumDeficits]
    | cons _ _ => simp at hlen
  | cons r rs ih =>
    cases served with
    | nil => simp at hlen
    | cons s ss =>
      simp only [List.length_cons] at hlen
      have hrec := ih ss (by omega)
      simp only [updateDeficits, updateDeficitRow, sumDeficits, List.map_cons, List.sum_cons,
        Nat.mul_add, Nat.add_mul] at hrec ⊢
      have h1 : Int.ofNat (budget * r.shareBps + budget * (rs.map (·.shareBps)).sum) =
          Int.ofNat (budget * r.shareBps) + Int.ofNat (budget * (rs.map (·.shareBps)).sum) :=
        Int.natCast_add _ _
      have h2 : Int.ofNat (s * 10000 + ss.sum * 10000) =
          Int.ofNat (s * 10000) + Int.ofNat (ss.sum * 10000) :=
        Int.natCast_add _ _
      rw [h1, h2]
      omega

/-- Exact multi-day deficit conservation when target shares sum to 10000 bps and served = budget. -/
theorem deficit_sum_conserved (rows : List DeficitRow) (served : List Nat) (budget : Nat)
    (hlen : rows.length = served.length)
    (hshares : (rows.map (·.shareBps)).sum = 10000)
    (hserved : served.sum = budget) :
    sumDeficits (updateDeficits rows served budget) = sumDeficits rows := by
  rw [sumDeficits_update_aux rows served budget hlen, hshares, hserved]
  omega

/-- Starvation-freedom: any skipped activity with positive share strictly increases its deficit. -/
theorem skipped_activity_gains_deficit (row : DeficitRow) (budget : Nat)
    (hbudget : 0 < budget) (hshare : 0 < row.shareBps) :
    row.deficit < (updateDeficitRow row 0 budget).deficit := by
  have hmul : 0 < budget * row.shareBps := Nat.mul_pos hbudget hshare
  have hpos : (0 : Int) < Int.ofNat (budget * row.shareBps) := by
    exact Int.ofNat_lt.mpr hmul
  simp only [updateDeficitRow, Nat.zero_mul]
  change row.deficit < row.deficit + Int.ofNat (budget * row.shareBps) - 0
  omega

end Calculus.Schedule
