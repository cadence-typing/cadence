# Programming coach · RC.5 development evidence (#108, #115, #116, #124)

Local candidate `8746233373e8298162abc35f44d2fa6cdb8f91ab`, before the release version bump. The version in [these 60×18 captures](frames.txt) is the workspace version, **not** a claim about the public RC.3 build. All input is scripted against visible prompts in temporary profiles. No private history, trace of a reserved prompt, captured wrong keys or efficacy claim.

## Reproduce

```sh
cargo test --locked --offline -p cadence --bin cadence scripted_sessions::programming -- --nocapture
cargo test --locked --offline -p cadence --test code_delivery
cargo test --locked --offline -p cadence --test programming
./ci quality
./ci gate headless
./ci gate persistence-linux
./ci gate pty-linux
./ci gate corpus
./ci gate performance
```

- **Live, reopened profiles.** `programming::delivery` uses the startup writer, real SQLite, real deadlines driven by a virtual clock, prepared screens and the application reducer. It controls when answers are delivered; it does not measure OS input timing. Two mixed Rust packs with corrected `::` slips produce 41/41 misses vs 0/27 comparable attempts. Two baseline sessions open ten targets each. A drill interleaves contrast examples; the same-day revisit gets no check. Two sessions on the next day open ten later targets each. All 40 check IDs are distinct. With the scripted errors removed on the later day, 20/20 misses become 0/20. The baseline has no clean gaps, so there is **no speed conclusion**. `trainer/tests/code_history.rs` and the kernel tests cover the guard and incompatible evidence separately.
- **Daily, not extra time.** Rust/US without keypad and shell/UK with keypad use actual daily histories. `::` reaches 22 misses and 20 peer attempts in three sessions; `${` reaches 33 and 20 in six. Each next live session completes in 900 active seconds and opens ten targets. The test resolves reached check IDs against successful retirements and excludes unrelated prompts from mixed support. Shown includes partially reached exercises; it is not an earned count. An eighth-session probe and ordinary isolation have separate paired-profile tests.
- **Authority.** The live tests hold back an actual committed answer across a prompt boundary, abort, replay both stale outcomes after restart, duplicate an exact answer, refuse a request, and restore a backup. Delivering every remaining baseline grant at the exact phase deadline exhausts the available stock without awarding a baseline. Later practice still opens; it cannot relabel a practice example as a check. `retirement::commit_boundary` kills an actual writer on both sides of commit. The mapped `CodeRetirement` model explored 1,806 states and six faulty configurations violated their named invariants. This is not a refinement proof of the writer or terminal.
- **Replay.** Raw Today and prompt text agree before normalization at 60×18 for a five-minute light Rust routine without keypad and a fifteen-minute terminal-theme shell routine with keypad. Interrupting in the code phase produces an unfinished session and no rotation. Three independently populated profiles agree on a measured drill; replay with cold history must diverge. A synthetic check instead shows the explicit fallback, leaving the next live generation at one and the exclusion set empty. The deterministic driver cannot issue live grants.
- **Verification.** 530 workspace tests passed, plus strict Clippy, formatting, perf compilation, Tauten check, boundary and verify. The pinned proof record remains the one from `c278e6f` (97 claims; 204 source mutants killed); it covers the kernel, not the adapters, calendar or examples. The 12 refreshed recordings changed view digests only; both tamper controls diverged at the expected lines (17 and 15).

Docker quality/TLC, corpus (336 coaching examples), headless, seven persistence campaigns and six PTYs passed, including the double-apply, raw-mode and missing-binary controls. The ordinary performance workload (`performance.json`) recorded 12,000 keys, 26,447 reducer samples, p99 reducer 106 µs, p99 input-to-frame 297 µs, peak RSS 21,790,720 B, and 657/657 saves. This is not a measurement of programming throughput. The busy-loop control (`performance-calibration.json`) failed as required at 5.023751 ms against 1 ms.

## Upgrade rehearsal

`python3 evidence/programming-coach/upgrade.py OLD NEW` opens both executables with real PTYs in a disposable HOME. [Result](upgrade.txt) from the schema 8 rehearsal build `e17aadd` (`ca8cce46afae6d99e592a17ded2b8434886336f9bcc19341a33d8081de4106d5`) and schema 9 debug build `8746233` (`d787827f0529235a34f0f9ade5b99cb72cb4c11d5460c20ce19e5e068bf9c7d5`). First attempt stopped on the correct refusal to overwrite `.previous` on the second restore. The test now asserts that refusal, checks the database again and archives the retained file before retrying. Repeat with public RC.4 and the actual candidate for #128. This is not a release receipt.
