---
rfc: "2026-12-28-v2-lean-calculus-of-practice"
title: "The Lean 4 Calculus of Typing Practice (Laws I-VI)"
status: accepted
implementation: in-progress
authors:
  - tknawara
  - antigravity
created: 2026-12-28
updated: 2026-12-28
issue: "https://github.com/cadence-typing/cadence/issues/169"
milestone: "v2.0-calculus"
supersedes:
  - "2026-11-26-practice-decisions-in-the-kernel"
  - "2026-11-26-evidence-and-repeat-gap-decisions"
  - "2026-11-26-deliberate-practice-in-every-phase"
  - "2026-11-26-pace-targets-and-benchmark-probes"
superseded_by: []
blocked_on: []
---

# RFC: The Lean 4 Calculus of Typing Practice (Laws I–VI)

## Summary and motivation

In v1, ~45% of Lean theorems were tautological mirror specs (`f(x) = copy_of_f(x)`) and ~20% proved async RPC/worker plumbing, while deeper practice laws—multi-day cross-activity fairness, vacation backlog stability, cold-skill exploration floors, and auto-indent score neutrality—were missing entirely.

Cadence v2 replaces that with a compact, pure Lean 4 **Calculus of Typing Practice** (`lean/Calculus/`) where every theorem states a genuine mathematical invariant of typing training—never a copy-pasted lookup table.

## Proof obligations

All theorems live in `lean/Calculus/*.lean`, compile with zero `sorry`, and pass an explicit `#print axioms` audit permitting only standard Lean axioms (`propext`, `Classical.choice`, `Quot.sound`):

### Law I — Honest Measurement Algebra (`lean/Calculus/Ledger.lean`, #170)
1. `firstOutcome_write_once`: Once position `i` receives a first outcome (`correct` or `error`), no subsequent `insert`, `backspace`, `deleteWord`, or `autoIndent` step changes `firstOutcome[i]`.
2. `counts_bounded`: `firstCorrect s ≤ firstAttempted s ∧ firstAttempted s ≤ scoredUnits s`.
3. `autoIndent_neutral`: Structural indentation tokens (`TokenKind.indent`) contribute `0` to `scoredUnits`, `firstAttempted`, and `firstCorrect`; advancing past them never alters accuracy or WPM.
4. `accuracy_bounded`: `0 ≤ accuracyBps c a ≤ 10000` (rational floor in basis points).
5. `no_gaming_wpm`: Increasing elapsed active time (`t₁ ≤ t₂`) never increases WPM (`wpm u t₂ ≤ wpm u t₁`), and increasing mistakes/deletions never increases `firstCorrect`.
6. `summary_monoid`: Completed `ExerciseSummary` addition is associative, commutative, has identity `empty`, and preserves `firstCorrect ≤ firstAttempted ≤ scoredUnits`.

### Law II — Unified Skill Lattice & Recency Posterior (`lean/Calculus/Skill.lean`, #171)
1. `weakness_monotone_miss`: Recording a miss strictly increases (or never decreases) posterior error weakness `errorWeakness`.
2. `weakness_antitone_clean`: Recording a clean attempt never increases `errorWeakness`.
3. `decay_antitone`: Recency decay `decayWeight w age` is antitone in `age` (older evidence never weighs more than fresher evidence) and bounded by `w`.
4. `exploration_floor`: Every skill with fewer than `coldThreshold` attempts receives a strictly positive exploration bonus `explorationBonus n > 0`, ensuring unseen or newly imported skills (uppercase, symbols, new code repos) can never be starved to zero priority.

