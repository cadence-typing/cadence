---
rfc: "2026-12-29-tauten-2-1-boundaries"
title: "Tauten 2.1: capability boundaries and emitted refinements"
status: accepted
implementation: complete
authors: [Astra]
created: 2026-12-29
updated: 2026-12-29
issue: https://github.com/cadence-typing/cadence/issues/185
milestone: null
supersedes: []
superseded_by: []
blocked_on: []
---

# Tauten 2.1: capability boundaries and emitted refinements

## Proof obligations

No change to scoring, timing, scheduling or the six practice laws. Keep the
47-theorem audit, mutation calibration and differential oracle. Prove that
accuracy and posterior values satisfy the emitted basis-point check, that
stepping a valid card preserves the emitted rung bound, and that pace targets
pass the emitted positive-WPM check. The first invalid values must fail.
A missing, duplicated or changed predicate must fail the extraction comparison.
This checks three Rust predicates as translated by Tauten, **not** equivalence
of the whole Rust implementation with Lean.

## Decision and boundaries

Tauten 2.1 preserves marker attributes. Use those as the only list of startup
entry points and persisted roots. Keep component budgets, lock inferred effects
and deny production panics, `expect` and trait-based indexing. Track only
existing size, complexity, nesting and type-surface overages in the shrink-only
ratchet. Tauten excludes `const` and startup from its panic check; the project's
no-panic rule still applies there.

Read the environment, time zone and wall clock at startup. The store receives
no clock capability. Tauten's `ReadDir` and `WriteDir` lack enumeration, rename
and sync operations; bind `cap-std` directory handles to those roots at startup
rather than tagging runtime saves as startup. Create the per-process temporary
file exclusively and preserve `publish_atomic`'s write → sync → rename → directory
sync order. Confine SQLite to one filename and refuse symlinks. Consume each
pending write on commit or rollback, propagating read errors rather than
mistaking them for missing rows.
Only the storage edge performs writes; reducers still return typed effects.

## Compatibility, alternatives and verification

There is no profile migration. The seven previously locked shapes are unchanged;
12 more existing roots are now covered. Use a real profile file instead of a
symlink. Directory scans skip symlinks. Temporary-directory tests cover path
confinement, save/reload and a late SQLite failure rolling back an exercise.

The complete `emit-lean` output contains colliding Serde visitor declarations.
[`proofs/emit.sh`](../../proofs/emit.sh) retains just the three standalone
predicate declarations, verbatim, and checks drift in CI and release. The
[five refinement proofs](../../proofs/Audit/Bounds.lean) import this snapshot.
The proof job can thus run without a Rust compiler. Leave persistent
proof build caching to [#184](https://github.com/cadence-typing/cadence/issues/184):
reusing `Audit.olean` could replay a previous `run_cmd` calibration log.

In an isolated copy, an extra fallible SQL statement before `finish` triggered
`TAU-R006`. A pure function reading the environment and unwrapping an option
triggered `TAU-E001`, `TAU-S050` and `TAU-U004`. Widening the Rust basis-point
bound to 10,001 failed the snapshot comparison. Lean also rejected a widened
bound for each of the three predicates independently.

## Decision log

2026-12-29 — Accepted under the project's agent RFC policy for #185. Use a small
verified subset rather than splitting the crate or weakening the proof gate.
