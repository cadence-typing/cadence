# RC.6 four-language rehearsal · #125, #126, #129

These are development checks, **not** the public upgrade or tagged qualification. The integrated code was `c213203` with 536 passing workspace tests, formatting, strict Clippy, boundary, Tauten and receipt verification. [Proof scope and the separate post-proof build failure](../../docs/TAUTEN.md). The initial built-binary tests failed on `unknown scenario coach-python` and the two-language settings range before integration.

## Daily selection and storage

`cargo test -p cadence --bin cadence daily_focus_comes -- --nocapture` uses a separate temporary SQLite profile per row. It repairs errors on the target in the mixed sessions. Repairs never become first-pass successes. No check is available to the synthetic startup; the next live writer/reducer run exercises actual durable grants and the test joins reached check IDs to receipts. Each run finishes with 900 seconds of active time, not 900 plus code.

| Language | Layout / pad | Pair | Sessions | Mixed misses / attempts | Peer attempts |
| --- | --- | --- | ---: | ---: | ---: |
| Rust | US / off | `::` | 3 | 22 / 22 | 20 |
| shell | UK / on | `${` | 6 | 33 / 33 | 20 |
| Python | UK / off | `==` | 6 | 23 / 23 | 70 |
| TypeScript | US / on | `=>` | 5 | 21 / 21 | 45 |

The examples are controlled errors, not a claim about teaching effectiveness. `cycle_reopens_in_order_and_never_expands_alternate` checks the four selections and wrap, an interruption before Python, skipped days, and both returns to Rust in Alternate. The standalone control compares ordinary plans across profiles with and without four additional coached sessions. All five durations with both keypad choices and all four languages preserve the session budget.

## 60 × 18

`daily_programming_matches_live_headless_and_replay_at_minimum_size` matches raw Today and first prompt frames, then replays against an independent profile. The original TypeScript settings hint clipped at `next ses`; the shortened cue fits. The duration lines include `Python · 0:36` (five minutes with keypad) and `TypeScript · 2:19` (fifteen without). `scoped_history_is_read_only_and_replays_at_minimum_size` visits all eight scopes and wraps to the identical starting frame. High contrast, current-layout isolation, restore, and the before/after exports are checked. The first Python calculation row has no matching stock and shows `No reserved set for this pair` rather than manufacturing a check. See also the [earlier populated Progress frames](../programming-progress/README.md).

## Reproduce with two isolated binaries

```sh
python3 evidence/programming-languages/compatibility.py "$RC5" "$RC6"
python3 evidence/programming-languages/upgrade.py "$RC5" "$RC6"
```

The first compares 100 matching snapshots, ten per duration per legacy language, from the same cold inputs. It compares all snapshot fields, including view digests. The second uses real PTYs with temporary homes. It checks whole exported session/ledger equality, twelve mixed transitions per language in this rehearsal, previous-reader refusal without damage, restore restrictions, protection of the previous database, rollback and re-upgrade. The negative run with two schema 9 binaries failed at the schema assertion as required. The initial PTY driver closed the master too early (SIGHUP); it now waits for the child. The separate storage test `language_upgrade_preserves_unscored_receipts_and_rejects_future_items` migrates a nonempty retirement ledger and refuses a mislabeled file. Repeat with the published RC.5 and the exact main RC.6 candidate before release.
