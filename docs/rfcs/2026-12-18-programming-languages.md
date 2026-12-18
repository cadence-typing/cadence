---
rfc: 2026-12-18-programming-languages
title: Four programming languages and comparable Progress
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-18
updated: 2026-12-18
issue: https://github.com/cadence-typing/cadence/issues/125
milestone: 0.1.0-rc.6
supersedes: []
superseded_by: []
blocked_on: [https://github.com/cadence-typing/cadence/issues/108]
---

# RFC: Four programming languages and comparable Progress

## Proof obligations first

This extends the [code RFC](2026-12-16-adaptive-code-practice.md) after RC.5. Keep its existing claims and controls. Before wiring, extract the extended `daily_code` over the actual Rust and require the complete pinned proof gate. `Proofs.DailyCode.language_exact` and `language_total` must include both additional fixed settings, the old two-language rotation, and the new four-language rotation. Kill skipping Python, skipping TypeScript, changing the existing rotation and the original start/fixed-choice mutants. `contributes_exact` must still be true **iff** both partitions are equal, including Python and TypeScript; kill a cross-language mutant. Retain exact/total `advance` and `schedule`, prove they still compile under the extended type and exercise every supported budget with and without the keypad. No scoring, clock, comparison, confidence or gain rule changes. Reuse `compatible`, `signal`, `prefer`, `stage`, `verdict`, `check_slot` and `allocation_step`. No second trend decision in the widget. Check all claims, drift, axiom audit and mutants, not only the additions.

Parsing, authored examples, manifests, lexical checks, actual offsets, SQL horizon, upgrade, rendering, delivered identities, mode, dates and model correspondence are tested, not proved. The mapped retirement protocol and calibrations still apply. No assertion of equal human difficulty or learning benefit.

## Behaviour and compatibility

- [#125](https://github.com/cadence-typing/cadence/issues/125): add `python` and `typescript` to `[session].programming` and `code-python` and `code-typescript` to `--pack`, including `--coach`. Keep the default off. `alternate` remains Rust then shell, never silently adding a new language. A previous Python or TypeScript day starts that pair with Rust. Opt in to `cycle` for Rust → shell → Python → TypeScript → Rust, starting with Rust and advancing only from a completed live daily code phase with attempts. Keep one language per session, the same duration and private seed stream. No change to Rust/shell inputs, IDs, tags, draw order or ordinary policy.
- Append track tags 9 and 10 and language-prefixed stable SHA-256 keys in schema 10. Encoding 3 stays byte-compatible. A direct migration preserves every receipt, chain, prior retirement and restored-profile restriction. Before upgrade, back up with the previous binary. Downgrade only by restoring that backup. Newer readers must not teach schema 9 to admit unknown data silently.
- Author separate plain, practice and reserved v1 files for each language. Python includes indented suites, quotes, `==`, `!=`, `>=`, `<=` and `**`; TypeScript includes `=>`, `?.`, `??`, `&&` and `||`. Preserve decoded spaces and embedded newlines. Use the same per-language coverage and leak checks, declared availability, full file digests and authorship as Rust/shell. Never run snippets or read private projects.
- [#126](https://github.com/cadence-typing/cadence/issues/126): give Progress a keyboard-accessible programming view with language, daily versus standalone mode and authored context. Present the real bounded horizon and retained sample, first-pass numerators/denominators, clean counts, timing exclusions, distinct sessions and middle half. Show sparse, no matching check, exhausted and restore-disabled states plainly. A finished comparison uses the existing matched-check verdict only. Never pool revisions, layouts, languages, drills or ordinary WPM. Read projections before practice, not on a key. Reuse one reducer, renderer and recorded key path at 60×18 and larger sizes. Avoid changing the pinned wire-v1 action list.

## Progress projection (#126)

At layout-bound startup pass the current catalogs for each shipped language in both modes to the existing startup writer. Reuse the training projection when identical. Record how many live sessions the SQL horizon visited, even if they cannot contribute. For each declared direction (including those with zero mixed evidence), group by authored context; show mixed, baseline, drill and later opportunities separately. Only `Lesson::compare` can supply a check verdict. Display numeric timing without treating a faster median alone as a gain. Keep the effective minimum and cap visible. Read the validated retirement set without opening a generation; count excluded IDs for that direction across modes because a retirement is global to this profile. A retirement is not a score or proof of exposure. A restored ledger disables new checks but does not erase history. No trend recomputation or catalog walk on navigation. Progress → `p` opens the prepared view even when daily programming is off. Left/right changes language or mode, up/down selects a context and pair, Esc returns. No live grant, settings write or practice start is possible from this view.

## Alternatives and evidence

Expanding `alternate` in place would silently change an opted-in schedule; duplicating the previous run from calendar parity would consume skipped days. Showing a global language speed trend would mix material and conceal corrected errors. Prefer explicit choice and transparent counts. Test all rotations including interruption, applied configuration, known and unknown revisions, real short sessions, disjoint check pairs, sparse and worse-accuracy cases, dark/light/high contrast, replay, migration and refusal. Publication is separately tracked by [#129](https://github.com/cadence-typing/cadence/issues/129).

## Decision log

2026-12-18 — Implemented in `c213203` after proof receipt `9f69039`. The [assurance notes](../TAUTEN.md) distinguish the completed proof gate from the post-proof pre-integration build failure. See the [release rehearsal](../../evidence/programming-languages/README.md) for adapter evidence. Release qualification and public availability remain separate under #129.

2026-12-18 — Accepted the #126 projection and keyboard path. Keep the existing training scope and proved comparison rather than derive a new trend from aggregate WPM. A separate integration branch uses the already-gated RC.5 language set until the RC.6 proof receipt is admitted.

2026-12-18 — Accepted under the owner’s default-acceptance rule. Preserve the existing Rust/shell experience, introduce four-language rotation separately, and keep Progress descriptive. RC.6 proof work may proceed in isolation; no integration into the RC.5 release line.
