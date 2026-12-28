/-!
# Law I: Honest Measurement Algebra

Proves that first-attempt typing outcomes are write-once immutable under all
editing actions (`insert`, `backspace`, `deleteWord`, `autoIndent`), that
auto-skipped structural indentation in multiline code is strictly score-neutral,
that neither errors nor idle time can game WPM or accuracy, and that completed
exercise summaries form a commutative monoid preserving count bounds.
-/

namespace Calculus.Ledger

inductive TokenKind where
  | scored
  | indent
  deriving Repr, DecidableEq, BEq

structure TargetToken where
  ch : Char
  kind : TokenKind
  deriving Repr, DecidableEq, BEq

inductive Outcome where
  | correct
  | error
  deriving Repr, DecidableEq, BEq

inductive LedgerEvent where
  | insert (ch : Char)
  | backspace
  | deleteWord
  | autoIndent
  deriving Repr, DecidableEq

structure LedgerState where
  target : List TargetToken
  cursor : Nat
  firstOutcome : List (Option Outcome)
  activeUs : Nat
  deriving Repr, DecidableEq

/-- Write-once update at position `idx`: never overwrites an existing `some o`. -/
def setFirst : List (Option Outcome) → Nat → Outcome → List (Option Outcome)
  | [], _, _ => []
  | (none :: xs), 0, o => some o :: xs
  | (some prev :: xs), 0, _ => some prev :: xs
  | (x :: xs), n + 1, o => x :: setFirst xs n o

/-- Advance `cursor` across consecutive `.indent` tokens without recording outcomes. -/
def skipIndentAux (target : List TargetToken) : Nat → Nat → Nat
  | c, 0 => c
  | c, fuel + 1 =>
    match target[c]? with
    | some tok =>
      if tok.kind == .indent then skipIndentAux target (c + 1) fuel else c
    | none => c

def skipIndent (target : List TargetToken) (c : Nat) : Nat :=
  skipIndentAux target c target.length

/-- Walk backward to the start of the previous word (bounded by `cursor`). -/
def prevWordCursorAux (target : List TargetToken) : Nat → Nat → Nat
  | 0, _ => 0
  | _, 0 => 0
  | c + 1, fuel + 1 =>
    match target[c]? with
    | some tok =>
      if tok.ch == ' ' || tok.ch == '\n' then c + 1
      else prevWordCursorAux target c fuel
    | none => c

def prevWordCursor (target : List TargetToken) (c : Nat) : Nat :=
  if c == 0 then 0
  else
    let c1 := c - 1
    prevWordCursorAux target c1 c1

def init (target : List TargetToken) : LedgerState :=
  { target := target
    cursor := skipIndent target 0
    firstOutcome := List.replicate target.length none
    activeUs := 0 }

/-- Pure state transition for a single key/edit event. -/
def step (s : LedgerState) (ev : LedgerEvent) : LedgerState :=
  match ev with
  | .insert ch =>
    match s.target[s.cursor]? with
    | none => s
    | some tok =>
      match tok.kind with
      | .indent =>
        -- Never score an indent slot; advance to the next scored token.
        { s with cursor := skipIndent s.target s.cursor }
      | .scored =>
        let outcome := if tok.ch == ch then Outcome.correct else Outcome.error
        let nextOutcomes := setFirst s.firstOutcome s.cursor outcome
        let nextCursor :=
          if tok.ch == ch then
            let c1 := s.cursor + 1
            if tok.ch == '\n' then skipIndent s.target c1 else c1
          else
            s.cursor
        { s with cursor := nextCursor, firstOutcome := nextOutcomes }
  | .backspace =>
    { s with cursor := s.cursor - 1 }
  | .deleteWord =>
    { s with cursor := prevWordCursor s.target s.cursor }
  | .autoIndent =>
    { s with cursor := skipIndent s.target s.cursor }

def runEvents (s : LedgerState) (evs : List LedgerEvent) : LedgerState :=
  evs.foldl step s

def scoredUnits (target : List TargetToken) : Nat :=
  (target.filter (fun t => t.kind == .scored)).length

def firstAttempted (outcomes : List (Option Outcome)) : Nat :=
  (outcomes.filter (fun o => o.isSome)).length

def firstCorrect (outcomes : List (Option Outcome)) : Nat :=
  (outcomes.filter (fun o => o == some .correct)).length

