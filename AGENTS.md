# Working rules for Cadence v2

Cadence v2 is a solo personal daily typing practice TUI backed by a native **Lean 4 Calculus of Practice**. Keep it small, honest, fast, and mathematically sound.

## Core principles

1. **Training correctness is the product.** First-attempt outcomes are write-once immutable (`Backspace` and `Ctrl+W` fix the buffer, never history). Ordinary hesitation counts toward active time; pauses hide the prompt and stop the clock. Structural auto-indentation in multiline code is strictly score-neutral (`0` scored units).
2. **Pragmatic Lean 4 laws + tauten 2.0 (`v2.0.3`).** Mathematical practice laws live in `lean/Calculus/*.lean` (Laws I–VI), compiled with `lake build`, axiom-audited and machine-calibrated via `TautenMachine.Calibrate` in `proofs/Audit.lean` (`cargo tauten proofs` / `proofs/gate.sh`, zero `sorry`, standard Lean axioms only). Intra-crate architectural boundaries (`[components.*]`), startup capability minting (`TAU-S050`/`TAU-S051`), and transitive persisted schema locks (`TAU-P001` in `tauten-persisted.lock`) are configured in `tauten.v2.toml` and enforced by `cargo tauten check` (`ghcr.io/tauten-dev/tauten-cli:v2.0.3`). Pure modules (`calculus`, `ledger`, `activities`, `app`, `tui`) stay locked at `effects = []` with Sovel `#[tauten::refined]` types and static-only `#[tauten::requires]`/`#[tauten::ensures]` contracts. Never write tautological mirror specs (`f = copy_of_f`).
3. **Zero drift via differential execution.** `lean/Main.lean` builds the native executable `cadence-calc`. `tests/lean_differential.rs` runs Rust (`src/calculus.rs`, `src/ledger.rs`) directly against `cadence-calc` so any divergence fails `cargo test`.
4. **Pure reducer, synchronous edge I/O.** `src/app.rs` (`App::handle`) performs zero filesystem, database, or terminal I/O and returns typed `Effect` values executed synchronously by `src/main.rs` at exercise/session/config boundaries.
5. **Zero dead settings, zero unnecessary layers.** Keep Cadence a single Cargo package (`cadence`) + a single Lake package (`lean/`). Every field in `src/config.rs` must visibly govern runtime behavior. Synchronous SQLite WAL commits between exercises (<0.5 ms) replace background worker threads.
6. **Offline-first personal workflow.** Shipped corpora are embedded in the binary (`corpus/`), local `[sources]` files sync directly into daily practice and the unified skill model, and all history stays local in `~/.local/share/cadence/v2.sqlite`.

## Code quality & verification

- `#![forbid(unsafe_code)]`; no `unwrap`, `expect`, or `panic!` in production code (`src/`). Tests (`#[cfg(test)]` and `#![cfg(test)]` integration suites) may assert by panicking.
- Use checked/saturating arithmetic at boundaries. Keep modules focused (~200–500 LOC).
- Tests always use temporary directories (`tempfile`) and never touch `$HOME`.
- Before finishing any change, run and pass:
  1. `cargo tauten check` (`v2.0.3` / `ghcr.io/tauten-dev/tauten-cli:v2.0.3`, 0 errors, 0 warnings, `tauten.v2.toml` + `tauten-persisted.lock`)
  2. `cargo tauten proofs` (or `./scripts/verify-lean.sh` via `ghcr.io/tauten-dev/tauten-lean:v2.0.3` — `lake build` + 47-theorem axiom audit + `TautenMachine.Calibrate`, `failures=0`)
  3. `cargo fmt --check`
  4. `cargo clippy --all-targets -- -D warnings`
  5. `cargo test` (unit tests, durable/conformance tests, Lean differential tests, TUI buffer tests, and real PTY smoke test)

## Issues, milestones, and RFCs

- Track work in GitHub issues grouped by milestone; cite `Refs #N` / `Closes #N` in commits.
- Record non-trivial design changes (especially new or modified Calculus laws) in `docs/rfcs/` with proof obligations first.
