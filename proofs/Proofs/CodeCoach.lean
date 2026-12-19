import Proofs.Transition

/-! Code coaching (#115). Exact local decisions on the decoded snippet,
ordered prefix, seeded tickets and request identity supplied by the host.
The store, lookup table, seed stream, bank authorship and driver are not
proved by these theorems. -/

open Aeneas Aeneas.Std Result
open cadence_kernel code_coach

namespace Proofs.CodeCoach

theorem compatible_exact (o : transition.Origin) (s t : Cohort) :
    compatible o s t ⦃ r => (r = true ↔ o = .Complete ∧ s.scope.layout = t.scope.layout ∧
      s.scope.lane = t.scope.lane ∧ s.scope.track = t.scope.track ∧
      s.scope.content = t.scope.content ∧ s.scope.policy = t.scope.policy ∧
      s.scope.role = t.scope.role ∧ s.scope.context = t.scope.context ∧
      s.language = t.language ∧ s.mode = t.mode ∧ s.pack = t.pack ∧ s.bank = t.bank) ⦄ := by
  unfold compatible
  apply WP.spec_bind (Transition.eligible_exact o s.scope t.scope)
  intro b hb
  cases b
  · simp only [Bool.false_eq_true, false_iff] at hb
    simp only [Bool.false_eq_true, ↓reduceIte, WP.spec_ok, false_iff]
    exact fun ⟨a,b,c,d,e,f,g,h,_⟩ => hb ⟨a,b,c,d,e,f,g,h⟩
  · obtain ⟨a,b,c,d,e,f,g,h⟩ := hb.mp rfl
    simp [a,b,c,d,e,f,g,h]
    repeat' split <;> simp_all [WP.spec_ok]

theorem compatible_total (o : transition.Origin) (s t : Cohort) :
    compatible o s t ⦃ _ => True ⦄ := by
  exact WP.spec_mono (compatible_exact o s t) (fun _ _ => trivial)

/-- Adjacent positions in the same slice, including at the maximum offset. -/
theorem contains_pair_exact (xs : Slice U8) (i : Usize) (p : Pair) :
    contains_pair xs i p ⦃ r => (r = true ↔
      xs.val[i.val]? = some p.first ∧ xs.val[i.val + 1]? = some p.second) ⦄ := by
  unfold contains_pair
  simp only [core.slice.Slice.get, core.slice.index.Usize.get,
    Slice.getElem?_Usize_eq, lift, bind_ok]
  cases h : xs.val[i.val]? with
  | none => simp [WP.spec_ok]
  | some a =>
    have hi := List.getElem?_eq_some_iff.mp h
    have add := Usize.checked_add_bv_spec i 1#usize
    cases e : Usize.checked_add i 1#usize with
    | none =>
      rw [e] at add
      simp at add
      have hlen := Slice.len_val xs
      obtain ⟨lt, _⟩ := hi
      scalar_tac
    | some j =>
      rw [e] at add
      have hj : j.val = i.val + 1 := by scalar_tac
      simp only [hj]
      cases k : xs.val[i.val + 1]? <;> simp [WP.spec_ok]
      split <;> simp_all [WP.spec_ok]

theorem contains_pair_total (xs : Slice U8) (i : Usize) (p : Pair) :
    contains_pair xs i p ⦃ _ => True ⦄ := by
  exact WP.spec_mono (contains_pair_exact xs i p) (fun _ _ => trivial)

/-- Independent ordering: lowest ticket, then earliest stable index. -/
def winner (best : Option Draw) (c : Candidate) (bound : U32) : Option Draw :=
  match c.role with
  | .Practice =>
    if c.draw.index < bound ∧ c.matched = true ∧ c.repeated = false then
      match best with
      | none => some c.draw
      | some b => if b.ticket < c.draw.ticket ∨
          (b.ticket = c.draw.ticket ∧ b.index ≤ c.draw.index) then best else some c.draw
    else best
  | .Baseline | .FollowUp => best

theorem choose_exact (b : Option Draw) (c : Candidate) (n : U32) :
    choose b c n ⦃ r => r = winner b c n ⦄ := by
  unfold choose winner
  split
  · rename_i h
    cases c.role <;> simp [not_lt_of_ge h, WP.spec_ok]
  · rename_i h
    cases c.role <;> simp [lt_of_not_ge h, WP.spec_ok]
    cases c.matched <;> simp [WP.spec_ok]
    cases c.repeated <;> simp [WP.spec_ok]
    cases b <;> simp [WP.spec_ok]
    repeat' split <;> simp_all [WP.spec_ok]

theorem choose_total (b : Option Draw) (c : Candidate) (n : U32) :
    choose b c n ⦃ _ => True ⦄ := by
  exact WP.spec_mono (choose_exact b c n) (fun _ _ => trivial)

/-- Each step preserves the prefix bound, starting with the empty choice. -/
theorem choose_bounded (b : Option Draw) (c : Candidate) (n : U32)
    (prior : ∀ d, b = some d → d.index < n) :
    choose b c n ⦃ r => ∀ d, r = some d → d.index < n ⦄ := by
  apply WP.spec_mono (choose_exact b c n)
  intro r hr d hd
  rw [hr] at hd
  unfold winner at hd
  split at hd
  · split at hd
    · rename_i h
      cases b <;> simp_all
      split at hd <;> simp_all
    · exact prior d hd
  all_goals exact prior d hd

theorem check_slot_exact (s : CheckStage) (r : Role) (day : I64) (m used : Bool) :
    check_slot s r day m used ⦃ okSlot => (okSlot = true ↔ used = false ∧ m = true ∧
      match s with
      | .Practice => False
      | .Baseline => r = .Baseline
      | .FollowUp d => d < day ∧ r = .FollowUp) ⦄ := by
  cases used <;> cases m <;> simp [check_slot, WP.spec_ok]
  cases s <;> cases r <;> simp [WP.spec_ok]
  split <;> simp_all [WP.spec_ok]

theorem check_slot_total (s : CheckStage) (r : Role) (day : I64) (m used : Bool) :
    check_slot s r day m used ⦃ _ => True ⦄ := by
  exact WP.spec_mono (check_slot_exact s r day m used) (fun _ _ => trivial)

def identical (a b : Owner) : Bool := decide (a.profile = b.profile ∧ a.bank = b.bank ∧
  a.item = b.item ∧ a.session = b.session ∧ a.check = b.check ∧ a.generation = b.generation)

theorem same_eq (a b : Owner) : same a b = ok (identical a b) := by
  unfold same identical
  repeat' split <;> simp_all

def step (s : Allocation) (e : Event) : Allocation × Action :=
  match s, e with
  | _, .Abort => (.Closed, .None)
  | .New, .Request a => (.Waiting a, .Retire a)
  | .Waiting a, .Request b => if identical a b then (s, .Retire a) else (s, .None)
  | .Waiting a, .Committed b => if identical a b then (.Closed, .Reveal a) else (s, .None)
  | .Waiting a, .Refused b => if identical a b then (.Closed, .Unavailable) else (s, .None)
  | _, _ => (s, .None)

theorem allocation_step_exact (s : Allocation) (e : Event) :
    allocation_step s e ⦃ r => r = step s e ⦄ := by
  cases s <;> cases e <;> simp [allocation_step, step, same_eq, WP.spec_ok] <;>
    split <;> simp_all [WP.spec_ok]

theorem allocation_step_total (s : Allocation) (e : Event) :
    allocation_step s e ⦃ _ => True ⦄ := by
  exact WP.spec_mono (allocation_step_exact s e) (fun _ _ => trivial)

theorem reveal_iff_committed (s : Allocation) (e : Event) (a : Owner) :
    allocation_step s e ⦃ r => (r.2 = .Reveal a ↔ s = .Waiting a ∧ e = .Committed a) ∧
      (r.2 = .Reveal a → r.1 = .Closed) ⦄ := by
  apply WP.spec_mono (allocation_step_exact s e)
  intro r hr
  have hi (x y : Owner) : identical x y = true ↔ x = y := by
    cases x; cases y; simp [identical]
  rw [hr]
  cases s <;> cases e <;> simp [step, hi] <;> split <;> simp_all
  rename_i h
  exact fun hx hy => h (hx.trans hy.symm)

end Proofs.CodeCoach