/-- Exact rational floor accuracy in basis points (`0..=10000`). -/
def accuracyBps (correct attempted : Nat) : Nat :=
  if attempted == 0 then 10000 else (correct * 10000) / attempted

/-- Net WPM in tenths (`wpm * 10`), where 1 word = 5 units and 1 min = 60,000,000 us. -/
def netWpmX10 (correctUnits activeUs : Nat) : Nat :=
  if activeUs == 0 then 0 else (correctUnits * 120000000) / activeUs

/-- Completed exercise summary forming a commutative monoid under `combine`. -/
structure ExerciseSummary where
  scored : Nat
  attempted : Nat
  correct : Nat
  activeUs : Nat
  deriving Repr, DecidableEq

def ExerciseSummary.empty : ExerciseSummary :=
  { scored := 0, attempted := 0, correct := 0, activeUs := 0 }

def ExerciseSummary.combine (a b : ExerciseSummary) : ExerciseSummary :=
  { scored := a.scored + b.scored
    attempted := a.attempted + b.attempted
    correct := a.correct + b.correct
    activeUs := a.activeUs + b.activeUs }

def ExerciseSummary.Valid (s : ExerciseSummary) : Prop :=
  s.correct ≤ s.attempted ∧ s.attempted ≤ s.scored

/-! ### Proofs for Law I -/

theorem setFirst_length (xs : List (Option Outcome)) (idx : Nat) (o : Outcome) :
    (setFirst xs idx o).length = xs.length := by
  induction xs generalizing idx with
  | nil => simp [setFirst]
  | cons x xs ih =>
    cases idx with
    | zero =>
      cases x <;> simp [setFirst]
    | succ n =>
      simp [setFirst, ih n]

/-- Write-once immutability: once a slot holds `some o`, `setFirst` never alters it. -/
theorem setFirst_write_once (xs : List (Option Outcome)) (idx i : Nat) (o prev : Outcome)
    (h : xs[i]? = some (some prev)) :
    (setFirst xs idx o)[i]? = some (some prev) := by
  induction xs generalizing idx i with
  | nil => simp at h
  | cons x xs ih =>
    cases idx with
    | zero =>
      cases x with
      | none =>
        cases i with
        | zero => simp at h
        | succ k => simpa [setFirst] using h
      | some p =>
        cases i with
        | zero => simpa [setFirst] using h
        | succ k => simpa [setFirst] using h
    | succ n =>
      cases i with
      | zero => simpa [setFirst] using h
      | succ k => simpa [setFirst] using ih n k h

/-- Single-step first-outcome immutability across all editing events. -/
theorem step_preserves_firstOutcome (s : LedgerState) (ev : LedgerEvent) (i : Nat) (prev : Outcome)
    (h : s.firstOutcome[i]? = some (some prev)) :
    (step s ev).firstOutcome[i]? = some (some prev) := by
  cases ev with
  | insert ch =>
    simp only [step]
    cases htok : s.target[s.cursor]? with
    | none => simpa using h
    | some tok =>
      dsimp only
      cases hkind : tok.kind with
      | indent => exact h
      | scored =>
        dsimp only
        exact setFirst_write_once s.firstOutcome s.cursor i _ prev h
  | backspace => simpa [step] using h
  | deleteWord => simpa [step] using h
  | autoIndent => simpa [step] using h

/-- Trace-level first-outcome immutability: no arbitrary sequence of edits rewrites history. -/
theorem runEvents_preserves_firstOutcome (s : LedgerState) (evs : List LedgerEvent)
    (i : Nat) (prev : Outcome)
    (h : s.firstOutcome[i]? = some (some prev)) :
    (runEvents s evs).firstOutcome[i]? = some (some prev) := by
  induction evs generalizing s with
  | nil => exact h
  | cons ev rest ih =>
    exact ih (step s ev) (step_preserves_firstOutcome s ev i prev h)

/-- Auto-indent events never alter outcomes, scored units, or counts. -/
theorem autoIndent_neutral (s : LedgerState) :
    (step s .autoIndent).firstOutcome = s.firstOutcome ∧
    (step s .autoIndent).target = s.target ∧
    firstCorrect (step s .autoIndent).firstOutcome = firstCorrect s.firstOutcome ∧
    firstAttempted (step s .autoIndent).firstOutcome = firstAttempted s.firstOutcome := by
  simp [step]

