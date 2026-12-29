<!-- Link the issue: "Refs #N" for partial work, "Closes #N" when the agreed outcome is complete. -->

## What and why

## How it was verified

<!-- Commands run and their results. Say what you did not verify. -->

- [ ] `cargo tauten check` (Tauten v2.1.0 — 0 errors, 0 warnings, no new structure ratchet debt)
- [ ] `cargo tauten effects --no-extract --lock` after check, then `bash proofs/emit.sh` (no drift)
- [ ] `cargo tauten proofs` (or `./scripts/verify-lean.sh` — Laws I–VI and emitted bounds audited, `TautenMachine.Calibrate` with `failures=0`)
- [ ] `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- [ ] `CHANGELOG.md` updated for a user-visible change
- [ ] `tauten-persisted.lock` updated via `cargo tauten persisted --record` if persisted ADTs changed
