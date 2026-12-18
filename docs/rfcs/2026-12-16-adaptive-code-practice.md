---
rfc: 2026-12-16-adaptive-code-practice
title: Adaptive code practice and fresh snippet checks
status: accepted
implementation: in-progress
authors: [astra]
created: 2026-12-16
updated: 2026-12-18
issue: https://github.com/cadence-typing/cadence/issues/108
milestone: 0.1.0-rc.5
supersedes: []
superseded_by: []
blocked_on: [https://github.com/cadence-typing/cadence/issues/112]
---

# RFC: Adaptive code practice and fresh snippet checks

## Proof obligations first

No score or clock change. Require totality and these exact Lean theorems over extracted `cadence_kernel::code_coach` before wiring. Reuse [transition claims](2026-12-16-personal-transition-coaching.md) including the accuracy guard and negative control. The five local kernel claims below are proved on `c278e6f` (13 new source mutants killed); the adapters and end-to-end protocol are separate obligations.

| Entry → intended caller | Exact theorem | Mutant that must fail |
|---|---|---|
| `compatible` → trainer history | `compatible_exact`: live complete coach, layout, language, pack and bank digests, policy and role agree | ignore pack digest |
| `contains_pair` → trainer index | `contains_pair_exact`: adjacent ordered decoded units inside one snippet | accept one colon for `::` or reverse the pair |
| `choose` → pack planner | `choose_exact`: same eligible ordered candidates and seeded tie input give the same bounded choice or no choice | admit a check family into practice, choose outside the prefix |
| `check_slot` → trainer | `check_slot_exact`: matched reserved family, fresh ID, correct stage and day, no repeats | ignore retirement or permit same-day follow-up |
| `allocation_step` → engine | `allocation_step_exact`: reveal only after matching durable retirement | reveal on request or stale receipt |

Model request → commit → acknowledgement → display in TLC, map each action to the production machine and writer through `models/claims.toml` and its generated `models/claims.json` (the original `formal/claims.json` is frozen). Check no premature reveal and no duplicate allocation across abort, crash, stale acknowledgement, retry and replay. Require named counterexamples for early display and duplicate grant. Lean covers local decisions, not SQLite durability. Test decoding, indexed candidates against a scan, digest construction, seed stream, migration and crash recovery. Authored difficulty and learning are not proved.

## Daily phase amendment — [#124](https://github.com/cadence-typing/cadence/issues/124)

Before wiring, require totality and the following exact theorems over extracted `cadence_kernel::daily_code`, axiom audit and calibrated source mutants. These are four separate proved kernel claims on `c278e6f` (10 new mutants killed). They do not certify application wiring.

| Entry → intended caller | Exact Lean theorem | Mutant that must fail |
|---|---|---|
| `schedule` → trainer before allocation | `schedule_exact`: unchanged ordinary/standalone path or ordered enabled weights and minima specified below, no second charge for code | apply to a pack, add 120 seconds, take from prose |
| `advance` → history fold | `advance_exact`: only completed daily code phases supply the last language | advance on interruption or standalone practice |
| `language` → trainer | `language_exact`: only enabled languages, Rust first then alternate against the last qualifying phase | start alternating with shell or ignore a fixed choice |
| `contributes` → history and results | `contributes_exact`: code only in matching code report, not ordinary metrics, learner, pace, reviews or prose count | pool into word pace or count as prose |

Reuse proved budget allocation and probe splitting. Verify composition for every supported budget with both keypad choices. Policy parsing, setting persistence, identities, disabled-phase filtering, assembled schedules, record grouping and presentation remain tested. No new writer protocol: reuse the one-use allocation above for reserved items.

### Daily behaviour

Persist an opt-in choice on Today: Off (existing default), Rust, Shell or Alternate. Start with Rust when alternating. Resolve once from the last completed live daily code phase; interruption, synthetic use and standalone sessions cannot advance the rotation. Show the actual language and duration before start. Explicit track and pack sessions never acquire a daily code phase. No code from private projects, execution or telemetry.

For the full 15 minutes use warm-up, words, number row, keypad, **code**, prose, review in that order: **60, 240, 120, 120, 120, 180, 60 seconds**. Reassign one minute each from words and keypad. Give code a 30-second minimum (a short sample at five minutes); keep existing minima for the rest. Scale the remaining seconds with the existing allocation rule using nominal seconds minus minima. Omit a disabled keypad before allocation and redistribute its time by the same rule; do not silently extend the session. Split a due probe only from the resulting prose slice. An exhausted check bank falls back to labelled practice, not extra time.

Use a distinct versioned plan and code track. Share the standalone coach and its authored banks, not its scheduling or elapsed-time counters. Label daily versus standalone history and keep checks matched by mode. Persist the effective plan and language; never reinterpret a historical prose row as code. A mixed session still contributes its ordinary slices exactly once. Show code first-pass and timing separately; total time still includes code. Preserve corrections and real hesitation. Test restart, migration, downgrade via backup, seeded replay, 60×18, no keypad, due benchmark and skill isolation alongside #116.

## Observable behaviour — standalone

`cadence --pack code-rust --coach --minutes 5` (also `code-shell`) is a standalone session. Reject `--coach` without a shipped code pack, imports and `--track` conflicts before starting practice. Plain `--pack` remains seeded practice over the original bytes. Neither path plans standard probes, due words, goals or learner focus, even on benchmark day. No private-project scanning, execution, network or new raw-text analytics.

Start with a mixed sample. When comparable evidence supports it, show one pair and why, alternate contexts with unrelated examples, then report what was actually served. Keep `->` and `=>` separate; two colons require two positions. Use the shared timing, first-attempt, exclusion, ranking and sparse-state rules with code contexts instead of word positions. Compare only matched reserved baseline and later-day follow-up sets, never drill repeats. Show counts, first-pass accuracy, median, middle half and exclusions. Faster with worse accuracy is not a gain. An exhausted bank says “No fresh check available”; do not borrow a practice item or extend the budget.

## Bank and allocation contract

- [#114](https://github.com/cadence-typing/cadence/issues/114): keep v1 plain pack hashes fixed. Add separately versioned original **practice** and **reserved** banks. Initial Rust targets: `::`, `->`, `=>`, `||`, `!=`, `>=`, `<=`. Shell: `&&`, `||`, `>>`, `$(`, `${`. Store stable ID, role, context, template family and escaped payload. Decode once before counting overlapping opportunities. Match checks by language, ordered pair, context, decoded length band and punctuation-count band. Use versioned ten-unit length and five-symbol bands to keep matching reproducible; actual difficulty still needs review.
- Publish counts by pair, role and context: distinct IDs **and** opportunities. Require at least three distinct practice families for rotation and two disjoint matched check sets each able to meet the shared observation and session floors. This is a minimum capacity, not a promise that every attempt will be clean. Reject insufficient declared coverage; report other pairs unavailable. Reject malformed escapes, duplicate IDs, mismatched manifest counts and cross-role leaks of text or template family, including identifier/literal substitutions. Pin authorship and licence. Never run snippets.
- [#115](https://github.com/cadence-typing/cadence/issues/115): build a bounded index offline or before practice; sort candidates by stable ID before seeded ties. Separate baseline and follow-up IDs and families. A reserved snippet is consumed **before** any frame or prompt exposes it. The reducer requests a unique allocation bound to profile, bank revision, stable ID, session, check and request generation. The single writer inserts a unique retirement transactionally; only the matching successful receipt in the waiting state unlocks one display. Reject conflicting owners. Retry the identical pending request idempotently; failed or stale results cannot unlock a frame. Abort, lost receipt or crash may waste an item, never replenish it. Restart has no pending display. Synthetic replay uses isolated effect fixtures and cannot allocate live checks.
- Persist retirements independently of scored completions, keyed by stable content identity across bank revisions. Migrate atomically with a schema bump, reject unknown versions, include retirements in backup/export, and invalidate an older restored bank for fresh checks unless its retirement history can be reconciled. Offline rollback cannot prove non-exposure after a lost backup; refuse freshness rather than infer it. Downgrade via pre-migration backup only.
- [#116](https://github.com/cadence-typing/cadence/issues/116): one planner, reducer and renderer for terminal, headless and replay. Use #112 chunk evidence, retaining IDs not snippets. Run paired profiles with extra code sessions in one; with identical explicit seed, standard targets, reviews and probe schedule agree. Exercise interruption, restore, layout and digest changes, bank exhaustion, narrow terminals and a due benchmark. Ship CLI examples and receipts only after gates.

Re-shuffling the existing bank cannot guarantee freshness or varied examples. A separate code score folded into daily WPM would hide changes in content. [#110](https://github.com/cadence-typing/cadence/issues/110) restores the existing isolation contract independently of coaching.

### First bank encoding (#114)

For each language use distinct `coach-LANGUAGE-practice-v1.tsv` and `coach-LANGUAGE-reserved-v1.tsv` files. Each LF-terminated row is `id<TAB>role<TAB>context<TAB>family<TAB>payload`. The payload uses the plain pack's newline and backslash escapes. Stable IDs are `LANGUAGE-` plus lowercase SHA-256 of decoded ASCII bytes; role, order and revision are deliberately not part of retirement identity. Roles are `practice`, `baseline` and `follow-up`. Each bank has a separate digest; neither is a plain pack. Check capacity is per target, not a promise to have enough checks for every target after other checks consumed shared snippets.

For coverage, pair the two reserved roles within `(language, pair, context, decoded_length // 10, ASCII_punctuation_count // 5)`. Require at least 20 matched distinct IDs per side in one context, enough to split over two sessions if all attempts are clean; report occurrences separately, including overlaps. Require three structurally different practice families per target. Reject cross-role overlap of family, decoded text or lexical shape after replacing names and literals. Include existing plain material on the practice side of the leak check. Shape is a conservative offline review aid, not a language parser or proof of equal difficulty. The checker never executes text. Pin the report, authorship, licence and inputs in the corpus manifest. These are corpus checks, not new runtime decisions.

### Retirement storage adapter (#115)

Use one schema 9 ledger in the profile database. The existing exclusive writer is its authority. Opening a live check run advances a positive, checked durable writer generation before issuing any request. A generation is scoped to this database and one session. Only the issuing open writer may process that run's requests; dropping it loses the authority. A session ID alone is insufficient because an abort can precede the first scored checkpoint. Store the full language-prefixed decoded SHA-256 identity as the unique key. Bind each retirement to the session, writer generation, ordinal within the run, exact reserved file digest and full check identity digest. That digest must bind the mode, layout, target, context, role, pack, practice revision and policy. A run cannot reuse an ordinal for a different item. No dependency on session-row existence, no cascading deletes. A matching retry in this run reads the same receipt; only the proved waiting reducer can consume it. No database read itself grants permission to display.

Backups and portable exports include the ledger even when there are no scores. Offline restore cannot prove that nothing was seen after the backup. Validate and migrate the staged copy under the existing restore lock, permanently disabling fresh checks in the restored copy before swap, even when restoring an older schema. Leave ordinary practice and repeatable code samples available. A fresh schema upgrade without restore does not invent prior exposures. Out-of-band file replacement or deletion is not detectable offline. Test contention, retry, pre- and post-commit failure, restart, generation exhaustion, old-schema restore, damaged receipts and preservation of existing scores. These are storage tests, not additional Lean claims or a mapped protocol; wire display only after the pinned allocation proof and actual driver tests.

### Selection and retirement decisions (#115)

`contains_pair` is the predicate at a zero-based decoded start offset, not a substring search on escape bytes. The offline index enumerates all offsets including overlaps, never joins snippets, and compares its result to a scan in tests. `choose` is a bounded fold step: visit the stable-ID prefix in ascending order, keeping the eligible practice candidate with the smallest seeded ticket and then smallest ordinal. Begin with no incumbent. No ticket can override a role, match, repeat or prefix exclusion. The seeded stream, order, membership facts and actual bound are tested inputs. `check_slot` additionally requires matched reserved role, unretired identity and a strictly later local day for follow-ups. Reuse `transition::eligible` on the same effective cohort; add language, mode, pack and bank equality. For identities larger than a scalar, the host compares the **entire** value, never a truncated digest.

Allocate one single-use wait state per reserved display. Only a fresh request starts it. During a wait the same request may resubmit, never reveal. Only a matching committed receipt reveals and closes it; matching refusal or abort closes without disclosure. Late, foreign and duplicate events have no effect. Compare the full owner (profile, bank, content, session, check and generation) before classifying any receipt. The driver may use collision-free, lifetime-scoped references to full IDs in the pure step, never lossy hashes. Persist full identities. The write transaction, crash/restart behavior and actual one-use display still require the separately mapped TLC model and SQLite tests; local admission alone cannot prove them.

### Index and draw adapter (#115)

For a directed pair, filter the postings for its first byte with `contains_pair` at the stored offset. A matched snippet contributes one candidate regardless of overlap count; opportunity reports retain every offset. The practice draw visits the stable-ID prefix of the compiled language bank, including ineligible IDs, capped by the validated `selection.maximum_candidates_per_slot` (v5: 256, covering both complete initial banks). Draw exactly one ChaCha8 `next_u64` per visited ID from a private seeded stream. Never consume more tickets on rejection. A mixed draw allows every practice family except the recent families supplied by the planner. A target draw also requires actual pair membership. No winner means no draw, not permission to look outside the prefix.

A check query instead supplies the pair, authored context and numeric length/symbol bands of the matched set. Visit the same stable order. Require all of those facts, the reserved role for the current stage, day and absence from the retirement set via `check_slot`. Return metadata and offsets only. A matching ID is **not** a display grant. Keep the distinction between this tested bank traversal, proved eligibility, and the independent durable display protocol.

### One-use delivery adapter (#115)

The local decision remains `code_coach::allocation_step` over an unstarted, waiting or closed allocation. Resolve each full identity component against the one live request: for a non-scalar, a two-element exact same/other reference domain is sufficient because an incoming owner is only ever compared with the current owner. Never retain an incoming foreign reference. The check component includes the ordinal. No truncation or hash prefix. Issue checked ordinals from a non-cloning stream for one writer run. Never reconstruct a wait from an existing receipt. Only a successful allocation can create the non-cloning permit consumed by the bank to admit one prompt. Validate the exact file revision and stable ID again when consuming it. A prompt admission is not a repaint. A fully qualified scope digest binds mode, layout, policy, language, plain and practice pack digests, check stage and calendar, chosen context, bands and pair. The reserved bank and actual stable item have independent bindings. Payloads stay private until admission.

Start a writer run outside the admission path. Use one additional bounded request/result slot for retirements and keep ordinary checkpoint and query channels independent. Success, refusal and transport failures must not be confused. A stale owner cannot replace the active request even on failure. Allow abort before commit or after a lost reply; on abort do not reuse the same ordinal, including when retrying the same content. Only an identical in-flight retry may use a replayed receipt. Test the real writer, waiting machine and bank boundary together, including stale successes and failures, duplicate delivery, recovery and lost replies. Bind the model to actual product callers only when the live display path uses this adapter.

### Programming tracks and mixed sample (#116, #124)

Append stable track tags 7 and 8, `code_rust` and `code_shell`, to the schema 9 vocabulary. Plain packs stay on their existing prose track. Mode is unambiguous: `code` class is standalone, `standard` or `operators` with a programming track is integrated. Never label a legacy row retroactively. Keep full track numerators and active time, including hesitation. Use `contributes` to partition headline and ordinary daily inputs. Skip ordinary skill collection on the code lane, not the scoring ledger. A sealed programming exercise carries its actual stable snippet ID. The first mixed sample is a bounded seeded permutation of practice families: repeatedly call `choose` through the stable index with the already-served families until exhausted. Cycle the finite practice list under the normal clock; no reserved row enters this cycle. Use a private seed stream, so a draw never advances another phase’s RNG. The proved `schedule` replaces the enabled weights before allocation, not after building an ordinary plan. Map the setting to the existing next-session `Tracks` category because it changes which tracks run. Preserve the ordinary policy digest and record the versioned code identity separately from ordinary content. Check exact timings and track isolation on both keypad plans and across the prose probe split.

### Programming opportunities on disk (#116)

Schema 9 encoding 3 is additive. Neither encoding 1 nor 2 changes. One immutable delta describes a reached snippet by its canonical ID, plain pack SHA-256, both authored file SHA-256 values, decoded length, timing ceiling and an ordered prefix of outcomes. Position `i` in the array is the transition ending at decoded unit `i+1`; all first attempts are sequential in this ledger, so a skipped, repeated or excess offset is an error. Do not copy target units into this feed. Resolve the expected pair and context from the matching bank at history load. Keep the role and any target direction for directed material; ordinary mixed samples carry neither a chosen pair nor a check. No raw code, wrong key, absolute timestamp or imported text. A one-unit attempt has no transition. No ordinary skills, words, reinforcement or prose may accompany this encoding. Never reinterpret encryption-free local records as privacy against a party with access to the profile and corpus.

The actual reducer uses the same `observe` once, with the same scoring ledger, anchors and timing rules. Preallocate for the validated exercise before its first key and share the frozen delta on retries. A run of mixed practice is not a check. Chronology, decoded material lookup, relative offsets, byte serialization and digest construction are tested plumbing. Recommendation, timing selection and gain decisions stay in the proved kernel.

### Standalone entry (#116)

Resolve `--coach` and `--pack` into one typed selection after parsing, before profile or terminal startup. Reject duplicate options and `--track` conflicts. Allocate the whole supported duration to a single programming track, with no ordinary review fallback, target, probe or pace goal. Only a standalone one-track programming summary may show its code rate as the headline. The ordinary headline of a mixed session still excludes code. Keep the plain pack digest as the pack identifier, with independent bank identities in encoding 3. `hello` scenarios `coach-rust` and `coach-shell` select this same real plan using the fixture clock and profile's settings. No synthetic session can retire live checks. Keep `--pack` alone on its existing planner.

### Rebuilding code evidence (#116, #124)

Use the existing proved `compatible`, `contains_pair`, `signal`, `prefer`, `stage` and `verdict` decisions, not a second threshold or ranking. Before startup, derive a metadata-only catalog from the shipped index: every declared target's adjacent decoded second offsets (including overlapping occurrences), stable ID, role, context, length and bands. Query the latest `learning.history_sessions` live sessions of the requested programming track and mode by durable ID; incompatible layouts, revisions and interruptions age the window but cannot contribute. Stream checked chunks in increasing session, exercise and position order. Scope equality compares the entire policy, timing ceiling, language, layout, mode, pack and both bank revisions. Plain packs and the ordinary corpus are not sources. Refuse malformed current-bank records; older revisions carry no inferred positions. No raw payload in the startup projection.

Keep the newest 100 mixed opportunities per declared direction and authored context. Peers are all other declared directions in the same context after independent eviction. Order context ties lexically. Drills and checks do not enter either side. A targeted snippet credits only the first reached instance of its declared direction, so a repeated token cannot fill a check. Require disjoint unique reserved identities and one-for-one matching of the actual baseline and later sets by both bands in the same context. Order checks by session, never wall clock; require a completed intervening drill and every follow-up day later than the drill. Keep drill and reserved evidence separate from mixed support. Missing or insufficient evidence never becomes an improvement. The host's index, joins, dates, provenance, ordering, bands, counts and statistical plumbing are tested, not Lean claims.

### Programming phase delivery (#115, #116, #124)

Use the existing proved draw, stage, membership and allocation steps. A request is not a displayed prompt. Bind each reserved candidate to a private sealed proposal before practice. Keep one non-cloning stream in the reducer and one result slot in the writer. Opening a programming exercise can ask for **one** next prompt. Start with unrelated repeatable practice; continue with this material if the reply is delayed. Never wait, delay the clock, read files or scan a bank on the key path. Only a matching committed reply can turn a pending proposal into one ready exercise; install it at the next exercise boundary, restore the displaced practice exercise on close, never cycle a check. Drop any pending or ready admission on exit; drain the writer outside the key path. An unused retirement is lost, not reusable. A refused write, restored profile, exhausted set or synthetic driver cannot borrow a practice example as a check. Synthetic sessions do not get a live writer run. Report the fallback. A runner can be interrupted after a commit but before admission; test this separately from the TLC abstraction.

Use one session per stage, with at most the ceiling of the support floor divided by the session floor in fresh examples per session (v5: ten). Before a baseline, subtract prior reached baseline demand from the fresh follow-up inventory of the same length and symbol bands. For a follow-up, draw only the unmatched baseline bands. Use the stable catalog order for these constrained checks. A drill alternates seeded, family-diverse examples of the target direction with unrelated practice. Unrelated examples deliberately filtered during lessons are recorded as `contrast` (new encoding 3 purpose), never as independent mixed support. This prevents steering the next recommendation with selected material. Reuse the explicit mixed sample if no lesson is available. Results describe only the opportunities actually reached. These are tested material and scheduling adapters; no new arithmetic of accuracy, evidence threshold or comparative gain.

## Implementation evidence

Through `8746233` on the RC.5 branch the startup projection, standalone and daily material, writer, reducer, report and replay paths are integrated. [Evidence and reproducible tests](../../evidence/programming-coach/README.md) cover successful and withheld delivery, sparse and exhausted stock, interrupted and later days, equivalent seeded profiles and synthetic refusal. The mapped TLC model passed its six calibrations. See [the proof record](../TAUTEN.md) for the kernel/host boundary. Release integration and the previous-public-binary upgrade gate are separate, tracked in [#128](https://github.com/cadence-typing/cadence/issues/128).

## Decision log

2026-12-18 — Accepted asynchronous one-ahead delivery and controlled contrast material: leave ordinary practice responsive, never exhaust a bank merely by opening Today, and avoid treating targeted examples as mixed evidence.

2026-12-18 — Accepted the code-history projection for #116 and #124. Bounded metadata connects exact authored positions to the existing shared decisions without putting corpus access on key admission.

2026-12-18 — Accepted standalone composition for #116: the explicit duration belongs to one programming phase. The wire-v1 scenario selects inputs, not a separate practice path.

2026-12-18 — Accepted encoding 3 for #116. Bind the actual shipped material, not a seed or proposed offset. Ordered outcomes alone suffice to recover the opportunities against the exact compiled revision. Keep unknown revisions as history, never as fresh evidence.

2026-12-18 — Accepted the mixed sample and schema 9 track vocabulary. Separate the language of the exercise from the session’s class to keep standalone and integrated evidence distinguishable without changing any historical track tags or reclassifying plain packs.

2026-12-18 — Accepted #115 one-use delivery adapter. Keep exact request binding and single-use release separate from asynchronous storage. As with the existing save machine, call the pure extracted step directly on the product Rust pin; no second protocol decision or shadow scoring path.

2026-12-18 — Accepted #115 schema 9 adapter. Treat each locked profile database as its own identity domain. Persist a fresh writer generation before use and refuse check freshness on restore rather than trusting an old snapshot. No reserve text in analytics or in the ledger.

2026-12-18 — Accepted #115 selection adapter. Use the existing validated scan budget; bind draws to stable item order rather than row order or number of matching offsets. Keep indexed eligibility distinct from presentation and exercise all shipped postings against an independent scan.

2026-12-18 — Accepted #115 index boundary. Parse only the two compiled, corpus-gated files of a shipped language. File size and row counts are fixed at build time. Index every decoded byte offset by first unit, including the last one; this is a superset, never a pair decision. The proved predicate must filter offsets before planning. Keep payloads private and omit them from diagnostics. Account for the two exact file hashes separately from each stable item ID; sorting by full ID, not TSV order, precedes tie draws. The offline corpus checker remains responsible for structural template review and coverage.

2026-12-18 — Split #124 language rotation into a completion filter and a setting resolver so interrupted, synthetic and standalone facts can be tested independently. The integrated template supplies ordered minimum and residual seconds to the existing allocator. `contributes` is an additional partition guard, not a replacement for existing per-track eligibility.

2026-12-18 — Accepted the #115 bounded fold, at-offset semantics and single-use wait contract before implementation. Boundaries, role leaks, stale receipts, early and duplicate reveals require negative controls.

2026-12-18 — Accepted #115 retirement design probe. Model one stable snippet contended by distinct request identities across sessions and bank versions. A restart never reconstructs a display permit or reuses a request identity. Delayed success and refusal, duplicate delivery, retry and crash are independent of the writer transaction. Require counterexamples for bypassing commit, granting another owner, accepting stale success or failure, reusing a consumed permit and forgetting retirement at restart. Register as an unmapped design probe until production actions and runtime tests exist; use the living model registry, not the manifest-pinned handover.

2026-12-18 — Accepted #114 bank format. Keep IDs stable across reordering and reserve distinct families, not just different names. The offline validator is tested; the #115 decisions still need extracted proofs before use.

2026-12-18 — Accepted daily amendment under agent default following the owner's request for programming inside the routine. Keep a single start and fixed budget without changing non-programmers' defaults. [#124](https://github.com/cadence-typing/cadence/issues/124) is required for [rc.5 publication](https://github.com/cadence-typing/cadence/issues/128); standalone packs alone are insufficient.

2026-12-16 — Accepted under agent default. Reconstructed from #108 and #114–116 because the linked draft was unavailable. Start with two shipped languages; imports stay practice-only. No unresolved owner blocker.
