---
rfc: 2026-12-16-enforced-layers
title: Enforce the Cadence dependency order with Tauten
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-16
updated: 2026-12-17
issue: https://github.com/cadence-typing/cadence/issues/118
milestone: 0.1.0-rc.3
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Enforce the Cadence dependency order with Tauten

## Proof boundary

No Rust kernel function, claim or protocol changes. A kernel manifest edit still invalidates the existing receipt under `xtask verify`: refresh extraction and require the original proof gate and new receipt before qualification. Do not relax the diff or infer proof from a lint. The dependency checks are lints and tests, not a semantic proof.

## Decision

Amend the [Tauten adoption](2026-11-24-tauten-and-lean-kernel.md). Keep the current crates and tiers: moving the reducer into the kernel would pull in the planner; a second wrapper crate would enforce nothing. Use the released `cargo-tauten 0.10.0` for check on Rust 1.98.0, keeping the existing 0.2.0 proof runner and Rust 1.97.1 product pin separate. No runtime dependency or extra authority. Declare these layers innermost first:

| Layer | Members | Tier and responsibility |
|---|---|---|
| kernel | cadence-kernel | kernel · pure total decisions, no dependencies |
| core | cadence-core | core · units, evidence and port types |
| planning | cadence-trainer | core · bounded selection and session construction |
| reducer | cadence-engine | core · sole state owner |
| adapters | cadence-data, cadence-tui | edge · local storage and snapshot painting, never each other |
| runtime | cadence-runtime | edge · terminal and worker drivers |
| driver | cadence-driver | edge · headless and replay |
| application | cadence | edge · configuration and composition |
| tooling | xtask | edge · gates only |

TAU-T004 checks layer order, not every permissible edge. Keep `xtask boundary` as the narrower allowlist, validate the expected tier/layer for every member, use Cargo-resolved names rather than dependency spelling, and check build and target-specific edges too. Preserve the explicit dev-fixture exception. No new baselines. Calibrate with a forbidden dependency, a renamed/conditional edge and wrong tier, then check the real graph, Clippy and Tauten. The release check cannot be satisfied by the positive run alone.

The new check also covers adapter diagnostics. Map an unsuccessful config-worker join to a distinct typed panic error (never log arbitrary panic payloads), name all current terminal event and key cases, and accept only a finished SQLite backup. For replay, use checked access instead of implicit JSON indexing, report malformed records by line and parser column without echoing input, preserve the version-1 traces and name every renderer colour variant. These are error reporting and existing adapter semantics, not new training decisions. Check from a fresh target as well as through the pinned product gates; fix causes rather than adding a baseline.

## Calibration (#118)

On 2026-12-16, `cargo xtask boundary` accepted the workspace. In an isolated copy, moving the TUI to the core layer made `cargo tauten check --structure-only` exit 1 with TAU-T004 (TUI → reducer). A `cfg(windows)` build dependency renamed to `history` was rejected as `cadence-tui -> cadence-data` by the exact graph check. Unit tests also cover missing metadata and wrong tiers. The manifest change at `6c342d4` requires fresh proof evidence; this calibration does not establish any kernel claim.

## Compatibility and decision log

No learner-visible behaviour, persisted data or CLI change. Revert checker pin and metadata together if necessary. 2026-12-16 — Accepted by agent default, [#118](https://github.com/cadence-typing/cadence/issues/118). The existing tiers express authority but not the order within each tier. No unresolved design blocker.

2026-12-17 — Implemented in [#122](https://github.com/cadence-typing/cadence/pull/122). The pinned runner proved 80 claims with 159 mutants at `ecdb2cc`. Only the candidate identity and fingerprints changed in the proof record. With it, both the clean-target layer-aware check and `./ci gate verify` passed. [The commands](../TAUTEN.md#commands) invoke the proof binary directly to prevent Cargo selecting a different installation.
