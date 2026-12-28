---
rfc: "2026-12-28-v2-architecture-and-clean-slate"
title: "Cadence v2 clean-slate architecture: native Lean 4 calculus and minimal personal TUI"
status: accepted
implementation: in-progress
authors:
  - tknawara
  - antigravity
created: 2026-12-28
updated: 2026-12-28
issue: "https://github.com/cadence-typing/cadence/issues/168"
milestone: "v2.0-calculus"
supersedes:
  - "2026-11-24-tauten-and-lean-kernel"
  - "2026-11-26-formal-gates-and-production-mapping"
  - "2026-11-26-headless-driver-and-replay"
  - "2026-11-26-slow-save-pauses-practice"
  - "2026-11-26-observation-chunks"
  - "2026-11-26-protocol-proofs-as-kernel-machines"
  - "2026-12-16-enforced-layers"
  - "2026-12-16-personal-transition-coaching"
  - "2026-12-16-adaptive-code-practice"
  - "2026-12-18-hosted-proof-budget"
  - "2026-12-18-rc4-proof-budget"
superseded_by: []
blocked_on: []
---

# RFC: Cadence v2 clean-slate architecture

## Summary and motivation

Cadence v1 (`v0.1.0-rc.6`) grew to ~106,000 lines across 10 Rust crates, 22,500 lines of Charon/Aeneas Lean artifacts, 65 TLA+ files, 10 SQLite schema migrations, an NDJSON RPC server, async save/config workers, and a 5.5-hour serial mutant proof gate—all for a **single-user personal typing TUI**.

Meanwhile, the actual typing experience was starved: 6 of 16 user-facing settings were unwired, the number-row phase repeated `"box 4821"` with zero shifted symbols, multiline code lacked auto-indent and `Ctrl+W`, custom corpora were quarantined from learning, and adaptation split into three incompatible engines (including one-use snippet retirement that bricked features on backup restore).

Cadence v2 reboots the repository with **zero backward-compatibility obligations** around two principles:
1. **A native Lean 4 Calculus of Practice (`lean/`)** proving six deep mathematical laws of daily typing practice in seconds (`lake build` + axiom audit), with zero Charon/Aeneas, zero TLA+, and zero tauten/Docker-mutant bureaucracy.
2. **A single minimal Rust crate (`cadence`)** (~5k–7k LOC) preserving the crown-jewel Ratatui 2× native double-height (`DECDHL`) canvas and Alder themes, using synchronous SQLite WAL persistence at exercise boundaries and direct in-process testing + Lean differential verification.

## Observable behaviour

- Running `cadence` launches directly into a calm, personal daily loop covering all six real typing activities (`Today` → `Practice` → `Summary` → `Progress` → `Settings`).
- No `c` opt-in coaching trials, no retired/burned snippet limits, no save-stall pause screens, no dead settings, and no `--headless` NDJSON server.
- Local verification is two fast commands: `scripts/verify-lean.sh` (`lake build` + axiom audit, <10s) and `cargo test` (including differential tests against the Lean executable oracle `cadence-calc`).

## Proof obligations

Detailed theorem-by-theorem proof obligations live in [2026-12-28-v2-lean-calculus-of-practice.md](2026-12-28-v2-lean-calculus-of-practice.md) (#169).

- **Proved in Lean 4 (`lean/Calculus/*.lean`):** Honest measurement ledger & auto-indent neutrality (Law I), unified skill posterior & exploration floor (Law II), vacation-safe SRS stability (Law III), multi-activity fair deficit scheduler (Law IV), diversity-constrained candidate selection (Law V), and pace hysteresis & comparability (Law VI).
- **Verified by differential testing:** Rust implementations in `src/ledger.rs` and `src/calculus.rs` are differentially tested against the compiled Lean 4 executable `cadence-calc` over deterministic and randomized traces.
- **Tested only (not proved):** Crossterm terminal I/O, `DECDHL` ANSI framing, Ratatui layout/painting, SQLite schema I/O, TOML parsing, and local corpus file chunking.

## Design and boundaries

Repository structure:
- `lean/` — Standalone Lake package (`Calculus/` + `Main.lean` executable `cadence-calc`). Zero external Mathlib bloat; pure Lean 4 stdlib so clean builds finish in seconds.
- `src/` — Single Rust crate (`cadence`, edition 2024, `#![forbid(unsafe_code)]`, strict Clippy warnings denied):
  - `ledger.rs`, `calculus.rs` — Pure measurement & practice-law runtime mirroring `lean/Calculus/`
  - `activities.rs`, `corpus.rs` — Six daily activity domains + local `[sources]` file chunking
  - `config.rs`, `store.rs` — Wired-only TOML config + 3-table synchronous SQLite WAL store
  - `app.rs` — Pure single-struct reducer (`App::handle(Event)`)
  - `tui/` — Preserved `native_text.rs`, `text_protocol.rs`, `presenter.rs`, `theme.rs`, and calm screen painters
  - `main.rs` — Thin Crossterm event loop and CLI (`cadence`, `cadence stats`, `cadence config`)
- `corpus/` — Shipped word, prose, and code banks retained from v1 (minus obsolete one-use reserved retirement TSVs).
- `scripts/verify-lean.sh` — Runs `lake build` and checks zero `sorry` / standard axioms only (using host `lake` if installed, or the cached Lean 4.35.0 Docker image).

## Compatibility and reversibility

- **No v1 backward compatibility.** The final v1 commit is tagged `v1-final` in git history for reference.
- Profiles use a clean Schema v1 database at `~/.local/share/cadence/v2.sqlite` and config at `~/.config/cadence/v2.toml` so an old v1 profile is never silently corrupted or misread.

## Alternatives

- **In-place incremental simplification of v1:** Keeping Charon/Aeneas + 10 crates + tauten still incurs the C-in-Rust loop contortions, bitvector proof tax, and multi-crate ceremony. Clean-slate v2 deletes ~95,000 lines of accidental complexity in one stroke.

## Evidence and rollout

- Tracked across milestones `v2.0-calculus` (#168–#173), `v2.0-core` (#174–#178), and `v2.0-tui` (#179–#180).
- Finish line: `scripts/verify-lean.sh`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (including Lean oracle differential tests and TUI snapshot tests), and a real PTY smoke run all pass cleanly.

## Decision log

- **2026-12-28 (owner):** Accepted. Owner explicitly approved a clean-slate v2 rewrite with zero backward compatibility, GitHub milestones/issues/RFCs first, followed by immediate execution.
