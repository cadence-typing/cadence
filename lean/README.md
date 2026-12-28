# Cadence v2 Lean 4 Calculus of Practice (`lean/`)

This Lake package contains the proved **Calculus of Practice** (Laws I–VI, 47 theorems) and the native differential oracle `cadence-calc` (`Main.lean`).

## Rust <-> Lean Correspondence & Zero-Drift Architecture

| Lean Module | Rust Runtime | Differential Oracle Command |
|---|---|---|
| `Calculus/Ledger.lean` (Law I) | `src/ledger.rs` (`Ledger`, `accuracy_bps`, `net_wpm_x10`, `ExerciseSummary`) | `cadence-calc ledger ...` |
| `Calculus/Skill.lean` (Law II) | `src/calculus.rs` (`error_posterior_bps`, `decay_weight`, `exploration_bonus`, `priority_score`) | `cadence-calc skill ...` |
| `Calculus/SRS.lean` (Law III) | `src/calculus.rs` (`interval_for`, `step_card`, `review_budget`, `fresh_budget`) | `cadence-calc srs ...` |
| `Calculus/Schedule.lean` (Law IV) | `src/calculus.rs` (`apportion`, `update_deficits`) | `cadence-calc apportion ...` |
| `Calculus/Select.lean` (Law V) | `src/calculus.rs` (`select_block`) | `cadence-calc select ...` |
| `Calculus/Pace.lean` (Law VI) | `src/calculus.rs` (`step_pace`) | `cadence-calc pace ...` |

### Why `lean/Calculus/` is maintained manually alongside `cadence-calc` and `TautenMachine.Calibrate`

We evaluated `cargo tauten emit-lean -- -p cadence --lib` (tauten v2.0.3). Because Cadence is intentionally a single Cargo crate containing Serde derives and imperative `&mut`/loop code in `Ledger::step`, `apportion`, and `select_block`, `emit-lean` emits only expression-only helpers (`Activity::*`, `SkillKind::as_str`, `review_budget`).

Instead of splitting Cadence into extra crates or weakening the mathematical laws, Cadence locks Rust and Lean together with **three independent layers**:

1. **Compiler-enforced purity & refinements (`tauten.v2.toml` + `tauten` v2.0.3):** `cadence::calculus` (`allowed_deps = []`) and `cadence::ledger` (`allowed_deps = ["calculus"]`) are statically verified pure (`effects = []`) by `tauten-analyzer-kernel`, with Sovel `#[tauten::refined]` types (`BasisPoints`, `SrsRung`, `PaceTargetWpm`, `SkillKey`) whose `PREDICATE_LEAN` bounds mirror the Lean theorems.
2. **Differential execution (`tests/lean_differential.rs`):** `cargo test` runs `src/calculus.rs` and `src/ledger.rs` directly against the compiled Lean 4 executable `lean/.lake/build/bin/cadence-calc`.
3. **In-Lean axiom audit + mutation calibration (`proofs/Audit.lean` via `cargo tauten proofs`):** Every audited theorem is verified to depend only on Lean's standard axioms (`propext`, `Classical.choice`, `Quot.sound`, zero `sorry`) and calibrated in a single Lean session by `TautenMachine.Calibrate` (`ghcr.io/tauten-dev/tauten-lean:v2.0.3`).
