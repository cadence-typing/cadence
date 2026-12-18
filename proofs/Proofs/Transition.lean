import Proofs.Evidence
import Proofs.Focus
import Proofs.Pace

/-! Shared word and code evidence (#111). All time, role, target and scope
facts come from the adapter. In particular these theorems cannot establish
that the reported session sets, lower medians or check identities are real. -/

open Aeneas Aeneas.Std Result
open cadence_kernel transition

namespace Proofs.Transition

def observationPost (k : Insertion) (a : Anchor) (cap : U64) (r : Observation) : Prop :=
  match k.prior, k.previous with
  | .Open, .Correct =>
    if k.matched then
      match a with
      | .Edited => r = .Edited
      | .Break => r = .Break
      | .First m => ∃ i, r = .Gap i ∧
          Evidence.intervalPost m k.position true k.active_us k.segment cap i
    else r = .Miss
  | .Open, .Incorrect => r = .Miss
  | _, _ => r = .Ignore

theorem observe_exact (k : Insertion) (a : Anchor) (cap : U64) :
    observe k a cap ⦃ r => observationPost k a cap r ⦄ := by
  cases h : k.prior <;> cases g : k.previous <;>
    simp [observe, observationPost, h, g, evidence.pair_first_correct, WP.spec_ok]
  cases e : k.matched <;> simp [WP.spec_ok]
  cases a <;> simp [WP.spec_ok]
  rename_i m
  apply WP.spec_bind (Evidence.interval_reason_exact m k.position true k.active_us k.segment cap)
  intro i hi
  simp only [WP.spec_ok]
  exact ⟨i, rfl, hi⟩

theorem observe_total (k : Insertion) (a : Anchor) (cap : U64) :
    observe k a cap ⦃ _ => True ⦄ := by
  exact WP.spec_mono (observe_exact k a cap) (fun _ _ => trivial)

theorem eligible_exact (o : Origin) (s t : Scope) :
    eligible o s t ⦃ r => (r = true ↔ o = .Complete ∧ s.layout = t.layout ∧
      s.lane = t.lane ∧ s.track = t.track ∧ s.content = t.content ∧
      s.policy = t.policy ∧ s.role = t.role ∧ s.context = t.context) ⦄ := by
  cases o <;> simp [eligible, WP.spec_ok]
  repeat' split <;> simp_all [WP.spec_ok]

theorem eligible_total (o : Origin) (s t : Scope) :
    eligible o s t ⦃ _ => True ⦄ := by
  exact WP.spec_mono (eligible_exact o s t) (fun _ _ => trivial)

/-- The checked product cannot take its overflow branch, even for pooled peers. -/
theorem product_exact (x y : U32) :
    ∃ z : U64, product x y = ok z ∧ z.val = x.val * y.val := by
  unfold product
  simp only [lift, bind_ok]
  have m := U64.checked_mul_bv_spec (core.convert.num.FromU64U32.from x)
    (core.convert.num.FromU64U32.from y)
  have fx := core.convert.num.FromU64U32.from_val_eq x
  have fy := core.convert.num.FromU64U32.from_val_eq y
  cases e : U64.checked_mul (core.convert.num.FromU64U32.from x)
      (core.convert.num.FromU64U32.from y) with
  | none =>
    rw [e] at m
    simp only [fx, fy, Pace.u64_max] at m
    have hx : x.val ≤ 4294967295 := by scalar_tac
    have hy : y.val ≤ 4294967295 := by scalar_tac
    have := Nat.mul_le_mul hx hy
    omega
  | some z =>
    rw [e] at m
    simp only [fx, fy] at m
    exact ⟨z, rfl, m.2.1⟩

def supported (x f : Support) : Bool :=
  decide (x.count > 0#u32 ∧ x.count ≥ f.count ∧ x.sessions ≥ f.sessions)

theorem ready_eq (x f : Support) : ready x f = ok (supported x f) := by
  unfold ready supported
  split <;> simp_all
  split <;> simp_all

def countsOk (s : Support) : Bool :=
  decide (s.sessions ≤ s.count ∧ (s.sessions > 0#u32 ∨ s.count = 0#u32))

theorem support_eq (s : Support) : valid_support s = ok (countsOk s) := by
  unfold valid_support countsOk
  split <;> simp_all
  split <;> simp_all

def medianOk (s : Support) (m : Option U64) : Bool :=
  match m with
  | none => decide (s.count = 0#u32)
  | some g => decide (0#u64 < g ∧ 0#u32 < s.count)

theorem median_eq (s : Support) (m : Option U64) : valid_median s m = ok (medianOk s m) := by
  cases m <;> simp [valid_median, medianOk]
  split <;> simp_all

def sound (s : Sample) : Bool :=
  medianOk s.clean s.median_us && countsOk s.attempts && countsOk s.clean &&
    decide (s.clean.sessions ≤ s.attempts.sessions) && decide (s.misses ≤ s.attempts.count) &&
    decide (s.clean.count ≤ core.num.U32.saturating_sub s.attempts.count s.misses) &&
    decide (core.num.U32.saturating_sub s.attempts.sessions s.clean.sessions ≤
      core.num.U32.saturating_sub s.attempts.count s.clean.count)

theorem valid_eq (s : Sample) : valid s = ok (sound s) := by
  unfold valid sound
  simp only [median_eq, support_eq, bind_ok, lift]
  repeat' split <;> simp_all

/-- Exact, inclusive threshold in basis points, with no rounded percentages. -/
def reaches (n d t : Nat) : Bool := decide (0 < n ∧ t * d ≤ n * 10000)

theorem exceeds_eq (e : Excess) (t : U64) :
    exceeds e t = ok (reaches e.difference.val e.base.val t.val) := by
  unfold exceeds reaches
  simp only [Pace.worse_eq, Pace.worseN, bind_ok, Focus.basis_val]
  split
  · have h : 0 < e.difference.val := by scalar_tac
    simp [h]
  · have h : e.difference.val = 0 := by scalar_tac
    simp [h]

/-- Compare the entire output including the unrounded fraction used for ranking. -/
inductive Weakness where
  | invalid
  | quiet
  | errors (excess base : Nat)
  | timing (excess base : Nat)

def value : Signal → Weakness
  | .Invalid => .invalid
  | .None => .quiet
  | .Error e => .errors e.difference.val e.base.val
  | .Timing e => .timing e.difference.val e.base.val

def weakness (x p : Sample) (t : Policy) : Weakness :=
  let a := x.attempts.count.val
  let b := p.attempts.count.val
  let delta := x.misses.val * b - p.misses.val * a
  if !sound x || !sound p then .invalid
  else if !(supported x.attempts t.minimum && supported p.attempts t.minimum) then .quiet
  else if reaches delta (a * b) t.error_bp.val then .errors delta (a * b)
  else if supported x.clean t.minimum && supported p.clean t.minimum then
    match x.median_us, p.median_us with
    | some g, some h =>
      if reaches (g.val - h.val) h.val t.gap_bp.val then .timing (g.val - h.val) h.val
      else .quiet
    | _, _ => .quiet
  else .quiet

theorem signal_exact (x p : Sample) (t : Policy) :
    signal x p t ⦃ r => value r = weakness x p t ⦄ := by
  obtain ⟨l, hl, vl⟩ := product_exact x.misses p.attempts.count
  obtain ⟨r, hr, vr⟩ := product_exact p.misses x.attempts.count
  obtain ⟨d, hd, vd⟩ := product_exact x.attempts.count p.attempts.count
  unfold signal weakness
  simp only [valid_eq, ready_eq, hl, hr, hd, lift, bind_ok, exceeds_eq,
    Focus.sat_sub_val, vl, vr, vd]
  repeat' split <;> simp_all [WP.spec_ok, value, Focus.sat_sub_val]
  cases s : supported p.clean t.minimum <;> cases hx : x.median_us <;>
    cases hp : p.median_us <;> simp [WP.spec_ok]
  split <;> simp_all [WP.spec_ok, Focus.sat_sub_val]

theorem signal_total (x p : Sample) (t : Policy) :
    signal x p t ⦃ _ => True ⦄ := by
  exact WP.spec_mono (signal_exact x p t) (fun _ _ => trivial)

def precedes (a b : Target) : Bool :=
  if a.first ≠ b.first then decide (a.first < b.first)
  else if a.second ≠ b.second then decide (a.second < b.second)
  else decide (a.context < b.context)

theorem earlier_eq (a b : Target) : earlier a b = ok (precedes a b) := by
  by_cases h : a.first = b.first <;> by_cases g : a.second = b.second <;>
    simp [earlier, precedes, h, g]

def beats (a b : Excess) (k j : Target) : Bool :=
  let lhs := a.difference.val * b.base.val
  let rhs := b.difference.val * a.base.val
  decide (lhs > rhs) || (decide (lhs = rhs) && precedes k j)

def better (x : Signal) (k : Target) (y : Signal) (j : Target) : Bool :=
  match x, y with
  | .Error a, .Error b | .Timing a, .Timing b => beats a b k j
  | .Error _, _ => true
  | .Timing _, .None | .Timing _, .Invalid => true
  | _, _ => false

theorem prefer_exact (x : Signal) (k : Target) (y : Signal) (j : Target) :
    prefer x k y j ⦃ r => r = better x k y j ⦄ := by
  cases x <;> cases y <;>
    simp [prefer, better, beats, Pace.worse_eq, Pace.worseN, earlier_eq, WP.spec_ok]
  all_goals
    split
    · simp_all [WP.spec_ok]
    · split
      · simp_all [WP.spec_ok, Nat.ne_of_lt]
      · rename_i h g
        have eq := Nat.le_antisymm (Nat.le_of_not_gt h) (Nat.le_of_not_gt g)
        simp_all [WP.spec_ok]

theorem prefer_total (x : Signal) (k : Target) (y : Signal) (j : Target) :
    prefer x k y j ⦃ _ => True ⦄ := by
  exact WP.spec_mono (prefer_exact x k y j) (fun _ _ => trivial)

/-- A missing timing comparison is not a failure to get faster. -/
def resultOf (x y : Sample) (c : Checks) (f : Support) : Verdict :=
  if !sound x || !sound y then .Invalid
  else if c.matched && c.disjoint && decide (c.follow_up_day > c.drill_day) &&
      supported x.attempts f && supported y.attempts f then
    let before := x.misses.val * y.attempts.count.val
    let after := y.misses.val * x.attempts.count.val
    let speed := if supported x.clean f && supported y.clean f then
        match x.median_us, y.median_us with
        | some old, some recent => some (decide (recent < old ∧ after ≤ before))
        | _, _ => none
      else none
    .Compared (decide (after < before)) speed
  else .Unavailable

theorem verdict_exact (x y : Sample) (c : Checks) (f : Support) :
    verdict x y c f ⦃ r => r = resultOf x y c f ⦄ := by
  unfold verdict resultOf
  simp only [valid_eq, ready_eq, lift, bind_ok, Pace.worse_eq, Pace.worseN,
    core.convert.num.FromU64U32.from_val_eq]
  cases sx : sound x <;> simp [WP.spec_ok]
  cases sy : sound y <;> simp [WP.spec_ok]
  cases m : c.matched <;> simp [WP.spec_ok]
  cases d : c.disjoint <;> simp [WP.spec_ok]
  split <;> simp_all [WP.spec_ok]
  cases a : supported x.attempts f <;> simp [WP.spec_ok]
  cases b : supported y.attempts f <;> simp [WP.spec_ok]
  cases u : supported x.clean f <;> simp [WP.spec_ok]
  cases v : supported y.clean f <;> simp [WP.spec_ok]
  cases h : x.median_us <;> cases g : y.median_us <;> simp [WP.spec_ok]
  split <;> simp_all [WP.spec_ok]

theorem verdict_total (x y : Sample) (c : Checks) (f : Support) :
    verdict x y c f ⦃ _ => True ⦄ := by
  exact WP.spec_mono (verdict_exact x y c f) (fun _ _ => trivial)

end Proofs.Transition
