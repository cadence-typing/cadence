---
rfc: 2026-12-18-hosted-proof-budget
title: Hosted proof job budget for programming previews
status: accepted
implementation: in-progress
authors: [astra]
created: 2026-12-18
updated: 2026-12-18
issue: https://github.com/cadence-typing/cadence/issues/155
milestone: 0.1.0-rc.5
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Hosted proof job budget for programming previews

## Assurance boundary

No Rust decision, release admission predicate or model changes. Keep the exact pinned toolchain and serial proof command, all extraction, drift, build, axiom and negative controls. Require every named mutant to break its claim and the job to finish successfully. A cancelled or timed-out job is still not evidence. No change to writer, input latency, test, or performance budgets. Inspect the workflow diff and require a full hosted proof run and an independent tagged run before publication.

## Decision

[#106](https://github.com/cadence-typing/cadence/issues/106) set a 240-minute watchdog based on 143.5 minutes for 159 mutants. [Run 50022709087](https://github.com/cadence-typing/cadence/actions/runs/50022709087) later took over 183 minutes including setup. By 16:05 UTC [run 50296590146](https://github.com/cadence-typing/cadence/actions/runs/50296590146) with 171 mutants had already run over 208 minutes. That is a lower bound, not a pass. Simple scaling suggests roughly 248–253 minutes for 204–208 controls at that pace. Individual machines vary.

Set the GitHub-hosted job watchdog to **330 minutes** from RC.5. This allows about 30% margin over that projection, with a 30-minute gap below the 360-minute hosted limit. Preserve the smaller existing timeouts on other jobs. Do not remove controls or shard the proof command for this change: both would require a separate evidence review. Past runs retain their original budgets and outcomes. A failure on an earlier PR still needs a complete passing replacement, never an inferred result. Tags remain immutable.

## Decision log

2026-12-18 — Accepted under the owner’s agent acceptance rule. A bounded scheduler adjustment is preferable to risking a partial calibration on a non-reusable tag. Applies only to the Cadence workflow; no shared infrastructure changes.