/-- Correct outcomes are always a subset of attempted outcomes. -/
theorem firstCorrect_le_firstAttempted (xs : List (Option Outcome)) :
    firstCorrect xs ≤ firstAttempted xs := by
  induction xs with
  | nil => simp [firstCorrect, firstAttempted]
  | cons x xs ih =>
    unfold firstCorrect firstAttempted at ih ⊢
    cases x with
    | none => simpa [List.filter_cons] using ih
    | some o =>
      cases o with
      | correct =>
        have htr : (some Outcome.correct == some Outcome.correct) = true := rfl
        simp only [List.filter_cons, htr, Option.isSome_some, ↓reduceIte, List.length_cons]
        omega
      | error =>
        have hne : (some Outcome.error == some Outcome.correct) = false := rfl
        simp only [List.filter_cons, hne, Option.isSome_some, Bool.false_eq_true, ↓reduceIte,
          List.length_cons]
        omega

/-- Outcomes aligned with target tokens (none on `.indent` slots) satisfy `attempted ≤ scored`. -/
def OutcomesAligned : List TargetToken → List (Option Outcome) → Prop
  | [], [] => True
  | (t :: ts), (o :: os) => (t.kind = .indent → o = none) ∧ OutcomesAligned ts os
  | _, _ => False

theorem firstAttempted_le_scoredUnits_of_aligned (ts : List TargetToken) (os : List (Option Outcome))
    (h : OutcomesAligned ts os) :
    firstAttempted os ≤ scoredUnits ts := by
  induction ts generalizing os with
  | nil =>
    cases os with
    | nil => simp [firstAttempted, scoredUnits]
    | cons _ _ => cases h
  | cons t ts ih =>
    cases os with
    | nil => cases h
    | cons o os =>
      rcases h with ⟨hhead, htail⟩
      have hrest := ih os htail
      unfold firstAttempted scoredUnits at hrest ⊢
      cases hkind : t.kind with
      | indent =>
        have ho : o = none := hhead hkind
        subst ho
        have hfk : (t.kind == TokenKind.scored) = false := by rw [hkind]; rfl
        simp only [List.filter_cons, Option.isSome_none, hfk, Bool.false_eq_true, ↓reduceIte]
        exact hrest
      | scored =>
        have hfk : (t.kind == TokenKind.scored) = true := by rw [hkind]; rfl
        cases o with
        | none =>
          simp only [List.filter_cons, Option.isSome_none, hfk, Bool.false_eq_true, ↓reduceIte,
            List.length_cons]
          omega
        | some _ =>
          simp only [List.filter_cons, Option.isSome_some, hfk, ↓reduceIte, List.length_cons]
          omega

theorem init_aligned (ts : List TargetToken) :
    OutcomesAligned ts (List.replicate ts.length none) := by
  induction ts with
  | nil => trivial
  | cons t ts ih =>
    exact ⟨fun _ => rfl, ih⟩

theorem setFirst_preserves_aligned (ts : List TargetToken) (os : List (Option Outcome))
    (idx : Nat) (o : Outcome) (h : OutcomesAligned ts os)
    (hscored : ∀ tok, ts[idx]? = some tok → tok.kind = .scored) :
    OutcomesAligned ts (setFirst os idx o) := by
  induction ts generalizing os idx with
  | nil =>
    cases os with
    | nil => trivial
    | cons _ _ => cases h
  | cons t ts ih =>
    cases os with
    | nil => cases h
    | cons cur os =>
      rcases h with ⟨hhead, htail⟩
      cases idx with
      | zero =>
        have ht : t.kind = .scored := hscored t rfl
        cases cur with
        | none =>
          simp only [setFirst, OutcomesAligned]
          refine ⟨fun hind => ?_, htail⟩
          rw [ht] at hind
          exact nomatch hind
        | some prev =>
          simp only [setFirst, OutcomesAligned]
          exact ⟨hhead, htail⟩
      | succ n =>
        simp only [setFirst, OutcomesAligned]
        refine ⟨hhead, ih os n htail (fun tok hget => hscored tok (by simpa using hget))⟩

theorem step_preserves_aligned (s : LedgerState) (ev : LedgerEvent)
    (h : OutcomesAligned s.target s.firstOutcome) :
    OutcomesAligned (step s ev).target (step s ev).firstOutcome := by
  cases ev with
  | insert ch =>
    simp only [step]
    cases htok : s.target[s.cursor]? with
    | none => simpa using h
    | some tok =>
      dsimp only
      cases hkind : tok.kind with
      | indent => exact h
      | scored =>
        dsimp only
        apply setFirst_preserves_aligned s.target s.firstOutcome s.cursor _ h
        intro t ht
        rw [htok] at ht
        cases ht
        exact hkind
  | backspace => simpa [step] using h
  | deleteWord => simpa [step] using h
  | autoIndent => simpa [step] using h

