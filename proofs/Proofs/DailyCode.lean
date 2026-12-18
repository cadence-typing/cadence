import Extracted.CadenceKernel

/-! Integrated programming (#124). This proves the ordered template and the
partition guard, not the wiring of reports. The ordinary allocator is proved
separately; all supported budgets are tested with this template. -/

open Aeneas Aeneas.Std Result
open cadence_kernel daily_code

namespace Proofs.DailyCode

theorem advance_exact (old : Option Language) (m : Mode) (o : transition.Origin)
    (completed : Option Language) :
    advance old m o completed ⦃ r => r = match m, o, completed with
      | .Daily, .Complete, some lang => some lang
      | _, _, _ => old ⦄ := by
  cases m <;> cases o <;> cases completed <;> simp [advance, WP.spec_ok]

theorem advance_total (old : Option Language) (m : Mode) (o : transition.Origin)
    (completed : Option Language) : advance old m o completed ⦃ _ => True ⦄ := by
  exact WP.spec_mono (advance_exact old m o completed) (fun _ _ => trivial)

theorem language_exact (s : Setting) (last : Option Language) :
    language s last ⦃ r => r = match s, last with
      | .Off, _ => none
      | .Fixed l, _ => some l
      | .Alternate, some .Rust => some .Shell
      | .Alternate, _ => some .Rust
      | .Cycle, some .Rust => some .Shell
      | .Cycle, some .Shell => some .Python
      | .Cycle, some .Python => some .TypeScript
      | .Cycle, _ => some .Rust ⦄ := by
  cases s <;> cases last <;> simp [language, WP.spec_ok]
  all_goals
    rename_i l
    cases l <;> simp [WP.spec_ok]

theorem language_total (s : Setting) (last : Option Language) : language s last ⦃ _ => True ⦄ := by
  exact WP.spec_mono (language_exact s last) (fun _ _ => trivial)

theorem contributes_exact (x y : daily_code.Partition) :
    contributes x y ⦃ r => (r = true ↔ x = y) ⦄ := by
  cases x <;> cases y <;> simp [contributes, WP.spec_ok]
  rename_i a b
  cases a <;> cases b <;> simp [WP.spec_ok]

theorem contributes_total (x y : daily_code.Partition) : contributes x y ⦃ _ => True ⦄ := by
  exact WP.spec_mono (contributes_exact x y) (fun _ _ => trivial)

/-- Each entry is (phase, minimum seconds, residual seconds). The keypad
slot alone can be omitted, before redistribution. -/
def template (lang : Language) (pad : Bool) : List (Option Budget) :=
  [some ⟨.WarmUp, 20#u64, 40#u64⟩, some ⟨.Words, 60#u64, 180#u64⟩,
   some ⟨.NumberRow, 30#u64, 90#u64⟩, if pad then some ⟨.Keypad, 45#u64, 75#u64⟩ else none,
   some ⟨.Code lang, 30#u64, 90#u64⟩, some ⟨.Prose, 60#u64, 120#u64⟩,
   some ⟨.Review, 15#u64, 45#u64⟩]

theorem schedule_exact (m : Mode) (chosen : Option Language) (pad : Bool) :
    schedule m chosen pad ⦃ r => r.map (fun a => a.val) = match m, chosen with
      | .Daily, some lang => some (template lang pad)
      | _, _ => none ⦄ := by
  cases m <;> cases chosen <;> cases pad <;>
    simp [schedule, WP.spec_ok, template, WARM_UP, WORDS, ROW, KEYPAD, PROSE, REVIEW,
      CODE_MINIMUM, CODE_WEIGHT, Aeneas.Std.Array.make]

theorem schedule_total (m : Mode) (chosen : Option Language) (pad : Bool) :
    schedule m chosen pad ⦃ _ => True ⦄ := by
  exact WP.spec_mono (schedule_exact m chosen pad) (fun _ _ => trivial)

end Proofs.DailyCode
