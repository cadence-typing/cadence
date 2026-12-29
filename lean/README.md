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

### What Tauten v2.1.0 checks

`Calculus/` is an independent mathematical model. `emit-lean` does not translate the whole Rust implementation (including loops and mutation), and the full output contains colliding Serde declarations. We use only three standalone predicates emitted from `#[tauten::refined]` in `src/calculus.rs`.

1. **Compiler check.** `cargo-tauten check` enforces pure components and `#[tauten::pure]`. In the CLI image, [`bash proofs/emit.sh`](../proofs/emit.sh) extracts exactly one check each for `BasisPoints`, `SrsRung` and `PaceTargetWpm`. CI and release compare these declarations verbatim with [the snapshot](../proofs/Audit/Refinements.lean).
2. **Proofs.** [`Audit.Bounds`](../proofs/Audit/Bounds.lean) derives acceptance of accuracy, posterior, card-step and pace results from Laws I, II, III and VI and proves rejection of the first invalid values. [`Audit.lean`](../proofs/Audit.lean) checks all 47 calculus and 5 refinement theorems for standard axioms only (`propext`, `Classical.choice`, `Quot.sound`). `TautenMachine.Calibrate` tests 20 claims about the native calculus against mutations, not the emitted predicates.
3. **Differential execution.** `cargo test` compares Rust and `lean/.lake/build/bin/cadence-calc` on test inputs. This is not a proof of implementation equivalence.

Run both [verification commands](../README.md#quickstart) from the repository root. The proof image consumes the snapshot; it does not regenerate it. For an intentional predicate change, run `bash proofs/emit.sh --record` in `ghcr.io/tauten-dev/tauten-cli:v2.1.0`, review the diff, then rerun both checks. Do not hand-edit the generated Lean.
