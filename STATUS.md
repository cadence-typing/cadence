# Cadence implementation and feedback-build status

`0.1.0-rc.5` is an **unsigned, unpromoted development bundle**, not a
P8-qualified release: promotion to `0.1.0` needs authorized signing (#13),
the shared Buildbot recovery gate (#14) and the owner's real-terminal
journey (#98). Earlier commit messages overstated P0–P2 completion: passing tests,
ASCII filtering, and documentation of intended proofs did not discharge the
handover's proof, vocabulary-vetting, adaptation, or qualification obligations.
This ledger supersedes those completion claims; the original handover stays
unchanged in `docs/01-*` through `docs/10-*` and `MANIFEST.sha256`.

## rc.4 · Transition storage and compatibility

- #112: the schema 8 reader admits canonical encoding 2 on the words track. Migration changes the reader version only, not any schema 7 payload, score, digest or chain. `core/tests/word_pairs.rs` checks the fixed encoding 1 bytes, all roles and exclusions, corruption and the target bound (166,931 bytes for the 4,095-row repeated-letter fixture; not a universal byte limit). `data::tests::word_pairs` covers migration, replay, mixed export, backup, restore and refusal of damaged data. The six persistence campaigns and double-fold negative control passed; all twelve headless journeys and both divergence controls passed. No inference from legacy totals.
- #112 `core::word_window` and `ProgressStore::visit_word_samples`: typed, ordered one-bucket window, newest 100 opportunities, separate clean support, lower quartiles. Tests compare incremental and streamed rebuild after reopening, including 125 observations across two sessions, exact retries, a legacy chunk, stale keys and eviction. `engine/tests/word_pair_cost.rs` on x86-64 reserved 196,560 bytes once and allocated nothing during 4,095 appends. Full-width ID/gap fixture encoded to 297,984 bytes; not a universal byte bound or an end-to-end latency result. Tested plumbing, no new proof claim.
- #112 live collector `9953fa6` and streaming digest `1c0a143`: `learning_evidence/word_pairs` covers corrections (`cat`: 2/3 first-pass, 3/4 attempts, both transitions missed), timing, boundaries and actual substituted IDs. Eight-session reopen and pack isolation passed. On x86-64, `word_pair_cost` measured a peak 496 allocated bytes on non-closing keys at both 100 and 4,095 units; closing the exercise allocated 12,595 and 256,290 bytes respectively, down from 82,219 and 3,124,782. Streaming digest and checkpoint clone add no allocation for the pair rows. 465 host tests, strict Clippy, Tauten, verify and Docker quality/TLC, persistence, PTY and headless passed. Temporary live PTY upgrade from public RC.3 preserved the old session, wrote an encoding 2 exercise, verified older-reader refusal and restored the original records using RC.3.
- Before a schema 8 build first opens a real profile, use the **previous** release's `cadence backup --output PATH` and retain that file. Older readers refuse schema 8. Downgrade by restoring the pre-upgrade backup, never by editing `schema_info`. See #113 below for the integrated reader and planner. Not a release.

## rc.4 · Pair coach (#127 release qualification tracked separately)

| Tracking | Implementation and evidence |
|---|---|
| #107, #111 | `crates/kernel/src/transition.rs`: first-encounter observations, eligibility, exact excess, stable selection and later checks. `crates/kernel/tests/transition.rs`: six boundary tests. `Proofs/Transition.lean`: five exact and totality pairs, twelve new source mutants. Full pinned gate on `1b98890`: 85/85 claims proved, 171 mutants killed, Tauten and verify passed. `Learning::first_attempt` now calls `observe` (#112). History and planning callers follow in #113. Public exit: #127. |
| #113 · comparison adapters | `c0c398e`, `93819f1`, `88e0186`: `ProgressStore::visit_recent_words` selects by learner age and visits in durable order. `WordMeasurement::accepts_live` binds full identities with `transition::eligible`. `OrdinaryContext::comparisons` excludes all retained occurrences of the candidate, then `trainer::coaching::recommend` uses `signal` and `prefer`. Direct-scan differential, separate support and exact policy thresholds, rollback ordering, changed provenance, incomplete and mixed-scope negatives. 471 workspace tests (the two history cases also ran separately), strict Clippy, Tauten, boundary and verify passed. Tested adapters only; context extraction, startup wiring, lessons and UI remain open. |
| #113 · lesson evidence and presentation | `9e25257` carries an actual served word-relative designation, `4f95c01` partitions labelled check evidence from ordinary support and calls `verdict`, `6917ec8` adds `c` from Today and Progress when a report is attached. Esc keeps ordinary words; Enter on an offered lesson exchanges only prepared words, restoring ordinary exercises on the first wrap. 477 host tests, Clippy, Tauten, boundary and verify passed. Includes 60×18 terminal/light/dark buffers, later-day, exposure, lower-accuracy and interrupted-target negatives. Tests supply the plan; no live recommendation before the #134 proof gate and startup wiring. |
| #113 · kernel | `crates/kernel/src/word_coach.rs`, three boundary tests and `Proofs/WordCoach.lean`: exact and total context, stage and slot theorems. Full pinned gate on `0a01865`: 88/88 claims proved, 181 mutants killed including ten new ones. Planner and UI remain separate obligations. |
| #107, #113 · daily integration | `1e99346`, `dadd0dd`: startup writer → measured context → seeded alternative → explicit `c` offer. All 484 workspace tests passed, including both 60×18 PTY budgets; formatting, strict Clippy, Tauten, boundary, verify, Docker quality/TLC, replay (12 journeys and both tamper controls), PTY and persistence passed. [Frames and calibration](evidence/daily-pair/README.md) show an interrupted check earning nothing, two baselines, one drill and two later checks with no gain. Scope: host adapters tested, kernel decisions proved, learning effectiveness unestablished; public release tracked by #127. |
| #113 · seeded replay | `b5a95de`: [measured replay](evidence/daily-pair/README.md) at 5 and 15 minutes, raw 60×18 frames, re-seeded history and a required cold-profile divergence. 485 workspace tests. |
| #108, #124 | [Daily programming amendment](docs/rfcs/2026-12-16-adaptive-code-practice.md): two minutes within fifteen, separate accuracy and history. Adaptive sessions implemented on the RC.5 branch; main integration and publication pending. Public exits: #128 (Rust and shell), #129 (Python, TypeScript and progress). |

## RC.6 · four languages and scoped Progress (#129 release qualification tracked separately)

- `c213203` integrated #125 and #126. [Host and upgrade evidence](evidence/programming-languages/README.md) includes four real daily coaching signals, 536 workspace tests and the two-profile downgrade procedure. Previous entries below describe the earlier development stages.

- #125, #126 · `f140067` and receipt `9f69039`: [97 proved claims, 208 mutants and wrapper failure](docs/TAUTEN.md). Schema 10 appends two track tags, keeps encoding 3 and the schema 9 ledger. `programming/cycle`, `delivery/daily`, `delivery/replay`, built-binary programming tests and [upgrade journey](evidence/programming-languages/upgrade.py) exercise actual catalog, phase, CLI, SQLite and renderer adapters. Rust/shell Alternate remains distinct from Cycle. A rehearsal using schema 9 in both slots correctly failed on the expected schema change. Development PTYs with the schema 10 reader passed; #129 still requires the previous **public** release and exact main.

- #126 · `History::report` → startup `code_progress` → read-only `Pages` → Progress `p`. [Evidence](evidence/programming-progress/README.md): 60×18 replay, UK/US and daily/standalone separation, first-pass and timing exclusions, restore, no new ledger entries, quicker-but-less-accurate control. Tested over the RC.5 languages, not yet the #125 runtime extension. No new score or comparison rule.

- #125 `d965eb6` ([decision](docs/rfcs/2026-12-18-programming-languages.md)): 150 plain examples per new language, Python 39 practice / 60 baseline / 60 later, TypeScript 32 / 40 / 40. Each of ten new directions has at least 20 matched IDs on each side in one context. [Coverage](corpus/coach-coverage-v1.tsv) also marks unsupported contexts. Existing Rust and shell banks are byte-identical. Six offline code-corpus tests and Docker corpus passed. The first concurrent Docker quality attempt reported four writer `StartupTimeout` failures; unchanged rerun passed including TLC and 29 Python tests. No timeout was raised. No new language selection is wired by this corpus slice; the expanded kernel requires its own gate.

## rc.5 · Programming practice (#128 release qualification tracked separately)

- #158: the first `./ci qualify` on `714935d` stopped before candidate creation: `no SUPPORTED_SCHEMA in crates/data/src/schema.rs`. The alias was not a decimal literal. `candidate_can_read_the_current_workspace_schema` reproduced this on the real checkout. Keep the supported version readable separately from the permanent schema 9 ledger boundary; no schema, migration or gate policy changed. Require a fresh candidate, not a resume.
- #155: [hosted proof watchdog](docs/rfcs/2026-12-18-hosted-proof-budget.md) set to 330 minutes for 204–208 serial controls. The job must still finish successfully; no change to the gate command, toolchain, receipt, negative controls or product deadlines.

Schema 9 is a one-way upgrade. Use the previous release's `cadence backup --output ~/cadence-before-code.sqlite3` before the first open. Keep the file for rollback. Restoring in a schema 9 build keeps practice available but permanently disables fresh reserved checks in that profile.

- #115, #116, #124 `3556d2f`, `3cb5b55`, `8746233`: startup scopes, sealed proposals, reducer/worker delivery and separate review. [Temporary-profile evidence](evidence/programming-coach/README.md) covers both daily languages, a later-day Rust comparison, synthetic replay, exact deadline, exhaustion and rollback. 530 workspace tests, strict Clippy, formatting, perf compilation, Tauten, boundary and verify passed at `8746233`. The following entries record earlier component snapshots, not current limitations.

- #115, #116, #124 `f08ff12` (integration `d44ab70`): bounded code projection, comparison and lesson reader. `trainer/tests/code_history.rs` exercises current-bank IDs and actual offsets, every final digest byte, evictions, distinct check identities, chronology and role isolation. In `scripted_sessions::programming` two real mixed Rust packs with corrected `::` misses yield that direction; shell `${` after two packs has 30 misses but only 16 peers, correctly *no* recommendation. The third supplies enough peers. 523 workspace tests, strict Clippy, Tauten, verify, boundary and Docker quality/TLC, headless and persistence including controls passed. Not evidence of live delivery.

- #116, #124 `a727761`, `47f57ec`: explicit `--coach` on built-in packs, one programming track for the entire duration, mixed sample only. Tests drive both real 60×18 PTYs, headless captures, scored snapshots, replay, invalid CLI before opening storage, and saving Rust then Off across restarts. Paired profiles played seven ordinary sessions, only one played both extra coached packs with corrected errors, then identical eighth-session prompts (including probe), goals and focus. The first test expected storage tags rather than wire labels; terminal colour mode required matching words across cursor movements. 519 workspace tests, Clippy, Tauten, boundary, verify and Docker quality/TLC, headless, persistence and six PTYs with controls passed. No adaptive display claim.

- #116 collection `a2702ca`, integrated `f6c4b71`: schema 9 encoding 3 records reached snippet identities, full revisions and ordered outcomes, not text. `core/tests/code_pairs.rs` covers role and direction, streaming digest, bounds, malformed payloads and incompatible tracks. `scripted_sessions::programming` reopens real mixed exercises and checks the shipped identity, attempts, clean gaps and misses. 514 workspace tests, strict Clippy, Tauten, boundary, verify, Docker quality/TLC, headless, persistence and PTY with negative controls passed. This is collection, not an adaptive history reader or fresh check.

- #116, #124: `626c03a`, integrated `d39c1a4`. `session.programming` defaults off. Rust, shell and alternating mixed samples use practice-only indexed draws, their own track, no ordinary skill updates, no extra time. 511 host tests before merging the measured replay test. `scripted_sessions::programming` checks all 20 CLI duration/keypad/language combinations, SQLite restart, synthetic exclusion, interruption, reversed calendar order and all eight tracks after a due probe. The first pack assertion omitted the existing closing review; the corrected test checks exactly prose plus review. The settings rendering test now checks both high contrast and programming by key. The example config initially repeated `[session]`; generation now groups settings. Re-recorded all 12 journeys from their requests: only view digests changed. Docker quality/TLC, replay and both controls, persistence and PTY campaigns with controls passed on the integration. No claim of adaptive targeting or fresh check display yet.

- #115 `5cc55f7`, **tested delivery adapters**, not a mapped live display. `app/tests/code_delivery.rs` uses the actual bank, owner stream, single writer and SQLite transaction. Three tests cover busy slot, lost/replayed receipt, every owner field on both outcomes, abort, restart with no scores, foreign mode and foreign permit. 508 workspace tests, strict Clippy, Tauten, boundary, verify, Docker quality/TLC, 12 headless journeys, seven persistence campaigns, five PTYs and their negative controls passed. Startup must construct one stream per fresh writer run; commit truth, live display routing and the no-wrap rule still require host evidence.

- #115 storage (`9e9ccec`), **tested adapter only**, for RC.5, not RC.4. `ProgressStore::{begin_checks,retire}` uses a database nonce, checked durable generation, session, per-run ordinal, stable item and two complete digests. The one-use ledger is independent of score rows. Restore invalidates fresh checks in the staged copy, including schema 8 sources. `data::tests::retirement` covers conflicting owners, exact retries, restart, generation exhaustion, corruption and backup/export. `app/tests/persistence/retirement.rs` aborts the real store before commit and after commit before reply. Only the latter retains the item; the session number alone never restores permission. No reducer, runtime display or mapped model claimed by this slice.
- Host at `9e9ccec`: 489 workspace tests, formatting, strict Clippy (including the fault-enabled campaign), Tauten, boundary and verify passed. During development the new integration module initially failed to resolve until its test path was explicit. An intermediate host workspace run also recorded a 900 vs 0 byte differential in `word_pair_cost`. It did not reproduce in 20 isolated reruns or the two subsequent workspace runs. Cause unestablished; no change to the measurement or its assertions.

- #115 indexed selection: `trainer::packs::bank::Bank::{occurrences,practice,check_candidates}` calls the proved predicates in `code_coach`. `bank/tests/selection.rs` compares every shipped decoded pair against an independent scan, including overlap and arrow fixtures, seeded ticket consumption, zero/limited prefixes, exhausted families, check roles, retirement and later-day gates. 467 workspace tests, Clippy, Tauten, boundary and verify passed. Returns metadata, not permission to display. Runtime delivery remains separate.

- #115 / #124 kernel only: `34c8ad0` and `c278e6f`. Pinned gate on `c278e6f257b97d56dcd5522328c4521014fa25bb`: 97/97 claims proved, 242 distinct theorems, all 204 mutants killed. `Proofs/CodeCoach.lean` and `Proofs/DailyCode.lean` cover the local decisions, including the 120-second code template inside 900 seconds with keypad. The budget tests compose with `plan::allocate` across 6,004 combinations. After dependency merge: 460 workspace tests, strict Clippy, Tauten, boundary and verify passed. Not a claim of product integration, durability or publication.

- #114: `corpus/coach-*-v1.tsv` holds 86 practice and 250 reserved snippets for Rust and shell. [Coverage](corpus/coach-coverage-v1.tsv) counts distinct IDs and decoded opportunities separately; each of twelve declared pairs has at least one context with 20 matched IDs per reserved role. Counts overlap between targets; the available stock shrinks with use. Undeclared pairs are unavailable for checks. Shapes and bands are screening tools, not a claim of equal difficulty.
- `./ci gate corpus` runs `tools/corpus/check_code.py`; `tools/test_code_corpus.py` exercises mutations of real data and fixtures. The two plain pack files are unchanged. No runtime selection, freshness or learning claim: #115, #116 and #124 still required before #128.

- #115 `models/CodeRetirement.tla`: **model-checked**, mapped in `3cb5b55` for one stable snippet and three competing request identities. `./ci gate model` explored 1,806 distinct states and killed the six named faults (early display, duplicate grant, stale success, stale refusal, replay, lost retirement on restart). Production symbols and runtime tests resolve in the living registry. This does not prove the writer, database or display implementation.

## rc.3 · 2026-12-18

[Release tracker #123](https://github.com/cadence-typing/cadence/issues/123) records the candidate and publication checks. The following evidence is for the changes since rc.2, not stable-release qualification. No change to schema 7 or trainer policy v5.

| Tracking | Implementation and evidence |
|---|---|
| #109, #110 | `129d71c`: before the fix the full-keypad eight-session journey had no baseline or probe, and the due-probe pack failed single-track validation. `scripted_sessions` now exercises reopening, corrected letter/operator misses, due words, both pack endings, all three pack kinds and a full-slice probe. `data::tests::daily` checks mixed layouts, modes, synthetic runs and permanent exposure. Tested mapping to existing `same_basis`, `pace::decide` and `benchmark::due`; no new kernel theorem. |
| #117, #119 | `292afd3`: shared dark/light palette, compact phase location and accuracy-first review. `theme_boundary`, 60×18 and 100×32 golden frames, 12 headless replays and the Linux PTY gate passed. [Pages deployed `b2816e5`](https://github.com/cadence-typing/cadence-typing.github.io/actions/runs/50019441112). Live Chrome at 1252 and 375 px: homepage and install anchor rendered, no horizontal overflow at 375 px. Served installer SHA-256 matched `install.sh` at `1919d55`. |
| #120 | `170a3e0`: scoped Serde lock refresh. Initial quality failed on three JSON advisories and yanked 1.0.229 crates. With the refreshed cache `./ci quality`, `./ci gate headless`, `persistence-linux`, `pty-linux` and `verify` passed, including negative calibrations where defined. The verify result is for the unchanged kernel (80 claims at `7c53fc7a`), **not** the separate #118 layer-manifest candidate. |
| #118 | [Layer enforcement](rfcs/2026-12-16-enforced-layers.md): `6c342d4` (layer declarations) and `b01d8d9` (exact graph). Real TAU-T004 and conditional renamed-edge negatives rejected. Adapter diagnostics fixed, 442 workspace tests passed. TAU-R003 rejected the stale record. The first run at `6c342d4` used the wrong runner and was stopped; no results reused. At `ecdb2cc`, pinned 0.2.0 extraction, drift, build, audit and 159 mutants passed (80/80 claims proved), as did the [independent CI proof gate](https://github.com/cadence-typing/cadence/actions/runs/49920323885). Fresh-target 0.10.0 check, exact boundary, Docker verify, quality and headless passed with the new receipt. The layer rules are checked, not Lean theorems. |
| #107, #108 | [Personal transitions](rfcs/2026-12-16-personal-transition-coaching.md) and [adaptive code practice](rfcs/2026-12-16-adaptive-code-practice.md) are accepted designs, not shipped modes. |

## Try the feedback binary

Linux x86_64, including WSL2; at least 60×18 cells, no Nerd Font required.
Download the versioned tarball and `SHA256SUMS` from the matching GitHub
prerelease. Check `sha256sum --check SHA256SUMS` for the files downloaded,
extract the archive, then run `./cadence` inside it. The archive contains the
same executable as the standalone `cadence-linux-x86_64` asset, plus notices.
Checksums detect byte changes; they are **not signatures**.

```sh
cadence
cadence --minutes 5 --track numpad
cadence --minutes 5 --track words --seed 42
cadence --text-size normal    # auto (default), large, or normal
cadence --theme light         # dark (default), light, or terminal
cadence --pack code-rust --minutes 5   # or code-shell, or an imported pack
cadence import /absolute/notes.txt --name notes [--dry-run]
cadence packs
cadence config check
cadence --profile-dir /absolute/private/profile
cadence backup --output /absolute/new-backup.sqlite3
cadence export --output /absolute/new-progress.json
```

Enter starts/continues and submits numpad entries. Esc pauses and opens the
practice controls (Esc/Enter resume, `e` ends the session and shows the
review); losing terminal focus or pasting pauses the same way, and a paste
inserts nothing. F2 cycles Auto → Large → Normal. Ctrl-C during practice ends
the session and shows the review (saved as unfinished); on the review, Enter
saves and exits after the final acknowledgement and prints a one-line recap.
On the start screen `q` or Ctrl-C quits without recording anything. A save
not acknowledged within 2 seconds pauses practice ("Saving is slow; the clock
is stopped") and resumes by itself when it completes. A save failure pauses practice: `r` retries; an explicit
unsuccessful exit retains only acknowledged progress. Final flush has a
10-second watchdog and returns non-success rather than hanging or claiming a
save without an acknowledgement. The normal profile is
`$XDG_DATA_HOME/cadence`, falling back to `~/.local/share/cadence`; relative XDG
values are ignored. Backup/export refuse to overwrite an existing destination.

The default plan allocates 900 seconds, all typed: since alpha.7 the last
60 seconds are a closing review that retypes the session's misses (its own
`review` row, kept out of the headline). The phase clock starts on its first
content key. Ordinary hesitation remains in active time; explicit pauses and
inter-phase screens do not. Prepared exercise lists cycle until the deadline,
and every repeat is labelled ("again", "due review", "repeat: word",
"repeat · list restarted"; a prose passage typed within the no-repeat window
reads "repeat"). Every phase except prose is adaptive (below); prose is
deliberately untargeted and says so.
Numpad practice uses the whole keypad by default (since rc.2, #101): each
cycle of ten entries serves 3 digit groups, 2 decimals, 1 signed entry, 3
operations (`12+7`) and 1 chain (`6*3/2`); `content.numpad_operators = false`
keeps digits and decimals. Numpad strings preserve leading zeros, are never
evaluated and require Enter; physical-keypad origin is unverified: a `+`
typed on the main row during a numpad phase is recorded in the numpad lane,
as a main-row `7` is. Since beta.3 a first run asks the layout, numpad and length;
settings live in `$XDG_CONFIG_HOME/cadence/config.toml` (`cadence config
check`), are edited in the app with `s`, and a layout change starts a
separate history for symbols. Outside practice Tab moves between Today,
Train, Numpad and Progress; `?` lists every key. `cadence import` and
`cadence --pack` practise your own text or the shipped Rust and shell
packs, never compared with standard scores. Benchmark qualification
remains unclaimed.

Progress is cumulative local SQLite data: correction history, separate track
counts, exact durations, and last acknowledged checkpoint survive reopening.
After a kill, reopening reports interrupted/partial history. It does **not**
resume a mid-word exercise or claim an uninterrupted timing trial. Store schema
2 safely refuses a populated historical draft schema 1 rather than inventing
measurements or resetting it. Keep that file and use a new explicit profile
for feedback if such a draft database exists.

## rc.1 evidence you can count once, gates you can rerun

[RFC: append-only observation chunks](docs/rfcs/2026-11-26-observation-chunks.md),
[RFC: protocol proofs as kernel machines](docs/rfcs/2026-11-26-protocol-proofs-as-kernel-machines.md),
[decision 0009](docs/decisions/0009-lean-for-verus-and-tlaps.md).

- **Observation chunks (#11).** Schema 7 stores learning evidence as
  append-only chunks (database triggers refuse `UPDATE` and `DELETE`); a
  checkpoint carries only the chunks after the last acknowledgement and
  names them by watermark and hash chain; admission is the proved
  `chunks::admit`. Rows written per checkpoint are constant in session
  length (asserted over 40 checkpoints); a lost acknowledgement and retry
  store each chunk once; `doctor --rebuild-derived` recomputes the totals.
- **Kernel machines (#89, #90, #91).** The save protocol (`save::step`),
  the session lifecycle, request admission, worker results, barriers and the
  due-review FIFO carry invariants proved for every reachable state by
  induction over steps (`Tauten.Machine.rinv_of_step`). The assurance
  manifest (`assurance/claims.toml`) binds every handover claim to its
  theorems, models and tests; see the generated table in
  [docs/TAUTEN.md](docs/TAUTEN.md).
- **Persistence campaigns (#88).** The real binary is killed (test-only
  fault hooks, compiled out of release builds) before every statement of
  every checkpoint transaction, before each commit, after each commit before
  its acknowledgement, and at every migration step from schemas 3 to 6;
  newer schema, held lock, unwritable directory, truncated file and full
  disk each end in a named diagnostic. **These are process-crash tests, not
  proof of power-loss safety.**
- **Performance (#15).** `cargo xtask gate performance` measured, on one
  recorded machine (AMD Ryzen 9 9950X3D, WSL2 kernel 6.18, release build,
  12,000 keys of the daily plan with background saves): reducer p99 65 µs
  (budget 1 ms), frame p99 at 120x40 100 µs (8 ms), input-to-frame p99
  175 µs (33 ms, terminal I/O excluded), peak RSS 17 MB under a
  10,000-result storm. **These are measurements on one machine, not a
  hardware promise.**
- **Gates and receipts (#92, #93, #94).** A real-PTY suite, a fresh-home
  offline install with tamper and wrong-architecture rejection, and
  `./ci qualify|status|resume` with a receipt per gate attempt; admission is
  an exact set comparison, and local receipts cannot promote a bundle.

Limits: `wsl-terminal` (owner, #98) and `buildbot-recovery` (blocked, #14)
never pass locally; nothing here is signed (#13).

## Beta.3 settings, layout and your own text

[RFC: configuration, keyboard layout and the settings surface](docs/rfcs/2026-11-26-configuration-layout-and-settings.md),
[RFC: local imports and code practice](docs/rfcs/2026-11-26-local-imports-and-code-practice.md).

- **Settings.** A typed, validated `config.toml`; first-run setup; an
  in-app overlay whose writes are acknowledged, atomic and never clobber
  an external edit; when each setting applies is the proved
  `settings::takes_effect` (a score-affecting setting never applies now).
  Theme files, high contrast without colour, a numeric key guide.
- **Layout.** Schema 6 records each session's layout and content class;
  the proved `comparison::same_basis` keeps every comparison (review,
  start-screen recap, Progress) within one layout, content class and live
  provenance.
- **Destinations.** Today, Train, Numpad, Progress and help from one typed
  command table that drives dispatch, hints and headless validation.
- **Your text.** A bounded, sanitising importer and pack sessions (imported
  text, shipped Rust and shell), kept out of pace, probes, the learner
  model, the ladder and comparisons.
- **Worker results** (settings, history) pass the proved `ticket::admit`;
  `WorkerResults.tla` models them.

Limits: themes and settings are checked on a few terminals only (P6);
whether code practice transfers to real coding speed is not claimed.

## Beta.2 a headless driver with replay

[RFC: headless driver and replay](docs/rfcs/2026-11-26-headless-driver-and-replay.md).

- **Headless driver.** `cadence headless --stdio|--script` runs the same
  reducer and renderer as the terminal app over NDJSON; repeated request ids
  never apply twice, reused or expired ids and stale revisions are refused
  with stable codes, and its sessions are stored as synthetic, never in
  history or comparisons.
- **Barriers and capture.** Causal barriers wait for every descendant job;
  durable barriers for the save acknowledgement past the captured watermark.
  `capture` returns cells, styles, renditions and cursor from the live
  painter; golden frames pin six screens.
- **Trace and replay.** `--record` traces seal practice text by digest;
  `cadence replay --read-only` reports the first diverging line and field.
  Six journeys replay in CI.

Limits: replay equivalence (VR-01) is tested, not proved; the barrier and
stream models are bounded TLC checks.

## Beta.1 pace goals, transfer probes and a vetted word pack

[RFC: pace targets and benchmark probes](docs/rfcs/2026-11-26-pace-targets-and-benchmark-probes.md),
[decision 0006: word vetting](docs/decisions/0006-word-vetting.md).

- **Pace goals.** Each typing track has a suggested pace (correct units per
  minute; digits per minute on the numpad), starting from the median of its
  qualifying blocks. It rises by at most 3% after enough clean blocks from
  enough sessions and falls by at most 5% after a block below 95%, by the
  proved `pace::decide`. A lowered words goal draws half the next session's
  target words from the most familiar band. Goals show on the start screen
  and the results; nothing on the practice screen moves.
- **Transfer probes.** After every seventh completed session with prose, the
  first 120 s of prose is a probe on a passage this profile has never seen,
  from 60 purpose-written passages in strata classes. Its result is a
  separate row, compared only with the previous comparable probe; a paused,
  early-ended, pasted-into or synthetic probe is stored and marked not
  comparable. Probes never count toward the headline.
- **Vetted word pack.** 22,000 dictionary words (SCOWL), without
  abbreviations, profanity or reviewed slurs; ids of kept words unchanged.
- **Schema 5**: pace targets, probes and session provenance. Back up before
  downgrading: alpha.7 refuses a schema-5 profile.

Limits: whether a pace goal or a probe helps anyone improve is an empirical
question and is not claimed; probe comparisons need several probes.

## Alpha.7 deliberate practice in every phase

[RFC: deliberate practice in every phase](docs/rfcs/2026-11-26-deliberate-practice-in-every-phase.md).

- **Warm-up** serves retention checks (due words above the first ladder
  rung) and says how many; a warm-up miss returns in the words phase.
- **Number row and numpad** each have their own focus digits and digit
  transitions from their own evidence and baseline (policy v3); since rc.2
  the numpad group also holds `+ - * /` and digit/operator pairs (policy v5,
  four numpad focus skills; operators only when the session serves them,
  the proved `keypad::focus_admissible`), and a targeted entry keeps its
  scheduled family (the proved `keypad::carries`); two of
  every three prepared entries contain a focus skill; a missed entry returns
  once, at least two entries later in the same phase ("again").
- **Words**: a target word does not recur within four exercises.
- **Prose** stays untargeted (its passages never read the learner model) but
  feeds the loop: a slip in a pack word is a word outcome, enters the ladder
  and this session's closing review.
- **Closing review**: a typed, clocked last phase serving the session's
  misses in order, then extra words ("no misses left · extra words"). Its
  figures are a separate row, excluded from the headline and from
  like-for-like comparisons; ending during it still records the session as
  completed (`session::settle`, `Session.review_phase_keeps_completed`;
  `SessionFlow.ReviewNeverUncompletes`).
- **What the UI says**: the start screen names targets per group and due
  reviews; interludes say what the next phase targets; numeric entries are
  captioned "Targeting 7 · 48"; the results name slips from every lane and
  targets per practised track.
- **Local days** follow the local calendar (`--utc-offset`, schema 4); a new
  `review` track. Back up before downgrading: alpha.6 refuses a schema-4
  profile (`SchemaTooNew`).

Limits: retention checks and numeric targeting are only as good as the
recorded evidence; whether any of this helps a learner improve is an
empirical question and is not claimed. Pace targets and benchmark probes
remain unwired (beta.1).

## Alpha.6 proved practice decisions

[RFC: practice decisions in the kernel](docs/rfcs/2026-11-26-practice-decisions-in-the-kernel.md),
[evidence and repeat-gap decisions](docs/rfcs/2026-11-26-evidence-and-repeat-gap-decisions.md),
[slow save pauses practice](docs/rfcs/2026-11-26-slow-save-pauses-practice.md) and
[release bundles from a tag](docs/rfcs/2026-11-26-release-bundles-from-a-tag.md).

- **Every practice decision is a proved kernel function that production
  calls.** Phase allocation (VK-03), candidate utility and the bounded scan
  (VK-04), block quotas and caps (VK-05), the review ladder and reinforcement
  admission (VK-06), integer focus selection (decay, posterior, hesitation,
  qualification, pick), where a missed word is re-served, item labels and list
  cycling, and evidence attribution. The proof gate and its mutants are in
  [docs/TAUTEN.md](docs/TAUTEN.md).
- **The feedback loop is modelled.** `models/FeedbackLoop.tla` (observe,
  checkpoint, end or crash, replay through the ladder, plan, serve) is mapped
  to production with six invariants, a liveness property and seven mutants;
  the save protocol and session flow models gained the slow-save stall.
- **Fixes.** A re-served miss no longer appears twice in one exercise or
  displaces a due review (#43); sampled slots no longer repeat words within
  minutes (#44); a transition counts as correct only when both keys were (#42);
  a timing sample never spans a pause and a zero gap is not timed (#41); a slow
  save pauses instead of invalidating the session (#51).
- **Plans for a given seed changed** (#44 sampling, #38 integer focus); scores
  are computed exactly as before.
- **Releases are built in public CI from the tag** (#3): two clean builds must
  produce identical checksums, and the Lean proof gate runs for the tagged
  commit before the pre-release is published and test-installed.

No schema change.

## Alpha.5 calm flow and honest results

[Plan 0004](docs/rfcs/2026-11-14-calm-flow-and-honest-results.md) adopts an independent
critique of the alpha.4 TUI, captured from real PTY runs.

- **No session-killing accidents.** Focus loss and paste now pause (with the
  reason shown) instead of invalidating the session; input past the bounded
  extra allowance is refused with "Past the end · Backspace to the first
  error" instead of invalidating. Invalidation remains for real invariant
  failures, and its controls never offer an unavailable resume.
- **End early, still see results.** `e` in the pause controls or Ctrl-C during
  practice opens the review; the session is saved as unfinished. The pause
  controls replace the target, so a stopped clock is not reading time. Keys
  shown in hints and controls come from one typed binding table.
- **Interlude grace.** Enter/Esc within 0.7 s of a phase-complete screen
  opening are ignored, so the numpad's last submit cannot skip it.
- **Results that answer "how did I do".** Per-track accuracy %, pace,
  corrections and the change since the last session that had that track;
  headline tiles compare only with the newest session with the same track
  set. One sentence names the most frequent slips ("Most slips: th 9/41 ·
  …") and the focus targeted. The interlude reads "98.0% first-pass · 54 WPM
  · 11 corrections". The start screen shows the last session's pace and
  accuracy, marking one that ended early.
- **Quieter chrome.** "saved" replaces the bold `CKPT n`; live pace and
  accuracy are integers over the current track's completed exercises (they
  move at exercise boundaries, not per key); "phase 2/5" replaces the
  unreachable exercise count; the practice header shows the route;
  upcoming text is no longer DIM; footer boilerplate appears only in the
  first session; a missed space reads "expected space".
- **Content.** A re-served word is named ("again: other's"); a word appears
  at most once per words exercise; prose exercises end at a sentence or
  clause boundary (bound 160 units) instead of mid-clause.

No schema change; scores are computed exactly as before.

### Alpha.5 delivery receipt

[Calm-flow release](https://github.com/tknawara/cadence/releases/tag/v0.1.0-alpha.5)
is bound to clean source `b5917366380fceac6ac56b77a436b9c9a456d69f`. Offline
Compose quality passed 188 tests, strict Clippy, boundaries and the original
manifest. PTY runs on a profile copy covered pause reasons, ending early,
two full sessions and the review at three sizes. Assets were re-downloaded,
checksum-verified and atomically activated at
`~/.local/lib/cadence/0.1.0-alpha.5-b5917366380f/cadence` after a profile
backup. Details: [plan 0004](docs/rfcs/2026-11-14-calm-flow-and-honest-results.md).

## Alpha.4 learning from mistakes

[Plan 0003](docs/rfcs/2026-11-13-learning-from-mistakes.md) responds to an independent
review that found nothing typed influenced later content and prose repeated
the same six paragraphs every session.

- **Evidence.** The reducer records every first attempt per key and per key
  transition (main keyboard and numpad separately), clean inter-key intervals
  on active time (corrections and pauses break the chain; gaps above 1.5 s are
  excluded from the learner model only, never from scores), per-word outcomes
  and typed prose passages. A corrected slip stays an error.
- **Learner model** (startup only): recency-weighted Beta-prior error rate,
  relative hesitation and uncertainty over the last 60 sessions. A skill
  becomes a focus only above explicit error/hesitation thresholds with enough
  attempts; sparse evidence is uncertain, never mastered.
- **Words phase.** Target slots rotate over up to six focus transitions and
  draw core/common words containing them, ranked by the existing bounded
  utility scan; broad slots keep variety; review slots serve due missed words
  on a 1/3/7/14/30-day ladder (promotion needs clean typing in two sessions on
  different days; an error resets). A word missed in this session returns
  once in a later review slot. The start screen and each exercise name the
  focus; cold start says so.
- **Prose.** 2,643 passages (863k characters): 19 public-domain books with
  recorded Gutenberg sources and digests, plus the 16 original passages.
  Passages typed within 200 sessions are not re-served while unseen ones
  remain; every exercise shows title and author.
- **Seed.** Derived from the session id and day and persisted, so same-day
  sessions differ and each plan is replayable. `--seed` still overrides.
- **Schema 3.** Additive tables for plans, focus, skill observations, word
  outcomes and seen passages. A populated schema 2 migrates in one
  transaction with those tables empty; older receipts keep their exact
  digests. Alpha.3 and earlier refuse a schema-3 profile (`SchemaTooNew`), so
  take a backup before downgrading.

Displayed scores are unchanged by any of this. Targeted words are harder by
design and are labelled; whether this produces faster learning is an
empirical question this preview does not answer.

### Alpha.4 delivery receipt

[Learning-from-mistakes release](https://github.com/tknawara/cadence/releases/tag/v0.1.0-alpha.4)
is bound to clean source `123b044bbb04594010c7c63c34ee23e34c08c6a9`. Offline
Compose quality passed 180 tests, strict Clippy, boundaries and the original
manifest. The release bytes migrated a copy of the owner's schema-2 profile in
an offline container and drove two real PTY sessions that showed in-session
reinforcement and next-session targeting. Uploaded assets were re-downloaded,
checksum-verified and atomically activated at
`~/.local/lib/cadence/0.1.0-alpha.4-123b044bbb04/cadence`; the owner's profile
was backed up with alpha.3 beforehand and opened at schema 3 with all 10
sessions afterwards. Details: [plan 0003](docs/rfcs/2026-11-13-learning-from-mistakes.md).

## Alpha.3 smooth native typography

The [native typography decision](docs/rfcs/2026-10-19-smooth-native-text.md) supersedes
alpha.2's rejected bitmap lettering. Cadence now asks the terminal to render its
own font at **2× size**, using native double-height rows. It does not change font
settings or require a Nerd Font. The old bitmap renderer and font dependency are
removed. Centered landing, transitions, review and the segmented modeline remain.

Startup verifies actual cursor geometry for both double-height halves; environment
variables are not treated as proof. Auto uses native text when detected and two
complete rows fit. Otherwise it uses centered ordinary text with a visible
native-scaling fallback hint. F2 and `--text-size auto|large|normal` remain available.
Text, correction history and timing are independent of the typography preference.

Session review now leads with large correct-speed and first-pass accuracy tiles.
Mixed-session WPM includes all typing-track time but excludes keypad units/time;
keypad-only sessions show correct digits/minute. Accuracy aggregates positions,
not track percentages, and cannot round an error up to 100.0%. Per-track details
remain available below the headline cards.

The modeline prioritizes mode, durability and time. `CKPT n` names the last
acknowledged checkpoint, **not a promise that every current key is saved**.
Shrinking below 60×18 pauses through the reducer; restoring the window leaves
practice paused until Esc. Stage screens and explicit pauses do not accumulate
active practice time. No scoring-policy or stored-schema change accompanies
this refresh.

## Requirement ledger

| Packet / claims | Status | Production mapping, evidence, remaining obligation |
|---|---|---|
| P0 / A-01, B-02 | verified | Pinned Rust image and toolchain, Cargo lock, musl C compiler, architecture boundary check, and the dependency, licence and advisory audit in every quality run (`cargo deny`, #95). |
| P1 / L-02–03, VK-01–02 | verified | `core/{ledger,metrics,session}`, `engine/{practice,presentation}`; scoring fixtures/properties and live corrected-entry smoke. The scoring decisions now live in `crates/kernel`, which production calls and which carries Lean theorems over its Aeneas translation (first-attempt write-once, counters, pace and accuracy arithmetic, active time, track validity, checkpoint admission); see [docs/TAUTEN.md](docs/TAUTEN.md) for each claim's badge. Ledger plumbing around the kernel stays tested. |
| P2 / P-02–04, VK-03–06 | verified | VK-03–06 are proved kernel decisions called by production (`kernel::{plan, select, lanes, review, queue}`, #34–#37, #55) and the focus model is integer (`kernel::focus`, #38/#56); `trainer/{plan,plan_content,plan_words,learner,learning_policy,policy,review,prose}`, `engine/learning`, `core/learning`; deterministic seed/budget/track tests, bounded eligible scans, learner posterior/decay/threshold tests, weakness-steered target and due-review tests, prose no-repeat tests, reducer evidence/reinforcement tests. Since alpha.7 every phase but prose is adaptive: per-group focus for the number row and numpad (#46, #5), warm-up retention checks (#47), numeric and prose misses in the loop (#59, #48), a typed closing review on its own track excluded from the headline (#49, #60), every repeat labelled (#7) and targets named on screen (#50). Since beta.1 pace hysteresis is a proved kernel decision (`kernel::pace`, #61) whose goals are recorded, shown and applied (#62), transfer probes run on unseen purpose-written text with proved due and comparability decisions (`kernel::benchmark`, #63–#65), and the 20k vetted vocabulary bar is met by `words-en-v2` (#8). Since rc.2 the numpad track drills the whole keypad (P-04 read by decision 0010): the keypad alphabet, entry grammar, per-cycle family mix and focus admissibility are proved kernel decisions (`kernel::keypad`, #102) called by `core::keypad`, `trainer/{numeric_keypad,plan_content,learner}` (#103), with the operators class compared per track (`core::comparison::basis`, #104). Nothing in P2 remains open in this milestone; retention comparisons across probes need more recorded probes to say anything (empirical, not a code gap). |
| P3 / D-01–02, VP-01–03 | verified (process-crash, not power-loss) | `core/{progress,learning,chunks,save}`, `data/{store,schema,records,learning_rows,chunk_rows,files,transfer,faults}`, schema 7 with migrations from every earlier schema, `engine/storage` (the driver of the proved `save::step`), `runtime/writer`, `jobs` (#75). Append-only observation chunks with a derived-state watermark (#11), restore with the writer closed, and the process-crash, migration and bad-state campaigns of `cargo xtask gate persistence-linux` (#88; not power-loss proof). |
| P4 / H-01–04, VP-04–05 | verified; real terminals: owner #98 | `crates/driver` (`envelope`, `protocol`, `stream`, `headless`, `capture`, `trace`) and `cadence headless|replay|doctor` (#67–#73): NDJSON protocol v1 with stable error codes and a bounded response cache, causal and durable barriers, canonical frame capture with golden frames, traces with digest-sealed content and read-only replay reporting the first divergence; six journeys replayed by `cargo xtask gate headless` in CI. VP-04/VP-05: `HeadlessBarrier.tla`, `RequestCache.tla` and the proved `barrier::{causal, durable}`, `request::{admit, revision_ok, evict}`. Not qualified on real terminals (P6). |
| P5 / U-01–05 | verified; real terminals: owner #98 | `engine/{view,summary,settings,setup,navigation,progress,commands}`, `tui/{paint,stages,stages/results,stages/headlines,modeline,practice,native_text,settings,destinations,progress,theme}`, `runtime/{presenter,text_protocol,config_worker}`, `data/{config,config_write,theme_file,packs}`, `trainer/{import,packs}` (#75–#86): config file and first-run setup, the acknowledged settings overlay with the proved `settings::takes_effect`, layout partitions and the proved `comparison::same_basis`, destinations Today/Train/Numpad/Progress and help from one command table, Progress series with counts, theme files, high contrast and the key guide, numpad operators and separators, sanitised imports and pack sessions kept out of standard scores; render tests at 60×18, 100×32 and 120×40 and PTY evidence (`evidence/releases/0.1.0-beta.3/`). Not qualified on real terminals (P6). |
| P6 / H-05–06 | verified on one machine; real terminals: owner #98 | `cargo xtask gate pty-linux` (#92), `persistence-linux` (#88) and `performance` (#15, receipts under `evidence-out/`, figures above); each fails its negative calibration. Real-terminal qualification across emulators is the owner's `wsl-terminal` gate (#98). |
| P7 / VP, VK, VL, VR inventory | verified: safety proved, VL-01 model-proved, VR-01 tested | Every handover claim is bound in `assurance/claims.toml` to recorded Lean theorems, mapped TLC models and runtime tests (`cargo xtask assurance`, the `model`, `prove`, `verify` and `correspondence` gates; #91). Safety claims VP-01..05 and VK-01..06 are proved for the production decisions and machines (every reachable state for the protocol machines: #89, #90, #91); VL-01's liveness half is `FeedbackLoop.tla`'s `DueEventuallyServed` under weak fairness, bounded; VR-01 is deterministic replay and a dependency test. Lean stands in for Verus and TLAPS (decision 0009). |
| P8 / B-03–06 | verified locally; promotion blocked: #13, #14, #98 | Candidates, receipts, `qualify`/`status`/`resume` and exact-set admission (#93); the `package-install` gate (#94). Promotion is blocked on authorized signing (#13), Buildbot recovery (#14) and the owner's terminal journey (#98). |

## Evidence and limits

- Workspace behavioral tests cover exact timing boundaries, corrections,
  numeric submission, bounded selection, malformed policy/identity rejection,
  checkpoint freshness, SQL rollback/idempotency, lock/schema/data validation,
  backup/export and private file permissions. Tests use temporary profiles.
- Native PTY smoke exercised numpad `9 x Backspace 4 9 4 Enter`: committed
  first-pass **3/4**, attempt **4/5**, one deletion. Quit/reopen, acknowledgement
  followed by SIGKILL/reopen, concurrent-writer rejection, actual SQLite backup,
  portable export and SIGINT terminal restoration were observed. A real SQLite
  rejection produced a visible save error, unsuccessful explicit exit, terminal
  restoration, and preservation of the prior acknowledged checkpoint.
- Alpha.2 native PTY captures exercised 100×32 and 60×18 landing/practice,
  large/normal switching, visible corrected input, completed keypad entries,
  below-minimum pause/recovery, save-error priority and successful retry after
  a real SQLite rejection. The corrected keypad trial again persisted 3/4
  first-pass, 4/5 attempts and one deletion. Shared production reducer/painter
  captures additionally exercised 120×40, interludes and per-track review.
- Release packaging inspects ELF64/x86_64 headers and requires **no PT_INTERP
  and no DT_NEEDED entries**. Bundles retain exact lock/policy/corpus hashes,
  source commit/clean flag, compiler identity and binary SHA-256. Packaging is
  not a substitute for release qualification.
- The word pack (`words-en-v2`, decision 0006, #8) holds 22,000 wordfreq
  forms kept by vetting: each is a SCOWL (size <= 70) dictionary word, not an
  abbreviation, not on the LDNOOBW profanity list or the committed
  hand-reviewed exclusion list (both with common inflections), and not a lone
  letter other than `a`/`i`; a report samples 200 kept and 200 excluded words.
  Automatic lists plus a sampling review are not a guarantee that no
  objectionable word remains, and size 70 admits some rare or archaic words.
  Full upstream notices and CC-BY-SA terms ship
  in `corpus/`. Prose combines the original AI-assisted passages with verbatim
  public-domain book paragraphs whose sources, digests and extraction recipe
  are recorded in `corpus/NOTICE` and `corpus/manifest.json`; it is practice
  content, not unseen benchmark material.

## Reproduce

```sh
./ci prepare                 # networked image/dependency preparation only
./ci quality                 # offline fmt, strict Clippy, Rust tests, boundaries
./ci dist                    # offline musl build, ELF inspection, notices, tarball
cargo xtask gates            # qualification obligations, not green-by-omission
```

`quality` is a feedback command; `gate quality` and `gate corpus` explicitly
refuse full qualification because their audits/inventories are incomplete.
Build outputs/caches live only in `dist/` and `.cadence-build/`, owned by the
caller UID/GID. No unrelated Docker resources, CI service, or owner history is
modified by these commands. Qualification and software proofs do not establish
human learning effectiveness or promise a WPM gain.

## Alpha.2 delivery receipt

[Release and screenshots](https://github.com/tknawara/cadence/releases/tag/v0.1.0-alpha.2)
bind the static binary to clean source
`5f932654ab8812360a4b167067c1b3b639624db5`. Compose quality passed 139 tests,
strict Clippy, formatting, boundaries and the original contract manifest.
Compose dist verified no ELF interpreter or shared-library dependencies.
Native static-binary practice and a real-time phase transition passed; an
offline, non-root scratch-container trial persisted the honest corrected-entry
counts. Uploaded assets were downloaded and checksum-verified.

Installed atomically at `~/.local/bin/cadence`, pointing to
`~/.local/lib/cadence/0.1.0-alpha.2-5f932654ab88/cadence`; alpha.1 is retained.
The installed command reopened the temporary saved profile, showed its history,
switched text size, and preserved earlier counts. Normal owner history was not
used for verification. Detailed receipts and limits are in the proposal.


## Alpha.3 delivery receipt

[Native text and session headline release](https://github.com/tknawara/cadence/releases/tag/v0.1.0-alpha.3)
is bound to clean source `7d8bf9a3b435b4f088c50bf5241c8bc9a7954ee9`.
Canonical offline quality passed all 151 tests, formatting, strict Clippy,
boundaries and the original manifest. Static packaging verified no interpreter
or shared libraries. Real Windows Terminal captures covered smooth text and
large summary tiles; deterministic fixture values are labelled as such.

The final binary passed native-protocol/fallback smoke and offline non-root
scratch-container practice/save/reopen. Uploaded bytes were downloaded and
checksum-verified before atomic activation of
`~/.local/lib/cadence/0.1.0-alpha.3-7d8bf9a3b435/cadence` through `~/.local/bin/cadence`.
The installed command preserved earlier corrected-entry counts in the temporary
profile. Alpha.2 and the owner's open trial/history were left intact.

