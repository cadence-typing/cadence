---
rfc: 2026-12-18-rc4-proof-budget
title: Apply the hosted proof watchdog adjustment to the pair coach
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-18
updated: 2026-12-18
issue: https://github.com/cadence-typing/cadence/issues/160
milestone: 0.1.0-rc.4
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Apply the hosted proof watchdog adjustment to the pair coach

## Proof obligations and limits

All existing claims, audit, drift and negative controls remain mandatory. No trainer, runtime deadline, proof tool or qualification decision changes. Require a complete hosted proof run, all ordinary checks and the independent tagged proof run. Neither partial progress nor a local receipt replaces a hosted pass.

## Decision log

2026-12-18 — Accepted under the owner's agent acceptance rule. [Run 50296590146](https://github.com/cadence-typing/cadence/actions/runs/50296590146) at `52fa6bb` started the 170th of 171 controls (`transition-faster-but-worse`, 14,033 seconds into the gate) and was cancelled at the 240-minute job limit. It never started `transition-overlap`. No successful result. Apply the same 330-minute hosted job limit as [#155](https://github.com/cadence-typing/cadence/issues/155) starting with RC.4, not only RC.5. This leaves 30 minutes below the runner ceiling, including room for the 181 controls on the word coach. No change to concurrency, command, pinned dependencies or outcome handling. A further timeout remains a failure.
