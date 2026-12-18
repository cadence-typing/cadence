# Daily pair coaching · #107 / #113

Development evidence, not release qualification. [frames.txt](frames.txt) is the output on `1e99346e331b9daa33aba67c09f888c40a5b290b` of:

```sh
cargo test --offline --locked -p cadence --bin cadence scripted_sessions::coaching -- --nocapture --test-threads=1
```

The development binary still displays the workspace version RC.3. The published RC.3 binary has no pair coach. The test uses a virtual clock, two short seed exercises with real corpus IDs, normal reducer keys, real SQLite checkpoints and the startup writer. No recommendation, stage or victory is supplied. Captures use the shared 60×18 renderer. Numbers are test examples, not the owner's history.

- Two completed exercises miss and repair `n`. The first report selects `in` inside 5–8 letter words: 36/36 missed versus 14/46 for peers, no usable clean gap for `in`. The first 15-minute offer is inspected and not started.
- The five-minute no-keypad sessions miss and repair the interior `in` of medium words. After one baseline, 18 tries from one session do not earn a drill. After two baselines, one drill is offered. Its day has no follow-up. Two later checks on different words still miss all 36 attempts. The conclusion is **no improvement established**. Each session reopens the profile. A separate run interrupts a real words phase after 99 units and verifies zero check support on restart.
- Calibration during development: without startup wiring the first report was missing; matching the discarded word's incidental rank instead of its allocation left all 360 targets unavailable. The selector now records core-only turns. Simulating misses on `in` in *all* positions also produced other independently supported contexts and changed the recommendation. The test deliberately describes a more specific learner; the production ranking was not changed to keep a particular lesson selected.
- The trainer test `only_admissible_slots_change_and_a_spent_pool_returns_the_ordinary_plan` compares all slots against the frozen seed, checks a repeat draw, protected turns and fresh IDs, and exhausts the candidate pool. The ordinary pace test checks the actual lowered-pace turns. Other tests cover enrollment, wrap, chronological order, overlapping words and faster-but-less-accurate checks.
- Journey 01 adds a 60×18 sparse report and Escape before the existing start. Replay retains the original results apart from the new key hint, view digests and IDs/revisions for the extra events. The separate real PTY test on `dadd0dd` covers five and fifteen minutes with temporary homes. Its first byte predicate expected an uninterrupted `20 tries` in an incremental terminal diff. That failed; the PTY now waits on the contiguous sparse message, and the full replay frame checks the numbers.

The host supplies history membership, IDs, actual offsets, support, calendar and material matching. The [kernel receipts](../../docs/TAUTEN.md) do not prove any of those adapters or that coaching improves human performance. See also [storage, migration and allocation evidence](../transition-collection/README.md).
