# tauten and the Lean kernel: adoption record

Status: adopted 2026-11-24. RFC:
[2026-11-24-tauten-and-lean-kernel](rfcs/2026-11-24-tauten-and-lean-kernel.md)
(draft; the owner decides acceptance). Working rules: `AGENTS.md`, section
"Strictness profile (tauten)".

This page says what is proved, what is only tested, and what is not
established. Read the badge column literally.

## Shared transition decisions — #111

`Proofs/Transition.lean` imports the extracted kernel through the existing evidence, focus and pace proofs. The full pinned gate passed on `1b98890`; this does not verify its callers. Each `transition` entry below has an `_exact` and `_total` theorem. The host must supply the actual ledger slots and anchors, compatible IDs, session and role counts, peer exclusion, lower medians, served material and local days; kernel claims cannot check those facts or learning effectiveness.

| Function | Intended caller and property | Mutants (`transition-` prefix) | Badge |
|---|---|---|---|
| `observe` | `engine::learning::Learning::first_attempt` via `core::evidence` (#112): at most one opportunity per slot, only uninterrupted first matches can time | `edited-anchor`, `count-repair` | proved |
| `eligible` | `core::word_window::WordMeasurement::accepts_live` (#113): complete live observations in the requested scope only | `allow-synthetic`, `mix-roles` | proved |
| `signal` | `trainer::coaching::recommend` (#113): independent attempt and timing floors, widened products and exact excess (`product_exact`) | `pool-attempts`, `round-rate`, `one-session` | proved |
| `prefer` | `trainer::coaching::recommend` fold (#113): error before timing, exact ratio then ordered target/context | `reverse-tie`, `timing-first` | proved |
| `verdict` | `core::word_window::Lesson::compare` → pair report: later disjoint matched checks only, no speed credit when accuracy drops | `same-day`, `faster-but-worse`, `overlap` | proved |

The #112 adapters are **tested**, not proved. `engine/tests/learning_evidence/word_pairs.rs` exercises the real first-attempt path, edits, breaks, timing and substituted spans. `core/tests/word_pairs.rs` checks canonical encodings and streamed digests. `data::tests::word_pairs` exercises migration, replay and ordered rebuild; `app::scripted_sessions` checks the live history partition. Neither the proof nor the codec establishes that an observed distribution predicts future performance.

The #113 window and ranking adapters are **tested**, not proved: `data::tests::word_history` checks complete source receipts, provenance, learner age versus durable order and individual scope dimensions. `core/tests/word_peers.rs` checks peer exclusion against direct sorting; `trainer/tests/word_coach.rs` checks the actual policy fields, timing support, error precedence over sparse timing and deterministic context ties. `core/tests/word_peers/checks.rs` tests chronological and material separation, role isolation, eviction and the lower-accuracy negative. `engine/tests/learning_evidence/word_pairs.rs` and `tui/tests/render_path/coaching.rs` test designation, opt-in, wrap and report display. These adapters are not proofs of the measurement facts.

### Word context, stages and protected slots — #113 (proved)

`Proofs/WordCoach.lean` adds exact and totality theorems on the extracted `word_coach` decisions before they enter the planner. `context` assigns position and length band (two-letter precedence and short-band boundary mutants). `stage` waits for the applicable baseline and a later follow-up (same-day, sparse baseline and attempts-as-clean mutants). `slot` restricts coaching to spaced fresh admissible targets within the focus cap (review, due, drill reuse, adjacency and cap mutants). Actual offsets, counts, calendar, prior use and corpus matching remain host facts. Pinned full gate on `0a018652d1fdccfd8ae9e5490d3e29ab06c064e5`: extraction, drift, build, axiom audit and 181 source mutants passed; 88/88 claims proved, naming 222 distinct theorems. This receipt covers the kernel, not the planner or the educational value of the exercise.

**Tested production mapping.** `StoreBootstrap::with_words` feeds `WordHistory::append_live`; `WordSample::context` and `trainer::coaching::draw::position` both use `WordContext::from_offsets` → `context`. `Material::build_engine` calls `trainer::coaching::prepare` → `stage`, then `Draw::candidate` → `slot`. `WordSelector::block` passes along the original allocation's band ceiling, including protected core turns. `coaching::draw::tests` compares the prepared list against the seeded ordinary plan. `app::scripted_sessions::coaching` reopens temporary SQLite profiles through the startup writer and captures the rendered recommendations, interruption and later comparison. These tests exercise adapters; neither their inputs nor human learning are proved.

### Programming practice decisions — #115 (proved)

Four-language extension (#125, #126): pinned `cargo-tauten 0.2.0` on `f140067646571cf2a2b3b986286e223849fc4c69` completed extraction, drift, build, audit and all **208** source controls (9,392 s). 97/97 claims proved; 242 distinct named theorems. `DailyCode.language_exact` and `language_total` cover fixed choices and both rotations. `contributes_exact` includes the new languages. Additional killed mutants: `daily-skip-python`, `daily-skip-typescript`, `daily-expand-alternate`, `daily-pool-python-typescript`. Settings, tags, material order and actually reached exercises remain tested host facts.

The post-proof wrapper failed to compile `xtask` because its pre-integration core dependency still matched two languages (`E0004`). The proof command had already succeeded and recorded its receipt. Built the unchanged `xtask` at parent `5642ca2` in a separate clone, checked out the exact kernel commit, compared the receipt bytes and passed `gate verify` there. Rebuilt and ran `cargo xtask gate verify` again with the integrated adapters. The failed wrapper is not claimed as a passing workspace build.

RC.5 predecessor: pinned full gate on `c278e6f257b97d56dcd5522328c4521014fa25bb` (#115 and #124): 97/97 claims proved, naming 242 distinct theorems; all 204 mutants killed. Extraction, drift, build and axiom audit passed. The recorded receipt also passed Tauten check and `cargo xtask gate verify` after integration with the word proof branch.

`Proofs/CodeCoach.lean` covers `code_coach` with five exact and totality pairs: cohort compatibility (pack, mode), at-offset adjacency (reverse, single colon), seeded fold step and preservation of the prefix bound (outside prefix, reserved leak, tie), reserved eligibility (retired, same day), and allocation with a reveal iff the waiting identity matches a commit (early, stale success, stale failure, replay). The thirteen named source controls failed as required. The host must decode correctly, intern full identities without truncation, seed and order the prefix, supply real eligibility facts and commit before acknowledging. The Lean result does not cover the writer, recovery or the running coach; model and runtime evidence are separate.

The **tested** `trainer::packs::bank::Bank` adapters call `contains_pair` at each first-byte posting (`occurrences`), `choose` per stable candidate (`practice`) and `check_slot` with context, band, role, local day and retirement membership (`check_candidates`). Differential fixtures in `bank/tests/selection.rs` compare the full decoded scan, actual seeded tickets and eligibility sets. Neither the bank reader nor a successful candidate lookup grants permission to reveal a check.

`core::retirement::Stream::step` adapts the one pending owner to `allocation_step`. Session and generation pass through; profile, item, bank and check (including ordinal) use exact current/foreign equivalence classes, not digest prefixes. `SaveWorker::try_retire` retains a single reply slot; `PendingCheck::release` consumes a matching permit. `app/tests/code_delivery.rs` tests these together, including busy, stale, lost and repeated outcomes. The constructor discipline (one stream per fresh generation), truthful commit source, check-scope assembly and display routing are host responsibilities. `models/CodeRetirement.tla` now maps to the owner stream, sealed exercise, writer, data adapter and live reducer (see the generated table below). The positive model reached 1,806 states. All six fault configurations produced their named counterexamples. This is a finite model check, not proof that those Rust components refine it. `scripted_sessions::programming::delivery` checks live admission, duplicate and stale replies, replay, expiry, restart, refusal, restore and exhaustion; `retirement::commit_boundary` crashes a separate writer on either side of commit.

### Programming history projection — #115, #116, #124 (tested)

`Bank::query` obtains actual offsets through `occurrences` / `contains_pair`. `ProgressStore::code_history` scopes the horizon and orders live chunks. `core::code_history::History::append_live` calls `compatible` on full-value identity comparisons, then joins each role and authored context against the actual item. `trainer::coaching::code::recommend` uses `signal`, `prefer` and `stage`; `Lesson::compare` calls `verdict`. File bytes, offset and role joins, provenance, bands, dates, support and quartiles remain host facts, not theorems. Controls: `trainer/tests/code_history.rs`, `scripted_sessions::programming`.

### Programming Progress — #126 (tested)

`StoreBootstrap::with_queries` reads the effective catalogs at startup. `History::report` uses the exact `Lesson::compare` → `transition::verdict` path for check conclusions. It neither calculates a second score nor ranks languages. `retirement::exclusions` validates the same SQLite records without opening a new generation. `engine::progress::programming::Pages` projects a single row at navigation time. The SQL horizon, numerator display, ledger count and which rows the renderer actually shows are host facts tested in `code_history` and `scripted_sessions::programming::delivery::progress`. No new proof or human-learning claim.

### Programming observation adapter — #116 (tested)

`engine::learning::pairs` sends the shared `transition::observe` result to `CodePairs::push` at the actual decoded second position. `core::chunks` and `data::chunk_rows` validate encoding 3 and schema membership. The proof covers the observation decision, not correct material, position, revision or timing inputs, serialization, privacy or durability. See `core/tests/code_pairs.rs` and `app::scripted_sessions::programming` for the codec and reopened-session tests.

### Daily language, partitions and budget template — #124 (proved)

`Proofs/DailyCode.lean` specifies four total `daily_code` decisions. `advance` admits completed daily language history only (pack, interruption), `language` resolves fixed or alternating preferences (wrong start, ignore fixed), `contributes` separates report partitions (pool into words, pool languages), and `schedule` sets the ordered weights/minima or keeps ordinary planning (pack, extra time, steal prose, forced keypad). All ten controls failed as required. The **tested** settings adapter uses `Kind::Tracks`. `data::daily::prior_language` uses `advance` on live daily history and chooses by durable session ID, not local day. `trainer::plan::Routine::plan` calls `language` and `schedule` before the single allocation and ordinary prose split. `Track::in_headline` and `PracticeBasis::matches` call `contributes`. The gates do not prove this host classification or the actual recorded material. `scripted_sessions::programming` exercises restart, synthetic exclusion, calendar rollback, interruptions, mixed errors and the eight-track probe. `crates/kernel/tests/daily_code.rs` tests the integrated template against `plan::allocate` for every whole-second budget from 300 through 1800 with and without a keypad.

## Pins

| What | Pin | Why |
|---|---|---|
| `cargo-tauten` | crates.io `0.10.0` for check, `0.2.0` for proofs | Layer-aware check (#118); keep the existing proof runner and its recorded inputs separate. |
| Rust for the tool only | `1.98.0` (already present via rustup; not the default) | cargo-tauten 0.2.0 declares `rust-version = 1.98`. The product keeps `rust-toolchain.toml` at 1.97.1 and its Docker image unchanged. Run the tool as `cargo +1.98.0 tauten ...`. |
| Proof image | `ghcr.io/tauten-dev/proofs-toolchain:lean-4.35.0-aeneas-c5eb4a2-charon-8cae8fd`, local image id `sha256:5c1fd168f399e028db85e4a76c8e742abc7bdf93207e5270e54b36636b40a2d8` | The image tauten's own recipe pins: Lean v4.35.0, Aeneas nightly-2026.11.07-c5eb4a2, Charon 8cae8fd on nightly-2026-09-17, mathlib per `proofs/lake-manifest.json`. linux/amd64, about 20 GB unpacked. |
| Machine-model lemmas | `proofs/Proofs/TautenMachine.lean`, `TautenAssumption.lean`, copied from the 0.2.0 templates | Unused by the Cadence claims today; the gate audits them with everything else. |

The proof gate needs network access in a fresh container (Charon builds its
MIR sysroot from crates.io) and Docker. It does not run in the offline
product gates (`docker/docker-compose.yml`); it is a separate, explicitly
networked step. Making it a pinned offline Compose service is an open item
(see "Limits").

## Tiers and layers

[Decision #118](rfcs/2026-12-16-enforced-layers.md) adds a second axis: tiers restrict authority, layers restrict dependencies even within a tier. The root manifest orders kernel → core → planning → reducer → adapters → runtime → driver → application → tooling, innermost first. TAU-T004 forbids depending on later layers. `cargo xtask boundary` checks the precise member assignments and edge list using offline Cargo metadata, including renamed, target-specific and build dependencies. Test fixtures may use dev dependencies across layers.

`cargo tauten init` proposes `core` for every library crate and `edge` for
binaries; the analysis supports a finer split, and the one structural change
the tiers needed was a new innermost crate.

| Crate | Tier | Reasoning |
|---|---|---|
| `cadence-kernel` | `kernel` | New. `no_std`, no dependencies. The scoring and checkpoint decisions the product's correctness rests on. |
| `cadence-core` | `core` | Domain types, ledger, metrics, progress. No filesystem, clock, environment, randomness or I/O; time and the calendar arrive through the `Clock`/`Calendar` ports. Depends on the kernel. |
| `cadence-trainer` | `core` | Planning and the learner model. Pure over its inputs (policy and corpus bytes are parameters; its only `std::fs` use is in tests). Floats are allowed in `core`. |
| `cadence-engine` | `core` | The typed reducer: `step`-shaped, no I/O. Rule 3 of `AGENTS.md` already required this. |
| `cadence-data` | `edge` | SQLite, files, locks, backup. Calls the kernel's checkpoint admission. |
| `cadence-tui` | `edge` | Ratatui painting. Pure over a snapshot, but it renders to a terminal buffer and is the presentation adapter. |
| `cadence-runtime` | `edge` | Terminal, signals, writer thread, clock. |
| `cadence-driver` | `edge` | Headless/replay driver around the runtime and renderer. |
| `cadence` (app), `xtask` | `edge` | Binaries and tooling. |

Dependencies point inward only (`edge -> core -> kernel`); `cargo xtask
boundary` enforces the exact edges (`cadence-core -> cadence-kernel`,
`cadence-data -> cadence-kernel`, nothing from the kernel).

Nothing was moved to the edge to silence a finding. `cadence-tui` could be
`core` by its effects; it is `edge` because it is an adapter, not because a
finding required it, and `cargo tauten check` reports no effect finding for
it either way.

## Commands

```console
# the tool (Rust 1.98.0 for the tool only)
cargo +1.98.0 install --locked --version 0.10.0 cargo-tauten
cargo +1.98.0 tauten check                          # structure + Clippy; must exit 0
cargo +1.98.0 tauten check --format json            # one diagnostic per line
cargo +1.98.0 tauten explain TAU-N002
# The proof gate (Docker, pinned image). Cargo can prefer its own bin
# directory over PATH, so invoke the proof runner by absolute path.
cargo +1.98.0 install --locked --version 0.2.0 --root "$PWD/target/proof-tools" cargo-tauten
runner="$PWD/target/proof-tools/bin/cargo-tauten"
"$runner" tauten --version                          # must print cargo-tauten 0.2.0
"$runner" tauten proofs extract                     # does the kernel still translate?
"$runner" tauten proofs try --mutants settle-forgives-correction
"$runner" tauten proofs                             # full gate; records proofs/claims.json
sh proofs/refresh.sh                                # regenerate proofs/Extracted after a kernel edit (run cargo fmt first)
# the product gates, unchanged
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

## The kernel and its production call sites

`crates/kernel` (`cadence-kernel`, 470 lines of Rust, no dependencies). Every
function below is called by production code; there is no second copy.

| Kernel function | Production call site |
|---|---|
| `first::settle` | `AttemptLedger::apply` (`crates/core/src/ledger.rs`): the only writer of a first-outcome slot |
| `first::count_first` | `AttemptLedger::first_correct`, `first_attempted` |
| `counters::matched`, `counters::content_step` | `AttemptLedger::apply`, content insertions (counter update is refused before any mutation) |
| `counters::deletion_step` | `AttemptLedger::apply`, `Backspace` and `DeleteWord` |
| `ratio::fraction` | `metrics::first_pass_accuracy`, `attempt_accuracy` (exact pairs) |
| `ratio::wpm`, `ratio::digits_per_minute` | `metrics::correct_wpm`, `digits_per_minute`, hence `engine::summary`, `engine::review`, `engine::presentation` |
| `ratio::basis_points` | `BasisPoints::from_ratio_truncating` (`crates/core/src/id.rs`) for every displayed accuracy percentage |
| `time::segment_active` | `TimingSegments::active_through` (`crates/core/src/session.rs`), hence `pause`, `end_phase` and the engine's phase clock |
| `time::in_window` | `Micros::within_half_open`, called by `Engine::advance_clock` to decide whether active time is still inside the phase (A-05) |
| `progress::track_valid` (with `in_range`, `ordered`, `split_fits`) | `SessionProgress::validate`, before a checkpoint is built or a stored one decoded |
| `ledger::insert`, `ledger::settle_at` | `AttemptLedger::apply` for every content key: admission under the bound, position inside the target, counters, and the write-once slot write |
| `ledger::flags_after_insert`, `flags_after_deletion`, `flags_after_interrupt`, `clean` | `AttemptLedger::apply`, `mark_interrupted`, `is_clean_completion` (per-word flags) |
| `ledger::complete` | `AttemptLedger::is_complete` |
| `progress::merge` | `TrackProgress::add`, hence `engine::practice::merge_track` for every exercise credited to a track |
| `progress::credit_once` | `Engine::record_exercise`: an exercise's ledger is credited only if newer than every credited one, else a typed error |
| `calendar::local_day`, `calendar::days_ago` | `cadence::main` (the only reader of the wall clock): the session's local calendar day from the UTC time and the offset read at session start; `engine::review` for "N days ago" (L-06, #52) |
| `session::overdue` | `engine::storage::Engine::watchdog`: whether the outstanding checkpoint's acknowledgement passed the 2 s bound, which stalls practice (`SaveStalled`) instead of invalidating it (#51) |
| `session::step` | `Engine::transition` (`crates/engine/src/flow.rs`), the only writer of the session state, and `Engine::invalidate`; the engine carries out its clock command and status consequence |
| `session::settle` | `Engine::transition`: folds each step's outcome into the stored status, so a session completed at the last scored deadline stays completed through the closing review (#49) |
| `pace::decide`, `pace::block_accuracy_below` | `trainer::plan::pace_decision`: the pace decision per typing track from its stored blocks, one per session, oldest first (L-06, #61); not displayed or persisted yet (#62) |
| `benchmark::due` | `trainer::plan::probe_due`: whether this session carries a transfer probe, from the completed sessions with prose since the last probe and whether an unseen passage is left (P-03, #63; #64 splits the prose phase on it) |
| `benchmark::comparable` | the results' probe row and the store's probe record (#65) |
| `request::admit` | `cadence_driver::stream::Stream::admit`: every headless request id and digest; only `New` mutates (VP-05, #67) |
| `request::revision_ok`, `request::evict` | the headless envelope's expected revision and the bounded response cache (#68) |
| `barrier::causal`, `barrier::durable` | `cadence_driver::headless::Headless::barrier`: whether a causal or durable barrier may return over the jobs in its scope and the save watermark (VP-04, #71) |
| `ticket::admit` | `cadence_engine::jobs::Jobs::result`: every non-save worker result (the `Ping` job now; configuration writes, reloads and imports from #76, #79, #84) (VP-01, VP-02, #75) |
| `comparison::same_basis` | `cadence_engine::review` (via `cadence_core::comparison`): the like-for-like session baseline, each per-track baseline and the start-screen recap (L-06, #77) |
| `settings::takes_effect` | `cadence_engine::settings` (via `cadence_core::settings::effect`): every key changed by an acknowledged config write or reload applies now (display) or is held for the next session; `cadence::main` selects the settings audited at session start (U-04, #79) |
| `review::{fifo_contains, fifo_admit, fifo_serve}` | `cadence_trainer::review::DueQueue` (`admit`, `contains`, `serve_head`), the due-review queue `trainer::learner::due_words` builds for every plan (L-05, VK-06, VL-01, #90) |
| `checkpoint::admit` | `Store::apply_checkpoint` (`crates/data/src/store.rs`): apply, replay, conflict or stale |
| `chunks::admit` | `cadence_data::chunk_rows::append`, inside `Store::apply_checkpoint`: every observation chunk a checkpoint carries is appended, replayed, or refuses the transaction (L-01, D-02, #11) |
| `chunks::watermark_ok` | `cadence_data::records::validate_advance`: a chunked checkpoint's watermark never falls below its predecessor's (#11) |
| `save::step`, `save::initial` | `cadence_engine::storage` (`save_step`, called from `dispatch_checkpoint`, `save_result`, `retry_save`, `request_exit`, `watchdog`): every flag and sequence of the single-flight save protocol; the driver holds payloads and timestamps only (VP-03, #89) |
| `review::ladder_step` (with `valid_ladder`, `rolled_back`, `promotes`, `next_streak`, `next_rung`), `review::is_due` | `trainer::review::{ladder_step, is_due}`, called by `trainer::learner::due_words` for every recorded word outcome and to pick the due words (L-06, VK-06) |
| `label::of` | `engine::presentation::exercise_context` ("due review", "again: word") and `trainer::plan_content` (the prose repeat caption) |
| `cycle::advance` | `engine::practice::finish_exercise`: the next prepared exercise and the phase's `wrapped` flag |
| `focus::decay_weight`, `posterior_bp`, `uncertainty_bp`, `hesitation_bp` | `trainer::learner::LearnerModel::{from_history, score}`: the recency weight of every session's evidence and each skill's error, uncertainty and hesitation (L-03) |
| `focus::qualifies`, `focus::signal`, `focus::pick` | `trainer::learner::LearnerModel::choose_focus`: the focus skills, in skill-key order (L-05) |
| `evidence::pair_first_correct`, `evidence::clean_interval` | `engine::learning::Learning::first_attempt` via `transition::observe`: whether a transition's first attempt was correct and whether the gap before a key is a timing sample (L-02, L-03) |
| `slots::substitute` | `engine::learning::Learning::open`: where a queued missed word is re-served |
| `queue::admit` | `engine::learning::Learning::enqueue`: whether a missed word joins the same-session reinforcement queue (L-05, VK-06) |
| `lanes::gap_admissible` | `trainer::plan_words::WordSelector::eligible` for target slots: the repeat gap of policy v3 (#58) |
| `lanes::admissible`, `lanes::record`, `lanes::complete` | `trainer::lanes::QuotaTracker::{word_admissible, record, quotas_exactly_met}`: candidate eligibility, the only writer of the block counts, and the complete-block flag (L-05, VK-05) |
| `select::utility`, `select::scan` | `trainer::candidate::scan_select`, called by `trainer::plan_words::WordSelector::select` for every word slot (L-05, VK-04) |
| `plan::allocate` (with `total`, `shares`, `pick`, `hand_out`) | `cadence_core::plan::allocate`, called by `trainer::plan::build_session_plan` and `SessionPolicy::default_allocation`: the seconds of every phase (P-02, VK-03) |

`fixtures/scoring.json` (independent, hand-calculated) is replayed through the
kernel functions by `crates/kernel/tests/scoring_fixtures.rs` and through the
whole ledger by `crates/core/tests/scoring_fixtures.rs`.

Behaviour is unchanged: the same 188 tests pass, with 5 kernel tests and one
extra `BasisPoints` boundary test added (193 in total).

## Proof inventory

Every claim below is a Lean theorem over `proofs/Extracted/CadenceKernel.lean`
(the committed Charon/Aeneas translation of `crates/kernel`; the gate refuses
drift against a fresh translation). The translation contains no Aeneas
axioms. The audit admits only `propext`, `Classical.choice` and `Quot.sound`.
"Badge" is the gate's badge for the claim, not an opinion.

| Claim (Rust function) | Theorems (`proofs/Proofs/`) | What they say | Mutants that must break it | Badge |
|---|---|---|---|---|
| `first::settle` | `First.settle_spec`, `settle_write_once`, `mistake_stays_an_error`, `first_match_is_kept` | A settled slot is never changed by any later insertion. A mismatching first insertion followed by any later insertion, including the correct retype, is still `Incorrect`: a corrected mistake stays a first-attempt error (AGENTS.md rule 1). Total. | `settle-forgives-correction`, `settle-overwrites-correct`, `settle-open-always-correct` | proved |
| `first::count_first_loop`, `first::count_first` | `First.count_first_loop_spec`, `count_first_spec` | The loop counts exactly the correct and the attempted slots; `first_correct <= first_attempted <= length`, so the accuracy numerator never exceeds its denominator; the saturating additions never saturate. Total. | `count-open-as-attempted`, `count-correct-twice`, `count-skips-last` | proved |
| `counters::matched` | `Counters.matched_spec`, `overflow_never_matches` | An insertion past the target never matches. | `matched-ignores-position` | proved |
| `counters::content_step` | `Counters.content_step_spec`, `overflow_insertion_never_correct`, `mistype_counts_attempt_not_correct`, `content_step_keeps_inv`, `content_step_counts_below_limit` | Exact effect on each counter; a mistyped unit counts as an attempt and not as a correct one; an overflow insertion is never correct; `correct + overflow <= content` is preserved; below the `u64` limit the step is always counted. Total. | `matched-ignores-position`, `mistype-not-an-attempt`, `overflow-not-counted`, `correct-counted-twice` | proved |
| `counters::deletion_step` | `Counters.deletion_step_spec`, `deletion_step_monotone` | The counter grows by exactly the removed count and refuses exactly on `u64` overflow. Total. | `deletion-saturates`, `deletion-forgets-count` | proved |
| `ratio::fraction` | `Ratio.fraction_spec` | The pair is kept exactly; only a zero denominator is refused. Total. | `fraction-allows-zero` | proved |
| `ratio::wpm` | `Ratio.wpm_spec`, `wpm_monotone_in_units`, `wpm_idle_time_never_helps` | `Empty` iff no units or no time, else exactly `units*60e6 / (5*active)` (the fixture identities); the `u128` products never overflow for `u64` inputs; more units never lower the pace; more idle time never raises it. Total. | `wpm-four-units-per-word`, `wpm-minute-is-ten-seconds`, `wpm-zero-time-allowed` | proved |
| `ratio::digits_per_minute` | `Ratio.digits_per_minute_spec` | Same for the numpad rate. Total. | `digits-minute-is-ten-seconds`, `digits-denominator-off-by-one` | proved |
| `ratio::basis_points` | `Ratio.basis_points_spec`, `accuracy_in_range`, `accuracy_computed` | `floor(num*10000/den)`; a ratio of a count to a count at least as large is never over 100% and never `OverFull`; computed whenever `num*10000` fits `u64`. Total. | `basis-allows-over-full`, `basis-remainder-not-quotient`, `basis-full-is-9999` | proved |
| `time::segment_active` | `Time.segment_active_spec`, `segment_active_closed`, `segment_active_monotone` | Completed active time plus the open segment's `now - start`, exactly, in unbounded arithmetic; `Backward` exactly when `now` precedes the open segment, `Overflow` exactly when the sum exceeds `u64::MAX`; with no open segment (paused) it is the completed total; a later clock reading never gives less active time. Total. | `segment-ignores-open`, `segment-saturates`, `segment-backward-is-zero` | proved |
| `ledger::insert` | `Ledger.insert_spec`, `over_bound_rejects` | A key is admitted only below `target + allowance`, so the buffer never exceeds it; at or past the bound it is refused and nothing is counted; it lands inside the target iff the buffer is shorter than the target; only a key inside the target matches. Total. | `bound-off-by-one`, `past-target-counts-as-inside` | proved |
| `ledger::settle_at` | `Ledger.first_write_once` | Over the whole slot vector: the length is kept, no other slot changes, and a settled slot never changes. Total. | `settle-at-overwrites` | proved |
| `ledger::flags_after_*` | `Ledger.word_flag_sticky` | No step clears a set flag; an unmatched key always marks an error; a deletion and an interruption always set their flag. | `flag-clears-on-correction`, `deletion-not-flagged`, `interrupt-not-flagged` | proved |
| `ledger::clean` | `Ledger.clean_spec` | Clean iff no flag is set. Total. | `clean-ignores-paste` | proved |
| `ledger::complete` | `Ledger.complete_iff_exact` | Complete iff the buffer has the target's length and every position matches; a matching prefix with extra input is not complete. Total. | `complete-ignores-tail` | proved |
| `progress::merge` | `Progress.merge_exact`, `merge_keeps_valid` | Each of the nine counters is the exact sum, or `Overflow` exactly when some sum exceeds `u64::MAX`; nothing is dropped, saturated or partly merged. Merging two ordered tracks stays ordered and within split. Total. | `merge-drops-deletions`, `merge-saturates` | proved |
| `progress::credit_once` | `Progress.credit_once_spec` | An exercise is credited iff it is newer than every credited one: never twice. Total. | `credit-allows-equal` | proved |
| `session::step` | `Session.clock_runs_only_running`, `review_is_terminal_for_typing`, `completed_only_after_last_phase`, `running_only_by_start_resume_or_next`, `invalidate_admitted` | Over every state and event: leaving `Running` stops the clock and only entering `Running` resumes it; from the review, finishing or saved no event leads back to typing; only the last typing deadline or reaching the review completes a session (ending early or exiting never does); typing starts only by start, resume, the next phase or a stalled save catching up (#51); an invalid measurement is admitted everywhere. **In every reachable configuration** of the lifecycle machine (state, open clock segment, status; `reachable_clock`, #89) the active clock runs only while practice is running. Total. | `pause-keeps-clock`, `review-resumes`, `early-end-completes`, `invalidate-refused-when-saved` | proved |
| `session::step` (#51 additions) | `Session.stall_stops_clock`, `stall_changes_no_outcome`, `caught_up_only_from_paused` | A stalled save is admitted only while running and moves to `Paused` stopping the clock, changing no outcome; a catch-up resumes typing only from a pause. | `stall-keeps-clock`, `stall-marks-unfinished`, `caught-up-from-review` | proved |
| `calendar::local_day` | `Calendar.local_day_spec`, `local_day_monotone`, `offset_bounded` | `86400·d ≤ unix + offset < 86400·(d+1)`; a later time never gives an earlier day for a fixed offset; an offset beyond 18 hours is `OffsetOutOfRange`; a time before the epoch is `Overflow`. Total. | `day-ignores-offset`, `day-rounds-up`, `offset-unbounded` | proved |
| `calendar::days_ago` | `Calendar.days_ago_never_negative` | Never negative; 0 for a day not before today. Total. | `days-ago-wraps` | proved |
| `session::overdue` | `Session.overdue_spec` | Overdue exactly when strictly past the bound. Total. | `overdue-inclusive` | proved |
| `session::settle` | `Session.review_phase_keeps_completed`, `settle_spec` | A completed session stays completed under every outcome (ending during the closing review, exiting); only a `Completed` outcome completes; ending an open plan abandons it; nothing reopens a session; from every reachable completed configuration every event keeps it completed (`completed_is_stable`, #89). Total. | `review-phase-marks-unfinished`, `settle-unfinished-keeps-open`, `completed-reopens` | proved |
| `pace::decide` | `Pace.no_baseline_without_target`, `raise_bounded`, `lower_bounded`, `raise_needs_evidence`, `low_block_lowers`, `between_bands_steady`, `decide_total` | No target (or 0), no adjustment. A raise is strictly up by at most `ceil(pace·raise_bp/10000)` and needs: the latest block not below the slow-down band, no drop in attempt accuracy between blocks, at least `qualifying_blocks` blocks each with the position floor and at or above the desired accuracy (counted over an independent fold, `tallyN`), from at least `minimum_sessions` sessions. A lowering is strictly down by at most `ceil(pace·lower_bp/10000)` and never below 1; a latest block strictly below the band lowers a pace of at least 2. Between the bands the pace stays. Total. | `raise-unbounded`, `raise-on-one-session`, `raise-ignores-floor`, `lower-on-equal`, `lower-below-one`, `degradation-ignored` | proved |
| `pace::block_accuracy_below` | `Pace.below_exact` | Exactly `first_correct·10000 < band·first_attempted` (in `u128`, which never overflows for `u64` inputs); an empty block is never below. Total. | `below-rounds` | proved |
| `benchmark::due` | `Benchmark.due_exact` | `Probe` exactly when at least `every` completed sessions passed and a passage is available; `NotYet` exactly when fewer passed; otherwise `NoPassage`, never a silent `NotYet`. Total. | `due-off-by-one`, `no-passage-hidden` | proved |
| `benchmark::comparable` | `Benchmark.interrupted_never_comparable`, `synthetic_never_comparable`, `comparable_iff_all` | A paused, early-ended, pasted-into or cut-short probe is never comparable, nor a synthetic one; comparable exactly when every condition (whole window, no pause, no early end, no paste, live, same layout, same strata) holds. Total. | `paused-comparable`, `synthetic-comparable` | proved |
| `request::admit` | `Request.new_iff_greater`, `replay_iff_same`, `conflict_iff_other`, `only_new_mutates` | `New` exactly when the id is greater than every applied id; an old id with the same digest replays, with another digest conflicts, and a missing one has expired; only `New` mutates. Total. | `equal-id-is-new`, `conflict-replays`, `miss-reexecutes` | proved |
| `request::revision_ok` | `Request.stale_refused` | Refused exactly when an expected revision is given and differs from the current one. Total. | `stale-accepted` | proved |
| `request::evict` | `Request.cache_bounded`, `evict_iff_full` | Evicts exactly when the length is at or past the capacity (total); so a positive-capacity cache is at most its capacity after an insertion. | `cache-capacity-off-by-one` | proved |
| `barrier::causal` | `Barrier.no_early_return`, `future_refused` | `Done` exactly when the scope is admitted and has no outstanding job, pending dispatch or unconsumed result; a barrier through a future event is `OutOfScope`. Total. | `done-with-unconsumed`, `future-accepted` | proved |
| `barrier::durable` | `Barrier.durable_covers_watermark` | `Done` only when the causal scope is done and an acknowledged checkpoint is at or above the watermark. Total. | `ack-below-watermark` | proved |
| `ticket::admit` | `Ticket.accept_iff_fresh`, `at_most_once`, `stale_error_never_replaces` | `Accept` exactly for the current epoch and the pending request; with nothing pending (after an accept) never `Accept`; a result from another epoch, success or failure, is `StaleEpoch`. Total. | `no-epoch-check`, `no-pending-check` | proved |
| `comparison::same_basis` | `Comparison.never_across_layout`, `never_with_synthetic`, `never_across_class`, `same_basis_iff_all` | Never across layout revisions or content classes, never with a synthetic session on either side; comparable exactly when the layout, class and headline track set agree and both are live. Total. | `layout-ignored`, `synthetic-compared` | proved |
| `settings::takes_effect` | `Settings.score_affecting_never_now` | A change waits for the next session exactly when the setting is score-affecting (minutes, tracks, emphasis, accuracy target, breadth, packs, numpad operators, layout, numpad, decimal separator; listed in Lean independently of the code); every display setting applies now. Total. | `layout-applies-now` | proved |
| `review::fifo_contains` (and its loop) | `Queue.fifo_contains_spec`, `fifo_contains_loop_spec` | `true` exactly when the id is live in `ids[head..len]`. Total. | `contains-skips-last` | proved |
| `review::fifo_admit` | `Queue.fifo_admit_spec`, `unique_members`, `admission_keeps_rank` | A live id is refused as a duplicate; otherwise, below the capacity, it is appended at the tail and the head stays, so live members stay distinct and no rank rises. Total. | `admit-at-head`, `admit-duplicate-due` | proved |
| `review::fifo_serve` | `Queue.fifo_serve_spec`, `rank_decreases`, `served_within_rank_plus_one` | A non-empty queue serves its head and advances it by one, lowering every other live item's rank by exactly one; an item with `q` predecessors is served by the `(q+1)`-th service, **given no insertion ahead of it** (admission only appends) **and that the services happen**. That services keep happening while the item stays continuously eligible is the liveness half: `model-proved` by `FeedbackLoop.tla`'s `DueEventuallyServed` under weak fairness, not proved. Total. | `serve-skips-head` | proved |
| `chunks::admit` | `Chunks.admit_spec`, `append_iff_next`, `replay_iff_same`, `conflict_on_changed_payload`, `gap_refused` | Appended exactly when the chunk is the next after the stored last (the first is 1); a stored sequence is a replay exactly when its payload digest is the same and a conflict otherwise; any other sequence is a gap. Total. | `append-any-seq`, `replay-on-changed`, `gap-accepted` | proved |
| `chunks::watermark_ok` | `Chunks.derived_never_ahead` | `true` exactly when the derived watermark is at or below the stored one. Total. | `derived-ahead-ok` | proved |
| `save::step` | `Save.step_spec`, `reachable_inv`, `single_flight`, `ack_monotone`, `failed_tail_named`, `clean_exit_needs_final_ack` | **In every reachable state** (by `Tauten.Machine.rinv_of_step`): nothing is in flight while a save has failed; a checkpoint is dispatched only with nothing in flight or failed, for the next sequence; the acknowledged sequence never falls and is never ahead of the dispatched one; a failed tail is beyond the last acknowledgement; a successful quit leaves the newest dispatched checkpoint acknowledged, nothing in flight and nothing failed. Total. Trusted: that the driver reports the events where `save.rs` says. | `dispatch-while-pending`, `ack-rewinds`, `quit-before-ack` | proved |
| `save::initial` | `Save.init_inv` | The initial state satisfies the invariant. | `start-in-flight` | proved |
| `time::in_window` | `Time.in_window_spec` | `start <= tick < deadline`; a key at the exact deadline is outside the scored slice. Total. | `window-deadline-inclusive`, `window-start-exclusive` | proved |
| `checkpoint::admit` | `Checkpoint.admit_spec`, `admit_apply_iff`, `refused_never_applies`, `applications_strictly_increase`, `applied_sequence_never_reapplies` | The full decision table. A checkpoint is applied iff no receipt exists and it is strictly newer than the latest applied one; replay, conflict and stale are never applied; once a sequence is applied (the store then holds it as its latest sequence, written in the same transaction: trusted, tested), offering it again in any receipt state is never applied (no double credit). Total. | `admit-equal-sequence-applies`, `admit-replay-applies`, `admit-conflict-replays` | proved |
| `progress::in_range`, `ordered`, `split_fits` | `Progress.in_range_spec`, `ordered_spec`, `split_fits_spec` | Exactly which counters are accepted. Total. | `range-skips-active`, `ordered-skips-first-pass`, `split-ignores-overflow-attempts` | proved |
| `plan::total` | `Plan.total_spec` | The exact sum when it fits `u64`, `Overflow` exactly when it does not. Total. | `total-drops-sum` | proved |
| `plan::pick` | `Plan.pick_spec`, `allocate_tie_to_lower_index` | The next leftover second goes to the first phase after the previous one in the order largest remainder first, lower index first among equal remainders; `None` only when no phase is left. Total. | `tie-to-higher-index` | proved |
| `plan::allocate` (with `shares`, `hand_out`) | `Plan.allocate_spec`, `allocate_sum_exact`, `allocate_keeps_minimums`, `allocate_infeasible_exact` | On `Done` the seconds sum exactly to the budget and every phase keeps its minimum; `Infeasible` exactly when the shapes agree and the minimums sum (fitting `u64`) exceeds the budget. Total. | `leftover-dropped`, `minimum-not-added`, `infeasible-clamped` | proved |
| `review::ladder_step` | `Review.ladder_step_spec`, `error_resets`, `due_is_future`, `early_clean_is_practice`, `promotion_needs_two_days`, `rung_bounded`, `rollback_refused` | An error puts the word on the first rung, due the next day, with no streak; the next due day is after the outcome's day; only a clean completion on or after the due day moves the word (earlier clean typing is `Practice`); the rung rises by one only after a clean day strictly later than a counted one; the rung stays on the ladder; a completion before the counted clean day never moves the word. Total. | `error-keeps-rung`, `due-today`, `early-clean-counts`, `same-day-promotes`, `first-clean-promotes`, `rung-wraps`, `rollback-accepted` | proved |
| `review::is_due` | `Review.is_due_spec` | Due exactly on or after the due day. Total. | `due-strictly-after` | proved |
| `label::of` | `Label.fresh_iff_unseen`, `again_is_reinforcement` | `Fresh` exactly when the item was not served before, is not a reinforcement or a due review, its list has not wrapped and its passage is outside the no-repeat window; `Again` exactly for a reinforcement. Total. | `repeat-shown-fresh`, `cycle-not-labelled`, `again-for-due` | proved |
| `cycle::advance` | `Label.wrap_exact`, `advance_total` | The list wraps exactly at its last index and the next index is inside the list. Total. | `wrap-off-by-one` | proved |
| `focus::decay_weight` | `Focus.decay_total`, `decay_weight_spec`, `decay_one_at_zero`, `decay_halves`, `decay_antitone` | `WEIGHT_ONE` (2^16) at age 0, exactly `WEIGHT_ONE / 2^k` after `k` half-lives, linear in between, and never more for an older session. Total. | `decay-grows`, `decay-skips-halving` | proved |
| `focus::posterior_bp` | `Focus.posterior_total`, `posterior_spec`, `posterior_in_range`, `posterior_prior_at_zero`, `posterior_monotone_errors` | `(errors + α·ONE)·10000 / (attempts + (α+β)·ONE)` exactly; at most 10,000 when errors never exceed attempts; the prior mean with no evidence; more errors never lower it. Total. | `posterior-drops-prior` | proved |
| `focus::hesitation_bp` | `Focus.hesitation_in_range`, `hesitation_needs_samples` | Within 0..=10,000; 0 below the sample minimum. Total. | `hesitation-ignores-minimum` | proved |
| `focus::qualifies` (with `signal`) | `Focus.qualifies_spec`, `signal_spec`, `sparse_never_qualifies`, `quiet_never_qualifies` | Qualifies exactly with enough weighted attempts and a positive signal (the weighted error excess over the group rate and the weighted hesitation, each above its threshold); sparse evidence and a quiet skill never qualify. Total. | `sparse-qualifies`, `threshold-inverted` | proved |
| `focus::pick` | `Focus.pick_spec`, `pick_sound`, `pick_maximal` | A picked candidate is present, not yet chosen and qualifies; no qualifying unchosen candidate has a greater signal, the lower index first among equals. Total. | `pick-ignores-chosen`, `pick-first-not-best` | proved |
| `evidence::pair_first_correct` | `Evidence.pair_correct_iff_both` | A transition is first-correct exactly when the previous key's first attempt was correct and this key matched. Total. | `pair-ignores-previous` | proved |
| `evidence::clean_interval` | `Evidence.interval_reason_exact`, `interval_timed_iff` | `Timed g` exactly when the anchor is the previous position, the key matched, no pause separates them (same segment ordinal) and `0 < g = active - anchor ≤ ceiling`; every other answer exactly under its condition. Total. | `interval-crosses-pause`, `interval-zero-gap`, `interval-nonadjacent`, `interval-on-error`, `ceiling-off-by-one` | proved |
| `slots::substitute` | `Slots.substitute_spec`, `never_displaces_due`, `never_displaces_target`, `no_duplicate_in_exercise` | A due review and a target slot are never replaced, and a word already in the exercise is never placed again; only a review or broad slot without a due review takes it. Total. | `substitute-any-review`, `substitute-target`, `substitute-ignores-present` | proved |
| `queue::admit` | `Queue.admit_spec`, `admit_no_duplicate`, `admit_bounded`, `per_word_bound` | An admitted word is not already queued, the queue stays within capacity, and no word is repeated more than its per-session limit. Total. | `admit-duplicate`, `capacity-off-by-one`, `per-word-ignored` | proved |
| `lanes::admissible` | `Lanes.admissible_spec` | The word-level rules exactly: refused at the per-block occurrence cap, at the consecutive cap for the same word, at the focus-owned cap for a focused target slot. Total. | `word-cap-ignored`, `focus-cap-ignored`, `consecutive-cap-ignored` | proved |
| `lanes::record` | `Lanes.record_spec`, `never_overrun`, `word_cap`, `focus_cap`, `consecutive_cap`, `record_refuses_inadmissible` | A recorded slot never overruns its lane quota, the word cap, the consecutive cap (a different word restarts the run at one) or the focus-owned cap; a word `admissible` refuses is never recorded. Total. | `quota-off-by-one`, `record-always-ok` | proved |
| `lanes::gap_admissible` | `Lanes.repeat_gap_spec` | A target word may recur exactly when it was not served before or the current exercise is at least the minimum gap after its last one (no overflow). Total. | `gap-off-by-one`, `gap-ignored` | proved |
| `lanes::complete` | `Lanes.complete_block_exact` | Complete exactly when every lane met its quota. Total. | `complete-allows-under` | proved |
| `select::utility` | `Select.utility_in_range`, `utility_monotone` | The weighted mean `sum(w*t)/sum(w)` of the four basis-point terms (0 when every weight is 0), never above 10,000; raising any term never lowers it. Total. | `utility-unnormalized`, `utility-subtracts-hesitation` | proved |
| `select::scan` | `Select.scan_spec`, `scan_only_eligible`, `scan_optimal`, `scan_none_iff_no_eligible`, `scan_bounded` | `TooLarge` exactly when the vector exceeds the bound (nothing is scanned); a returned index is eligible and no eligible candidate has a greater `(utility, tie_break, id)`, the first winning among equal keys; `Empty` exactly when nothing is eligible. Total. | `scan-ignores-eligibility`, `scan-keeps-first`, `scan-drops-best`, `scan-bound-off-by-one` | proved |
| `progress::track_valid` | `Progress.track_valid_spec`, `valid_accuracy_at_most_full`, `valid_track_accuracy_in_range` | A valid track has `first_correct <= first_attempted <= content`, and its first-pass accuracy basis points are computed, never over-full and at most 10000 (when the scaled numerator fits `u64`). Total. | the three above and `valid-skips-ordering` | proved |
| `keypad::class` | `Keypad.class_spec`, `digit_iff_ascii_digit` | The keypad alphabet exactly: `0`–`9` digits, `.` and `,` separators, `+ - * /` operators, everything else outside; a key is a digit exactly when its code is 48–57, so no operator or separator enters the digit numerator. Total. (#102) | `operator-is-digit`, `comma-outside` | proved |
| `keypad::step` | `Keypad.step_spec`, `reject_absorbing`, `outside_rejects`, `no_adjacent_operators`, `one_separator_per_operand` | The RFC's entry-grammar table (`sign? operand (operator operand)*`): nothing leaves `Reject`, an outside key rejects, an operator after an operator or a sign rejects, a second separator in one operand rejects. Total. | `adjacent-operators-accepted`, `second-separator-accepted` | proved |
| `keypad::accepting` | `Keypad.accepting_spec` | Only after a digit (`Whole`, `Fraction`): an entry never ends in an operator, a sign or a separator. Total. | `trailing-operator-accepted` | proved |
| `keypad::well_formed` | `Keypad.well_formed_spec` | The grammar run over every code of the string from `Start`, accepted only after a digit; the empty string is rejected. Total. | `well-formed-skips-last` | proved |
| `keypad::family_at` | `Keypad.family_at_spec`, `family_at_total`, `operators_off_digits_only`, `disabled_never_served`, `empty_mix_is_plain` | With `r = position mod cycle`, the family whose run of consecutive positions (plain, decimal, signed, operation, chain) holds `r`, so a whole cycle serves each family exactly its weight; never a zero-weight family; only plain or decimal with operators off; plain for an empty mix. Total. | `family-boundary-off-by-one`, `operators-off-ignored` | proved |
| `keypad::carries` | `Keypad.carries_spec` | Which family can carry which focus skill: digits anywhere, a separator not in plain entries, an operator in operations and chains (and `+`/`-` as a sign), no outside key and no operator pair. Total. | `plain-carries-operator` | proved |
| `keypad::focus_admissible` | `Keypad.focus_admissible_spec` | A numpad focus exactly when a family the session may serve carries it; never an outside key; never an operator with operators off. Total. | `focus-ignores-operators-off` | proved |

The "proved" badges above are the gate's; if the table and `proofs/claims.json`
ever disagree, `proofs/claims.json` wins.

### Not established (and why)

These are not proved, and nothing in this record should be read as claiming
them.

| Property | Badge | State |
|---|---|---|
| That `AttemptLedger::apply` passes the buffer length as the position, the right `same`, the number of matching positions and the right word index to the ledger kernel; the buffer push/pop and the character comparison | tested | `crates/core/tests/ledger_properties.rs` and the scoring fixtures. Every decision in the step is proved (`ledger::*`); this is the plumbing around it. |
| The store reads the receipt and latest sequence correctly, the SQL transaction is atomic, the receipt insert and the session update commit together | tested | `crates/data/src/tests/checkpoints.rs` and `disk.rs`. The kernel only decides from facts it is given. |
| Durable acknowledgement ordering: an acknowledgement is never observed before the commit (`AckIsDurable`), single-flight dispatch, retry after failure, and a clean exit only after the final acknowledgement | model-proved (bounded) | `models/CheckpointSave.tla`, mapped to `engine::storage`, `SaveWorker`, `ProgressStore::apply_checkpoint` and `checkpoint::admit` (see *Protocol models*). Correspondence to the Rust is by review and the named runtime tests, not by proof. The kernel proves the credit decision (`admit`). |
| Display rounding and formatting (`as_f64`, percent labels), the UI comparison with earlier sessions | tested | f64 is outside the kernel by construction. |
| That a feasible allocation never ends in `Overflow` (`pick` always finds a phase because the leftover is below the phase count) | tested | `crates/core/src/plan.rs` compares the kernel with the sort-based largest-remainder rule on every small input. |
| VL-01 fairness (liveness), VR-01 replay equivalence | model-proved; tested | VL-01: the safety half is proved (`Queue.served_within_rank_plus_one`: no insertion ahead, the `(q+1)`-th service serves the item); that services keep happening is `FeedbackLoop.tla`'s `DueEventuallyServed` under weak fairness, bounded. VR-01: deterministic trace replay (twelve journeys; a tampered trace fails at its first divergence) and the dependency test that the driver and runtime reach scoring only through the engine; not proved. See *Assurance manifest*. |
| That `cargo tauten check`'s findings are all the bugs there are | not-established | A finding is a departure from a profile, not a defect count (tauten's own benchmark: 0 of 120 sampled findings were reachable defects). |

### Trust boundary

Trusted, not proved: Charon, Aeneas and its Lean library, Lean, mathlib, rustc
(that the MIR Charon reads means what the Rust means), Docker and the pinned
image; the claim that a `settled`/`Counted` result is used as the ledger uses
it (the Rust callers); the hand-copied field conversions
`TrackProgress -> TrackCounters` and `LedgerCounters` accessors; the OS and
SQLite for the store. The proofs are about a `no_std` translation of the
kernel with `usize` read as the platform word; `count_first` needs no bound
beyond the slice length.

`proofs/TRUST.md` lists the same items in the generated template's form.

## Assurance manifest

Every handover claim id of `formal/claims.json` (frozen) is bound in
`assurance/claims.toml` to the Lean theorems that prove it, the TLC models
that check its interleavings and the runtime tests that exercise the
production path (#91). `cargo xtask assurance` fails when an id has no
entry, a theorem is not recorded `proved` (every mutant killed) in
`proofs/claims.json`, a model is not `mapped`, a test does not exist, or a
status claims more than its evidence; `cargo xtask gate correspondence`
also runs the named tests. Lean stands in for the handover's Verus and
TLAPS (`docs/decisions/0009-lean-for-verus-and-tlaps.md`).

<!-- assurance:begin (generated by cargo xtask assurance --update) -->

| Id | Claim | Status | Lean | Models | Runtime tests | Assumptions |
|---|---|---|---|---|---|---|
| VP-01 | async admission | proved | `Ticket.accept_iff_fresh`<br>`Ticket.at_most_once`<br>`Ticket.stale_error_never_replaces`<br>`Ticket.accepted_fresh` | `WorkerResults` | `cadence-engine::a_duplicate_result_applies_once`<br>`cadence-engine::late_results_from_an_older_epoch_change_nothing` | The engine raises a job kind's epoch on restart and hands out increasing request ids (tested; Ticket.accepted_fresh assumes it as the world's rule). |
| VP-02 | bounded completion retention | proved | `Ticket.completion_retained` | `WorkerResults` | `cadence-engine::a_storm_of_stale_results_leaves_the_table_bounded` | Bounded storage is the job table's fixed slots (one per kind); the storm test measures it, the proof covers retention and at-most-once completion. |
| VP-03 | durable checkpoint | proved | `Checkpoint.admit_spec`<br>`Checkpoint.applied_sequence_never_reapplies`<br>`Progress.credit_once_spec`<br>`Save.single_flight`<br>`Save.ack_monotone`<br>`Save.failed_tail_named`<br>`Save.clean_exit_needs_final_ack`<br>`Chunks.admit_spec`<br>`Chunks.conflict_on_changed_payload` | `CheckpointSave` | `cadence-data::tests::checkpoints::lost_ack_retry_after_reopen_returns_exact_original_key`<br>`cadence-data::tests::learning::retries_store_chunks_once_and_writes_stay_bounded`<br>`cadence-engine::the_recorded_tape_replays_to_the_same_commands` | SQLite commits the checkpoint transaction atomically; that an acknowledgement is never observed before the commit (AckIsDurable) is checked by CheckpointSave.tla, bounded, not proved. The engine reports the save events where save.rs says (trusted; the tape and the session tests exercise it). |
| VP-04 | causal and durable barriers | proved | `Barrier.no_early_return`<br>`Barrier.done_is_drained`<br>`Barrier.durable_covers_watermark` | `HeadlessBarrier` | `cadence::a_causal_barrier_waits_for_the_follow_up`<br>`cadence::a_durable_barrier_covers_its_watermark_only` | The driver counts the scope (children inherit their parent's causal group) as tested; the counts are the world's in Barrier.done_is_drained. |
| VP-05 | headless request admission | proved | `Request.new_iff_greater`<br>`Request.only_new_mutates`<br>`Request.applied_once`<br>`Request.cache_bounded` | `RequestCache` | `cadence-driver::repeats_replay_conflict_or_expire`<br>`cadence-driver::each_rejection_class_has_its_code_and_mutates_nothing` | The driver looks the id up in the cache it keeps (tested). |
| VK-01 | immutable first outcomes | proved | `First.settle_write_once`<br>`First.mistake_stays_an_error`<br>`Ledger.first_write_once`<br>`Ledger.over_bound_rejects`<br>`Progress.credit_once_spec` | none | `cadence-core::first_outcomes_are_write_once`<br>`cadence-core::correction_cannot_erase_first_errors`<br>`cadence-core::ledger::tests::first_correct_later_edited_stays_correct` | AttemptLedger passes the buffer length, comparison and word index to the ledger kernel as tested (docs/TAUTEN.md, Not established). |
| VK-02 | checked metric arithmetic | proved | `Ratio.fraction_spec`<br>`Ratio.wpm_spec`<br>`Ratio.accuracy_in_range`<br>`Counters.content_step_keeps_inv` | none | `cadence-core::metrics::tests::wpm_matches_fixture_arithmetic`<br>`cadence-core::metrics::tests::empty_attempts_yield_none_everywhere` | Display rounding (f64) is outside the kernel and tested only. |
| VK-03 | exact budget allocation | proved | `Plan.allocate_sum_exact`<br>`Plan.allocate_keeps_minimums`<br>`Plan.allocate_infeasible_exact` | none | `cadence-trainer::all_cli_track_presets_keep_exact_budget`<br>`cadence-trainer::plan::tests::infeasible_budget_and_tiny_corpus_fail_explicitly` | none |
| VK-04 | bounded eligible candidate selection | proved | `Select.scan_only_eligible`<br>`Select.scan_optimal`<br>`Select.scan_bounded`<br>`Lanes.admissible_spec` | none | `cadence-trainer::caps_are_filtered_before_ranking_with_smallest_legal_scan`<br>`cadence-trainer::candidate::tests::kernel_scan_matches_the_previous_rule` | none |
| VK-05 | quota and repetition caps | proved | `Lanes.never_overrun`<br>`Lanes.word_cap`<br>`Lanes.focus_cap`<br>`Lanes.complete_block_exact`<br>`Queue.per_word_bound` | none | `cadence-trainer::lanes::tests::quotas_never_overrun`<br>`cadence-trainer::shipped_startup_replays_many_seeds_and_obeys_caps` | none |
| VK-06 | review queue integrity | proved | `Queue.fifo_admit_spec`<br>`Queue.unique_members`<br>`Queue.admission_keeps_rank`<br>`Slots.never_displaces_due`<br>`Review.is_due_spec` | `FeedbackLoop` | `cadence-trainer::review::tests::serving_removes_membership_so_no_double_service`<br>`cadence-trainer::the_due_queue_has_no_second_copy_in_the_trainer` | none |
| VL-01 | conditional review fairness | model-proved | `Queue.rank_decreases`<br>`Queue.served_within_rank_plus_one` | `FeedbackLoop` | `cadence-trainer::plan::tests::due_missed_words_fill_review_slots_first` | No insertion ahead of a due item (admission only appends; proved) and services keep happening while it stays eligible: weak fairness in FeedbackLoop.tla's DueEventuallyServed, checked to a bound, not proved. |
| VR-01 | shared execution and replay | tested | none | none | `cadence-driver::driver_and_runtime_reach_scoring_only_through_the_engine`<br>`cadence::a_recorded_session_replays_and_divergences_are_located` | Replay equality is established by deterministic trace replay and the dependency test, not by proof; timing and randomness are explicit inputs (virtual clock, seeded plans). |

<!-- assurance:end -->

## Protocol models (TLC)

`tools/tlc_gate.py` runs every model in `models/claims.toml` with the pinned
TLC 1.7.4 as part of `cargo xtask quality` (and so `./ci quality` and the
`check` workflow): each positive configuration must find no error and each
mutant must fail on exactly the invariant it names. A missing or wrong TLC
jar, a timeout, an unresolved production symbol or runtime test, or a stale
registry snapshot fails it. These are **bounded** checks of an abstract
model: the strongest badge is `model-proved`, and only for a `mapped` model,
whose correspondence to the named Rust is by review plus the named runtime
tests, not by proof. The table is generated from the registry.

<!-- models:begin (generated by tools/tlc_gate.py --update) -->
| Model | Invariants | Mutants that must fail | Production symbols | Badge |
|---|---|---|---|---|
| `formal/DurableCheckpoint.tla` | TypeOK, AckIsDurable, NoDoubleCredit | `DurableCheckpoint-early-ack.cfg` → `AckIsDurable`<br>`DurableCheckpoint-double-credit.cfg` → `NoDoubleCredit` | none; blocked on superseded for production by models/CheckpointSave.tla (#30); kept as the handover's design probe for crash and reopen | design-probe (not mapped) |
| `formal/AsyncAdmission.tla` | TypeOK, AcceptedFresh, AtMostOnce | `AsyncAdmission-no-epoch.cfg` → `AcceptedFresh`<br>`AsyncAdmission-no-pending.cfg` → `AtMostOnce` | none; blocked on superseded for production by models/WorkerResults.tla (#75); kept as the handover's design probe | design-probe (not mapped) |
| `formal/CausalBarrier.tla` | TypeOK, NoEarlyReturn | `CausalBarrier-early-return.cfg` → `NoEarlyReturn` | none; blocked on #4: the headless driver and its barriers are not shipped | design-probe (not mapped) |
| `models/CheckpointSave.tla` | TypeOK, AckIsDurable, NoDoubleCredit, SingleFlight, CleanExitIsDurable, FailedTailIsNamed, NoScoreWhileOverdue, StallLosesNothing, ChunksAppendOnly, EvidenceCountedOnce, NoGap | `CheckpointSave-two-in-flight.cfg` → `SingleFlight`<br>`CheckpointSave-early-ack.cfg` → `AckIsDurable`<br>`CheckpointSave-double-credit.cfg` → `NoDoubleCredit`<br>`CheckpointSave-quit-before-ack.cfg` → `CleanExitIsDurable`<br>`CheckpointSave-score-while-overdue.cfg` → `NoScoreWhileOverdue`<br>`CheckpointSave-stall-drops-tail.cfg` → `StallLosesNothing`<br>`CheckpointSave-rewrite-chunk.cfg` → `ChunksAppendOnly`<br>`CheckpointSave-append-on-replay.cfg` → `EvidenceCountedOnce`<br>`CheckpointSave-skip-chunk.cfg` → `NoGap` | `cadence_engine::storage::{dispatch_checkpoint, save_result, retry_save, request_exit, watchdog}`<br>`cadence_runtime::writer::SaveWorker`<br>`cadence_data::store::ProgressStore::apply_checkpoint`<br>`cadence_kernel::checkpoint::admit`<br>`cadence_kernel::session::overdue`<br>`cadence_kernel::chunks::{admit, watermark_ok}`<br>`cadence_kernel::save::step`<br>`cadence_data::chunk_rows::append`<br>`cadence_engine::learning::ChunkLog` | model-proved (bounded) |
| `models/SessionFlow.tla` | TypeOK, ClockStoppedUnlessRunning, NoScoreOutsidePhase, InterludeGrace, EndEarlyIsUnfinished, PauseKeepsReason, CatchUpKeepsOtherPauses, ReviewNeverUncompletes | `SessionFlow-score-while-paused.cfg` → `ClockStoppedUnlessRunning`<br>`SessionFlow-deadline-inclusive.cfg` → `NoScoreOutsidePhase`<br>`SessionFlow-enter-skips-interlude.cfg` → `InterludeGrace`<br>`SessionFlow-early-end-completed.cfg` → `EndEarlyIsUnfinished`<br>`SessionFlow-ack-resumes-any-pause.cfg` → `CatchUpKeepsOtherPauses`<br>`SessionFlow-review-end-uncompletes.cfg` → `ReviewNeverUncompletes` | `cadence_kernel::session::step`<br>`cadence_kernel::session::settle`<br>`cadence_kernel::time::in_window`<br>`cadence_engine::flow::{transition, pause_for, resume, end_early, interlude_settled}`<br>`cadence_engine::practice::{advance_clock, advance_phase}` | model-proved (bounded) |
| `models/FeedbackLoop.tla` | TypeOK, NoLostMiss, NoFalsePromotion, SameSessionNeverPromotes, EvidenceCountedOnce, DueNotDisplaced, QueueBounded, DueEventuallyServed (temporal) | `FeedbackLoop-drop-refused-miss.cfg` → `NoLostMiss`<br>`FeedbackLoop-promote-same-day.cfg` → `NoFalsePromotion`<br>`FeedbackLoop-closing-review-promotes.cfg` → `SameSessionNeverPromotes`<br>`FeedbackLoop-append-checkpoints.cfg` → `EvidenceCountedOnce`<br>`FeedbackLoop-reinforce-any-review-slot.cfg` → `DueNotDisplaced`<br>`FeedbackLoop-admit-duplicate.cfg` → `QueueBounded`<br>`FeedbackLoop-starve-due.cfg` → `DueEventuallyServed` | `cadence_kernel::review::ladder_step`<br>`cadence_kernel::queue::admit`<br>`cadence_kernel::review::{fifo_admit, fifo_serve}`<br>`cadence_kernel::slots::substitute`<br>`cadence_engine::learning::{open, close, enqueue}`<br>`cadence_trainer::learner::due_words`<br>`cadence_data::learning_rows::{save_header, fold_chunk}`<br>`cadence_data::store::bootstrap` | model-proved (bounded) |
| `models/RequestCache.tla` | TypeOK, AtMostOnceApply, ConflictNeverMutates, ExpiredNeverMutates, CacheBounded | `RequestCache-replay-reapplies.cfg` → `AtMostOnceApply`<br>`RequestCache-conflict-applies.cfg` → `ConflictNeverMutates`<br>`RequestCache-evicted-reexecutes.cfg` → `ExpiredNeverMutates` | `cadence_kernel::request::admit`<br>`cadence_kernel::request::evict`<br>`cadence_driver::stream::{admit}`<br>`cadence_driver::protocol::{handle}` | model-proved (bounded) |
| `models/HeadlessBarrier.tla` | TypeOK, NoEarlyReturn, ChildBeforeDrain, DurableCoversWatermark, LaterWorkExcluded | `HeadlessBarrier-early-return.cfg` → `NoEarlyReturn`<br>`HeadlessBarrier-child-after-drain.cfg` → `ChildBeforeDrain`<br>`HeadlessBarrier-ack-below-watermark.cfg` → `DurableCoversWatermark` | `cadence_kernel::barrier::causal`<br>`cadence_kernel::barrier::durable`<br>`cadence_engine::storage::{dispatch_checkpoint, save_result}`<br>`cadence_driver::headless::{barrier, deliver, absorb}` | model-proved (bounded) |
| `models/WorkerResults.tla` | TypeOK, AcceptedFresh, AtMostOnce, CompletionRetained | `WorkerResults-no-epoch.cfg` → `AcceptedFresh`<br>`WorkerResults-no-pending.cfg` → `AtMostOnce`<br>`WorkerResults-drop-full-slot.cfg` → `CompletionRetained` | `cadence_kernel::ticket::admit`<br>`cadence_engine::jobs::{start, restart, result, consume}` | model-proved (bounded) |
| `models/CodeRetirement.tla` | TypeOK, DisplayAfterCommit, OneOwner, FreshSuccess, FreshFailure, AtMostOneDisplay, RetirementPersists | `CodeRetirement-early-ack.cfg` → `DisplayAfterCommit`<br>`CodeRetirement-duplicate-grant.cfg` → `OneOwner`<br>`CodeRetirement-stale-success.cfg` → `FreshSuccess`<br>`CodeRetirement-stale-failure.cfg` → `FreshFailure`<br>`CodeRetirement-replay.cfg` → `AtMostOneDisplay`<br>`CodeRetirement-restart.cfg` → `RetirementPersists` | `cadence_kernel::code_coach::allocation_step`<br>`cadence_core::retirement::delivery::Stream::step`<br>`cadence_engine::programming::{request_next, deliver, open_program, close_program, program_receipt, program_effect}`<br>`cadence_trainer::packs::bank::admission::PendingCheck::{exercise, release}`<br>`cadence_runtime::writer::SaveWorker::{open_checks, try_retire, try_retirement, drain_retirement}`<br>`cadence_data::retirement::{begin_checks, retire, validate}` | model-proved (bounded) |
<!-- models:end -->

## Result of the last gate run

2026-12-18 · #111: the pinned full proof gate on `1b9889023798b3181d682a51c1b90a96fee08b1c` verified extraction, drift, build, axiom audit and all 171 source mutants. 85/85 claims proved, naming 216 distinct theorems. Tauten check and `cargo xtask gate verify` passed against the resulting receipt.

### Earlier gate records

Recorded by `cargo +1.98.0 tauten proofs` into `proofs/claims.json`; the
summary line, the per-claim outcomes and the mutant results are copied below
from that run (see the commit that adds `proofs/claims.json`).

Command: `cargo tauten proofs --level ship` for rc.2 (#102), gating a
snapshot of `7c53fc7` (re-running the mutants of the 8 claims whose inputs
changed, 13 mutants, and reusing the other kills of the rc.1 runs); exit 0:

```text
tauten: ship level: 8 of 80 claim(s) re-calibrated (13 mutant(s) run), 72 reused
tauten: 80 of 80 claim(s) proved (recorded in proofs/claims.json)
```

80 claims naming 205 distinct theorems; all 159 `[[mutant]]` entries are
`killed`, each by a theorem of its claim. Every claim has outcome `proved`
and badge `proved`. New since rc.1: the seven `keypad` claims (#102).

The rc.1 record, kept for history:

Command: `cargo +1.98.0 tauten proofs` for rc.1, in two runs. The full
level (every mutant) gated a snapshot of `9981d20` and proved 71 of 73
claims: every mutant was killed, and the two save-machine claims failed the
totality audit (their total theorem assumed the invariant). After
`1500bfd` added the unconditional `Save.step_total` and
`Save.initial_spec`, `--level ship` gated a snapshot of `db1ed2c`
(re-running the mutants of the claims whose inputs changed, reusing the
other kills of the full run); exit 0:

```text
tauten: gating a snapshot of commit db1ed2c7c1862afc5e0ef1dca05818e74ba9c64c
tauten: proof gate exited with exit status: 0
tauten: 73 of 73 claim(s) proved (recorded in proofs/claims.json)
```

191 theorems; all 157 mutants (distinct `[[mutant]]` entries) were `killed`,
each by the theorem it targets. Every claim has outcome `proved` and badge
`proved`. New since beta.2: `ticket::admit` (#75), `comparison::same_basis`
(#77) and `settings::takes_effect` (#79).

The release commit passes the TLC gate (`tools/tlc_gate.py`: every mutant
failing on the invariant it names, `WorkerResults.tla` included), the
headless gate (`cargo xtask gate headless`: all twelve H-05 journeys, and a
tampered trace failing at its first divergence) and the corpus gate.

The beta.2 run (`eb290fd`): 62 of 62 claims, 152 theorems, all 128 mutants
killed; its first attempt on `a8ae584` audited `request::evict` as not
established until `evict_iff_full` became the total theorem.

The beta.1 run (`aaee544`): 57 of 57 claims, 142 theorems, all 120 mutants
killed (its record said 127, counting a mutant once per claim it targets).
The alpha.7 run (`5c30795`): 53 of 53 claims, 130 theorems, all 116 mutants
killed. The alpha.6 run (`4da39a6`): 49 of 49 claims, 123 theorems, all 108 mutants
killed. The run before (#32): 27 of 27 claims, all 48 mutants killed. The previous
run (#29, 17 of 17 with 33 mutants) carried temporary `[[amend]]` entries for
the retired time claims, dropped after that record as tauten requires. The description of the earlier run follows.

Stages: tools ok, extract ok, drift ok (committed `proofs/Extracted/` equals a
fresh translation), `lake build` ok, axiom and coverage audit ok (only
`propext`, `Classical.choice`, `Quot.sound`; 90 audited theorems including
tauten's vendored machine lemmas), mutant calibration ok: all 34 mutants
`killed`, each by at least one directly failing theorem. Every claim has
outcome `proved` and badge `proved`; none is `proved-under` (the claims take
no assumptions). Two mutant anchors had been reflowed by rustfmt in an earlier
run and reported `error`; they were fixed and re-run before this record.

On 2026-11-26 (#29) the claims for `time::active_time`, `pause_total` and
`pause_total_loop` were retired by `[[amend]]`: production never called them
(active time is `TimingSegments`), so they proved a second copy. The proved
`time::segment_active` replaced them and is what `TimingSegments` calls.

A claim for `checkpoint::latest_after`, a helper with no production caller,
was removed (with an `[[amend]]` that was dropped again after this record);
no-double-credit is stated over `admit` alone.

## Findings before and after

| Run | Command | Result |
|---|---|---|
| Advisory trial (disposable copy, nothing written) | `cargo +1.98.0 tauten check --structure-only --no-baseline --assume-tier '*=core' --assume-tier cadence=edge --assume-tier xtask=edge --format json` | exit 1: 55 findings (34 errors, 21 warnings): `TAU-X001` 23, `TAU-X002` 10 (lint exceptions without a reason or crate-wide), `TAU-X003` 21 (manifest lint table), `TAU-H001` 1 (release overflow checks). Saved as `evidence/tauten/advisory-trial.jsonl`. |
| First full check with the tiers above | `cargo +1.98.0 tauten check --format json` | exit 1: 77 findings (68 errors, 9 warnings), all in `cadence-core`, `cadence-trainer`, `cadence-tui`. Clippy-decided rules in downstream crates were masked until `cadence-core` compiled, so more surfaced as each layer was fixed. |
| After | `cargo +1.98.0 tauten check` | exit 0: 0 errors, 1 warning (`TAU-M001`, `crates/data/src/transfer.rs:123`: `rusqlite::backup::StepResult` is `#[non_exhaustive]`, so a wildcard arm is required). |

`cargo tauten obligations`: 0 obligations in kernel crates (the kernel uses
checked and saturating operations only).

Findings fixed at the cause (none were baselined, no baseline file exists):

- `TAU-N002` (lossy `as`): `From`/`try_from` throughout, `Track`, `KeyLane` and
  `PlannerMode` digest bytes come from explicit `digest_tag` matches (same
  bytes as before), `UnitCount::from_len` for slot counts, `i64::MAX.unsigned_abs()`
  replaced by the kernel's `COUNTER_MAXIMUM`. Three `as f64`/`as u16` casts that
  have no lossless alternative carry a reasoned `#[expect(clippy::as_conversions)]`
  (`Ratio::as_f64`, two helpers and `basis_points` in `learner.rs`).
- `TAU-E001` (`map_err(|_| ..)`): 36 closures bind a named parameter. The
  discarded errors are `TryFromIntError`, `Utf8Error`, a thread-join payload
  and similar values that carry no information the typed domain error does not
  already state; no source field was added to any error enum.
- `TAU-M001` (wildcard arms): `CoreError`, `EventKind`, `Key`, `Applied`,
  `Screen`, `ScreenView` and `UnitSpan` matches list their variants.
- `TAU-P002`, `TAU-E003`: `SessionId::FIRST` uses `NonZeroU64::MIN`; the hex
  rendering no longer discards a `fmt::Write` result.
- `TAU-X001/X002`: test-module `#![allow(..)]` became `clippy.toml` test
  allowances (the same four the tauten profile makes: unwrap, expect, panic,
  indexing, in tests) plus `#![cfg(test)]` on integration-test crates; the two
  test files that need arithmetic carry a reasoned `#[expect]` on the module
  declaration.
- `TAU-X003`: workspace `cast_possible_truncation`, `cast_possible_wrap`,
  `integer_division` are `deny` (they were `warn` under `-D warnings`, so
  nothing new fires); `as_conversions` and `cast_sign_loss` are added as `deny`.
- `TAU-H001`: `[profile.release] overflow-checks = true`. This is an owner
  decision that changes release behaviour (an overflow panics instead of
  wrapping); production arithmetic is checked, so it should never trigger. It
  is listed under "Unresolved questions" in the RFC.

## Baseline

None. There were no reviewed legacy findings that could not reasonably be
fixed; `tauten-baseline.json` is not created. The one remaining warning
(`TAU-M001` on a `#[non_exhaustive]` third-party enum) is not error-level and
needs no baseline entry.

## Limits

- The proofs are about `crates/kernel`, 470 lines. The reducer, the ledger's
  buffer and word flags, the store, the corpus/learner/planner and the UI are
  not proved.
- The proof gate is not part of the offline product gate. It needs Docker, the
  20 GB image and network access in a fresh container; a pinned offline
  Compose service for it, and a Buildbot step, are not done.
- `docs/07-assurance.md`, `docs/08-build-release.md` and `README.md` still
  describe Verus. They are hash-pinned handover documents (`MANIFEST.sha256`);
  this record and `AGENTS.md` supersede them for kernel proofs. `formal/claims.json`
  still lists VK-01/VK-02 and VP-03 as pending; it is pinned too, so the
  mapping from those IDs to the claims above is recorded here, not there:

  | Handover ID | Covered by | Coverage |
  |---|---|---|
  | VK-01 first outcomes write-once | `first::settle`, `count_first`, `counters::*` | Decision proved; ledger plumbing tested |
  | VK-02 checked metric arithmetic | `ratio::*`, `time::*`, `progress::*` | Proved for the listed functions |
  | VP-03 durable checkpoint | `checkpoint::admit` (store credit), `progress::credit_once` and `progress::merge` (engine credit), `save::step` (the engine's save protocol, #89), `chunks::admit` (store evidence, #11) | Decisions proved; the save protocol's single flight, monotone acknowledgements, named failed tail and clean exit are proved for every reachable state of `save::step`; its interleaving with the worker and the store (`AckIsDurable`) stays model-checked (`models/CheckpointSave.tla`) |

- Floating-point display and every f64 in the learner model are outside the
  kernel and unverified.
- `cargo xtask quality` fails in this checkout at the handover-contract step
  because `evidence/model-checks/*.cfg.log` are absent here (they are
  generated by the model gate); it also reports `AGENTS.md` as changed
  against `MANIFEST.sha256`, which resolves when this branch merges with the
  branch that unpins it.
