---
rfc: 2026-12-16-serde-refresh
title: Refresh the locked JSON reader and Serde family
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-16
updated: 2026-12-16
issue: https://github.com/cadence-typing/cadence/issues/120
milestone: 0.1.0-rc.3
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Refresh the locked JSON reader and Serde family

## Decision and checks

The 2026-12-16 `./ci quality` run refused `serde_json` 1.0.151 (RUSTSEC-2026-0649, -0650, -0659) and yanked `serde`, `serde_core` and `serde_derive` 1.0.229. Update the lock to JSON 1.0.157 and Serde 1.0.230 under the existing requirements. This is dependency maintenance by Cadence maintainers, not an assertion of exploitability. Do not relax auditing or broadly refresh unrelated crates.

No kernel dependency, policy, schema, exported field or wire change. Treat parsing and encoding as tested adapters. Check lock scope, licence and advisory results against a fresh prepared cache, storage round trips, frame captures and request replay. Do not accept changed scoring or storage results by regenerating a trace. A failed gate blocks qualification, not an invitation to ignore the advisory.

## Decision log

2026-12-16 — Accepted under agent default, [#120](https://github.com/cadence-typing/cadence/issues/120). Keep the [dependency policy](../dependencies.md) intact. No unresolved design blocker.

2026-12-16 — `170a3e0` changed only the four locked versions and checksums. After `./ci prepare`, offline quality, headless and persistence gates passed without an advisory exception. Re-recorded journeys change presentation, build IDs and the startup view digest, not score counters.