theorem runEvents_counts_bounded (target : List TargetToken) (evs : List LedgerEvent) :
    let final := runEvents (init target) evs
    firstCorrect final.firstOutcome ≤ firstAttempted final.firstOutcome ∧
    firstAttempted final.firstOutcome ≤ scoredUnits final.target := by
  have halign : ∀ (s : LedgerState) (es : List LedgerEvent),
      OutcomesAligned s.target s.firstOutcome →
      OutcomesAligned (runEvents s es).target (runEvents s es).firstOutcome := by
    intro s es
    induction es generalizing s with
    | nil => intro hs; exact hs
    | cons e rest ih =>
      intro hs
      exact ih (step s e) (step_preserves_aligned s e hs)
  have hf := halign (init target) evs (init_aligned target)
  exact ⟨firstCorrect_le_firstAttempted _, firstAttempted_le_scoredUnits_of_aligned _ _ hf⟩

/-- Accuracy never exceeds 100.00% (`10000` bps) when `correct ≤ attempted`. -/
theorem accuracyBps_le_10000 (c a : Nat) (h : c ≤ a) :
    accuracyBps c a ≤ 10000 := by
  unfold accuracyBps
  split
  · omega
  · next hne =>
    have ha : 0 < a := by
      cases a with
      | zero => simp at hne
      | succ k => omega
    exact Nat.div_le_of_le_mul (by omega)

/-- Accuracy is monotone in correct count. -/
theorem accuracyBps_monotone_correct (c₁ c₂ a : Nat) (h : c₁ ≤ c₂) :
    accuracyBps c₁ a ≤ accuracyBps c₂ a := by
  unfold accuracyBps
  split
  · omega
  · exact Nat.div_le_div_right (by omega)

/-- No-gaming WPM: additional elapsed active time never increases net WPM. -/
theorem netWpmX10_antitone_time (u t₁ t₂ : Nat) (ht₁ : 0 < t₁) (hle : t₁ ≤ t₂) :
    netWpmX10 u t₂ ≤ netWpmX10 u t₁ := by
  have ht₂ : 0 < t₂ := Nat.lt_of_lt_of_le ht₁ hle
  have h1 : (t₁ == 0) = false := by
    cases t₁ with
    | zero => omega
    | succ _ => rfl
  have h2 : (t₂ == 0) = false := by
    cases t₂ with
    | zero => omega
    | succ _ => rfl
  simp only [netWpmX10, h1, h2, Bool.false_eq_true, ↓reduceIte]
  exact Nat.div_le_div_left hle ht₁

/-- Net WPM is monotone in first-pass correct units. -/
theorem netWpmX10_monotone_units (u₁ u₂ t : Nat) (h : u₁ ≤ u₂) :
    netWpmX10 u₁ t ≤ netWpmX10 u₂ t := by
  unfold netWpmX10
  split
  · omega
  · exact Nat.div_le_div_right (by omega)

/-- Commutative monoid laws for `ExerciseSummary.combine`. -/
theorem summary_combine_assoc (a b c : ExerciseSummary) :
    (a.combine b).combine c = a.combine (b.combine c) := by
  cases a; cases b; cases c
  simp [ExerciseSummary.combine, Nat.add_assoc]

theorem summary_combine_comm (a b : ExerciseSummary) :
    a.combine b = b.combine a := by
  cases a; cases b
  simp [ExerciseSummary.combine, Nat.add_comm]

theorem summary_combine_empty_left (a : ExerciseSummary) :
    ExerciseSummary.empty.combine a = a := by
  cases a
  simp [ExerciseSummary.empty, ExerciseSummary.combine]

theorem summary_combine_preserves_valid (a b : ExerciseSummary)
    (ha : a.Valid) (hb : b.Valid) :
    (a.combine b).Valid := by
  rcases ha with ⟨ha1, ha2⟩
  rcases hb with ⟨hb1, hb2⟩
  exact ⟨Nat.add_le_add ha1 hb1, Nat.add_le_add ha2 hb2⟩

end Calculus.Ledger
