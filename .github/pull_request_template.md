<!-- Link the issue: "Refs #N" for partial work, "Closes #N" when the agreed outcome is complete. -->

## What and why

## How it was verified

<!-- Commands run and their results. Say what you did not verify. -->

- [ ] `cargo tauten check` (`tauten.v2.toml`, tauten v2.0.3 — 0 errors, 0 warnings)
- [ ] `cargo tauten proofs` (or `./scripts/verify-lean.sh` — Laws I–VI axiom audit + `TautenMachine.Calibrate`, `failures=0`)
- [ ] `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- [ ] `CHANGELOG.md` updated for a user-visible change
- [ ] `tauten-persisted.lock` updated via `cargo tauten persisted --record` if persisted ADTs changed