### Law III — Vacation-Safe Spaced Repetition (`lean/Calculus/SRS.lean`, #171)
1. `error_resets_rung`: Any non-clean session resets `rung` to `0` and sets `dueDay = today + interval 0`.
2. `same_day_clean_neutral`: Completing a clean attempt before `dueDay` (including same-day repeats) never promotes `rung` and never changes `dueDay`.
3. `due_clean_promotes`: Completing a clean attempt on `today ≥ dueDay` increments `rung` (capped at `maxRung`) and schedules `dueDay = today + interval nextRung > today`.
4. `vacation_backlog_capped`: For any hiatus duration `D` and any overdue queue of size `M`, `reviewBudget totalBudget capNum capDen` satisfies `3 * reviewBudget ≤ totalBudget` (at most 1/3 of daily practice time) and `totalBudget - reviewBudget ≥ 2 * totalBudget / 3` (fresh/targeted practice is never starved).
5. `fifo_due_progress`: Serving up to `k > 0` items per session from the front of the due-day-sorted queue strictly reduces the rank of every unserved due item by `k` per session, bounding wait time to `rank / k` active sessions.

### Law IV — Multi-Activity Fair Daily Scheduler (`lean/Calculus/Schedule.lean`, #172)
1. `apportion_sum_exact`: Given positive weights and feasible minimums (`∑ min_i ≤ budget`), largest-remainder apportionment sums **exactly** to `budget`.
2. `apportion_keeps_minimums`: Every selected activity receives at least its minimum viable slice `min_i`.
3. `apportion_monotone_budget`: Increasing `budget` by `1` never decreases any selected activity's allocation (house monotonicity / no Alabama paradox on incremental remainder distribution).
4. `deficit_step_conserves_sum`: Updating cumulative activity deficits across a daily session conserves total deficit balance (`∑ deficit' = ∑ deficit`) when target shares sum to `10000` bps.
5. `deficit_select_bounded_lag`: Always choosing the highest-deficit eligible activities guarantees every enabled activity with positive target share strictly increases its relative priority whenever skipped, preventing starvation across multi-day sequences.

### Law V — Diversity-Constrained Submodular Selection (`lean/Calculus/Select.lean`, #172)
1. `respects_repeat_gap`: No item chosen by `selectBlock` appears within `repeatGap` slots of its previous occurrence when eligible alternatives exist.
2. `respects_skill_cap`: When selecting from eligible candidates, per-skill occurrence counts never exceed `maxPerSkill`.
3. `step_argmax_optimal`: Each greedy step chooses a candidate whose marginal deficit score is `≥` every other eligible candidate's marginal deficit score.
4. `select_total`: Selection always terminates and returns a valid list of length `≤ count` even on empty or exhausted corpora (graceful fallback).

### Law VI — Adaptive Pace Hysteresis & Comparability (`lean/Calculus/Pace.lean`, #172)
1. `pace_raise_bounded`: Raising pace increases target WPM by at most `+3%` (at least `+1` when raising).
2. `pace_lower_bounded`: Lowering pace decreases target WPM by at most `-5%` and never below `1`.
3. `pace_accuracy_gated`: Whenever accuracy is below the accuracy floor, pace never raises.
4. `pace_hysteresis_band`: Inside the steady band, target WPM is unchanged.
5. `comparable_equiv`: `sameBasis` (matching activity domain and correction mode) is reflexive, symmetric, and transitive.

## Observable behaviour

- `scripts/verify-lean.sh` builds all Lean modules and executes `lean/Calculus/Axioms.lean` to verify zero `sorry` and standard axioms only.
- `cadence-calc` (compiled from `lean/Main.lean`) exposes a deterministic line-oriented JSON interface (`ledger`, `skill`, `srs`, `schedule`, `select`, `pace`) used by Rust differential tests to confirm zero behavioral drift between proved Lean definitions and the Rust runtime.

## Design and boundaries

- `lean/lakefile.toml` + `lean/lean-toolchain` (`leanprover/lean4:v4.35.0`, matching the locally cached toolchain).
- Zero external Lean dependencies (`Mathlib` is not required; all arithmetic is exact `Nat`/`Int`/rational cross-multiplication with `omega` and `simp`).
- Rust mirrors each pure decision function in `src/ledger.rs` and `src/calculus.rs` using checked arithmetic and verifies 100% agreement via differential tests against `cadence-calc`.

## Decision log

- **2026-12-28 (owner):** Accepted as part of the Cadence v2 reboot.
