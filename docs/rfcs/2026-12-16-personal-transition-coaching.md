---
rfc: 2026-12-16-personal-transition-coaching
title: Personal transition coaching in daily practice
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-16
updated: 2026-12-18
issue: https://github.com/cadence-typing/cadence/issues/107
milestone: 0.1.0-rc.4
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Personal transition coaching in daily practice

## Proof obligations first

No score, active clock, or pace change. The five `transition` claims are proved on `1b98890` (12 new mutants killed). The three `word_coach` claims are proved on `0a01865` (ten new mutants killed). Integration remains a separate tested obligation. For each require `<name>_total` and the named exact theorem on extracted Rust, axiom audit and a killed source mutant before any product call.

| Entry → intended caller | Exact Lean theorem | Negative control |
|---|---|---|
| `transition::observe` → engine learning | `observe_exact`: one first encounter, both first slots correct and uninterrupted for timing; preserve exclusion reason | accept a retyped anchor |
| `transition::eligible` → trainer window | `eligible_exact`: live complete compatible observations of the required role only | admit synthetic or interrupted samples |
| `transition::signal` → trainer shortlist | `signal_exact`: separate count/session floors, exact excess predicates below | pool clean and attempted counts; round before comparison |
| `transition::prefer` → trainer fold | `prefer_exact`: error before timing, larger excess then stable ordered pair | reverse tie or merge directions |
| `transition::verdict` → Progress snapshot | `verdict_exact`: sufficient disjoint matched checks, later day and no accuracy regression for speed | accept same day or worse accuracy |
| `word_coach::context` → learner window and word index | `context_exact`: in-word pair, band and position with start precedence | swap two-letter precedence or move a band boundary |
| `word_coach::stage` → session planner | `stage_exact`: baseline before drills; no follow-up until a later day; stop on sufficient follow-up | permit same day, skip a sparse baseline |
| `word_coach::slot` → `plan_words` | `slot_exact`: eligible targeted slot only, spacing, caps and check separation | steal a due slot or repeat a drill in a check |

Use checked widened products and typed refusals for inconsistent or unrepresentable inputs. Test largest values and exact boundaries. The host supplies actual layout, session and day identities, role, sorted samples, corpus membership, served IDs, counts and peer matches. Test these independently; proofs about supplied facts cannot verify them or human learning.

## What the learner sees

Progress can say “th · 3 misses in 24 tries over 3 sessions. Clean gaps: 184 ms (middle half 150–218, n=21); similar pairs: 139 ms.” These are elapsed times between admitted keys, not a measurement of a finger or a switch. With little evidence, show counts and what is missing. Offer **Practise this pair** from Today, never force it. No cursor to chase or mid-word speed coaching. Ordinary daily practice stays available unchanged.

## Measurement and decision

1. A pair is two adjacent **target** positions in one exercise, ordered and case-sensitive. Daily coaching uses within-word lower-case letter pairs in ordinary word exercises. Keep repeated letters. At the first attempt on the second slot, `pair_first_correct` owns correctness. A correction never improves it. For `cat` typed `c x Backspace a t`, both `ca` and `at` fail; no clean sample, 2/3 first-pass, 3/4 attempts. Neither retyping nor deletion creates an opportunity.
2. Only two consecutive first matches can time a pair. Invalidate the anchor on edit, pause, paste, exercise or timing-segment change. Reuse `clean_interval` including its inclusive ceiling; record one reason for each untimed opportunity (first error, edit, break, no adjacent anchor, tied/backward clock or above ceiling). Do not subtract ordinary hesitation from active time.
3. Index by effective layout, lane, track, content revision, measurement policy, role and context (word length band and pair position: start, interior, end; start wins for two letters). Keep ordinary, drill, baseline check and follow-up check distinct. No cross-layout coaching inference, imported text, numeric tracks, transfer probes, synthetic or unfinished runs. Use the newest 100 opportunities per pair/context within the existing session horizon, evicting oldest first; this caps memory and keeps a five-floor history. Order by durable session, exercise and position, not arrival time. Pool other directed pairs in the same context for peers; exclude the candidate. Report lower order statistics at indices floor((n−1) × q) for q = 1/4, 1/2, 3/4, rounding only for display.
4. Start with the existing confidence floors (20 observations from at least two sessions **on each side**). For errors count first opportunities; for timing count clean intervals and their contributing sessions separately. Twenty attempts with three clean gaps can inform errors only. Use named versioned policy fields seeded from v5: error rate at least 300 basis points above peer rate, or median gap at least 25% above positive peer median. Compare fractions by cross multiplication, never rounded percentages. Rank errors first, then descending exact excess (absolute rate difference for errors, relative median excess for timing), then ascending ordered units and context. No eligible peer or signal means no recommendation.
5. Use the existing target quota, not extra seconds. Reserve FIFO reviews and broad slots first; respect the usual focus cap, repeat gap, beginner vocabulary and work bounds. Interleave different natural words (e.g. `think`, `author`, `path`); record actual IDs after substitution. Insufficient material returns slots to normal practice. Never displace a benchmark, numeric track or due word.
6. Collect a labelled pre-drill check before teaching, then a follow-up on a strictly later local day after drilling, before further drills. Accumulate each check across sessions until its own floors hold. Match pair, context and familiarity; no shared words between check sets or drills. Compare first-pass fractions directly. Only a strictly lower clean median at equal or better first-pass accuracy earns “faster on this check”. Report smaller error fractions separately, and show sparse, incompatible or mixed evidence as such. No forecast or pace change. `pace::decide` remains authoritative.

## Storage, compatibility and delivery

[Observation chunks](2026-11-26-observation-chunks.md) gain a versioned payload, not a reinterpretation of totals. Engine emits bounded per-exercise deltas with pair, context, role, served IDs, first outcomes, eligible gap microseconds and exclusion counts. No raw wrong keys, imported text, absolute timestamps or extra input-path I/O. Bound deltas by the admitted target length and chunk limits; refuse overflow, never truncate observations silently. Data migrates schema 7 atomically, preserves encoding 1 bytes and chains, exports and backs up both versions, rejects unknown versions and corrupt deltas. Old totals supply no invented quantiles. Back up before migration; downgrade by restoring that backup, not by stripping chunks. Rebuild by unique durable chunk identity; retries cannot double count. Only the reducer publishes snapshots; no UI ranking.

Restore [#109](https://github.com/cadence-typing/cadence/issues/109) first. [#111](https://github.com/cadence-typing/cadence/issues/111) owns shared proofs; [#112](https://github.com/cadence-typing/cadence/issues/112) owns crash, mixed-version, eviction and cost tests. [#113](https://github.com/cadence-typing/cadence/issues/113) owns word-specific proofs, opt-in planning and 60×18 live/headless/replay journeys at five and fifteen minutes. Compare against identical seeded ordinary runs. Existing totals alone cannot distinguish a stable rhythm from a long tail; retaining a raw event stream would collect more than needed.

### Word planning details (#113)

A word context is short (2–4 units), medium (5–8) or long (9+), crossed with the pair's position. The adapter supplies the word's zero-based final offset and the second unit's offset; a single letter has no transition. Only the designated opportunity contributes to a check. For an error focus require the attempts floor; for timing require both attempts and clean support. Apply the same floor separately to the baseline and follow-up. Decide once before planning from completed, matched evidence. First collect a sufficient baseline, then one drill session. A drill and its follow-up cannot occupy the same day or session, even after clock rollback. Until eligible, or once checked, return all target slots to ordinary planning. Never substitute an ordinary attempt for a missing check.

The planner may offer only a fresh word in the matched context and familiarity band, in an available target slot, with at least one intervening non-coaching slot and inside the existing focus cap. Reject words already served in any check or drill for this target and any queued due word. Existing proved quota, session-repeat and gap admission remain mandatory. The host supplies corpus membership, familiarity, occupancy and actual use; the kernel decides from these facts. Test host facts, seed order, corpus coverage and fallback separately. No claim about the effectiveness of these length bands.

### Word delta wire format (#112)

Schema 8 is an admission boundary, not a table rewrite: schema 7 readers must refuse new payloads. Preserve the existing append-only table, digest and chain. An exercise without new observations still emits encoding 1. Encoding 2 adds `word_pairs` only on the words track. It contains `ceiling_us` (positive, used to validate intervals) and `observations` ordered strictly by the second position. A row is `[position, pair, word_id, start, last, role, result]`. All indices are zero-based target-unit offsets, endpoints inclusive. The pair is two adjacent lowercase ASCII **target** letters, never wrong input. Record the actual served word ID, span and role (`ordinary`, `baseline`, `drill`, `follow-up`); a check or drill labels only its designated opportunity. `miss` means either first attempt failed. Other results are first-correct: a positive integer gap in microseconds up to the inclusive ceiling or `edit`, `break`, `no-anchor`, `not-adjacent`, `pause`, `tie`, `backward`, `above-ceiling`. Thus each exclusion counts once. Session header, track and encoding identify the enclosing measurement policy, corpus, layout and lane; recorded spans allow later context matching without storing word text.

Reject empty encoding 2, noncanonical rows, invalid or overlapping spans, duplicate positions and out-of-bounds deltas. The existing target index bound permits at most 4095 opportunities. Legacy observations remain totals only. Decoding, byte identity, SQL migration and durable row binding are tested adapters, independent of the new decisions. No collection or interpretation before #111 admission. Verify backups and mixed exports on temporary profiles before rollout.

### Matched windows and recommendation (#113)

Use the learner's existing session horizon before extracting samples. Replay that set in durable session ID order (local days can move backwards). For a given layout, main lane, word track, exact corpus and policy digests and effective ceiling, group by `word_coach::context`: 2–4, 5–8 or 9+ letters, then start/interior/end. Keep separate role windows. A check or drill must never supply its designated observation to the ordinary comparison. Derive support and thresholds from the validated `statistics` and `learning` fields of the recorded policy, not new literals in the UI.

For each ordinary context sort one pool of retained clean gaps with their pair identities. To find a peer quantile, skip the candidate's sorted positions; count a session once if any *other* pair supplied evidence, separately for attempts and clean gaps. Test against direct exclusion and sorting after eviction, including tied times and the one-pair case. This is tested arithmetic and indexing; it changes neither `transition::signal` nor `transition::prefer`. The kernel still owns support, thresholds and ranking.

### Binding a planned check to the served opportunity (#113)

A target slot can carry one designation: actual word ID, two target letters, the word-relative **second** position and one of baseline/drill/follow-up. Validate the slot, ID and adjacent letters at exercise open, then translate the relative offset using the resolved start. This is a checked adapter, not slot admission. It cannot propose a lesson, choose a stage, or move a designation to a replacement. Other occurrences, even of the same pair, stay ordinary. An unreached position creates no observation; an interrupted session never earns check support. Existing same-session reinforcement selects non-target slots only and carries no designation. Keep first-attempt outcomes and ordinary scoring identical with or without a mark.

### Lesson evidence and matching (#113)

Partition completed live sessions by the same measurement, direction and word context as the recommendation, then by role. Retain at most 100 opportunities per role and, separately, the corpus identities used in each lesson role in the learner horizon. This membership index contains no timings or typed strings. The active corpus bounds the number of possible IDs. A clipped window must not make a previously used check word fresh. No attempt support from drills. Use the last completed drill session’s local day and the earliest local day represented in the follow-up, not elapsed hours or the computer’s current offset. Verify strict session ordering (all baseline before all drills before all follow-up), corpus membership, same familiarity band and disjoint served ID sets before reporting a comparison. No inference from a missing stage.

Only replace a target whose **allocation** permits the policy’s named `target_maximum_band`. Carry the slot’s actual maximum from the original selector, including core-only turns after a pace decrease. The incidental utility winner on an unrestricted turn need not be in the maximum band. Both checks and drills still use exactly the fixed maximum band (shipped v5: common); never promote a protected core turn. When there is no suitable slot or no fresh word, do not loosen the match. An extended lesson history is rebuilt from the actual marked opportunities, never from a proposed plan.

### Opt-in interaction (#113)

`c` on Today or Progress opens the same read-only pair report. Escape goes back without altering the plan. Only a report with prepared teaching or check material offers Enter to practise in the daily routine; otherwise explain what is missing. Enter on Today itself always starts ordinary practice. The reducer owns this choice. Build the alternative words list once before input, keeping the ordinary one. Exchange the lists on explicit acceptance only. When the proved cycle reports the first wrap, restore the ordinary list; the wrap must not reissue a labelled check. No lesson slot, matching or timing calculation in a widget. Both key and action delivery use the same command table.

### Planner and startup adapter (#113)

Freeze the ordinary plan first, including its RNG draws. Index the current winning direction in the selected familiarity band once at startup, retaining one matching second position per word in corpus order. Shuffle this private list with the plan seed; do not advance the ordinary RNG. Treat every ordinary planned word (including warm-up), the lesson's actual used IDs and queued due words as unavailable to the additional draw. For a fresh candidate the prior target count is zero and the repeat gap has no previous block. Check these facts with the normal quota and gap rules. Count existing ownership including the untouched suffix of the block. Only swap a target after the proved slot rule approves it; keep every other word and the original budget. Bound per-slot scans by `maximum_candidates_per_slot`; a refusal is ordinary practice, not a reason to search unboundedly. Show a reason even when no suitable material remains.

Use the same `Material` identities and writer-side projection in live, replay and headless daily startup. The age horizon is `learning.history_sessions`, **not** `max(history_sessions, prose_no_repeat_sessions)` even though the broader startup read serves both. Do not attach a report to an explicit track, standalone pack or unchosen layout.

## Implementation and verification

The [status ledger](../../STATUS.md) maps the eight proved kernel claims and tested host adapters to #111–113. See [collection and migration](../../evidence/transition-collection/README.md) and [measured daily journeys](../../evidence/daily-pair/README.md), including the no-gain result and cold-history replay control. Implementation status is not public release qualification (#127) or a claim of human learning.

## Decision log

2026-12-18 — Accepted #113 slot eligibility clarification. The red `ordinary_history_offers_one_measured_direction` journey produced 360 core winners in 360 target turns despite common being permitted. Bind `slot.matched` to the selector’s allocation and actual replacement material rather than the discarded winner’s rank. No new ranking, threshold or quota; test lowered-pace turns separately.

2026-12-18 — Accepted the #113 prebuilt alternate-list adapter. A stricter exclusion of the whole ordinary plan preserves later repeats and FIFO reviews without a second planning pass. Verify seeded replay, no-keypad and both short and default budgets, due transfer protection and exhausted material.

2026-12-18 — Accepted the #113 report interaction and one-pass presentation. Reuse the existing practice start and cycle; this is command routing and presentation, not a new lesson selection rule. Show the clean denominator independently of attempts, including zero.

2026-12-18 — Accepted the #113 matched-lesson adapter. Use distinct reserved-role membership for exposure, not a raw event archive. Session order and compatible word identities are tested host facts for `stage`, `slot` and `verdict`; `verdict` alone decides comparative credit.

2026-12-18 — Accepted #113 served-position binding. Persist the role on the single measured opportunity, not every transition in a drill word. Test longer substitutions before a marked slot, repeated pairs, missing positions and stale identities.

2026-12-18 — Accepted #113 matched window adapter. Reuse the ordinary learner's horizon and policy fields. One sort per context avoids sorting the pool once per candidate. Do not turn a median of pair medians into a learner's median.

2026-12-18 — Accepted the #112 typed storage format before implementation. Record one explicit outcome per position rather than independent arrays of counts and gaps which could disagree. No new checkpoint protocol.

2026-12-18 — Accepted #113 check staging, length bands and fallback before implementation. Use first-pass support even for timing checks to avoid comparing accuracy on sparse data.

2026-12-18 — Start #111 after #109 landed. Bound attempted and clean counts (including pooled peers) and contributing sessions to `u32`; adapters must refuse non-representable inputs. Use exact `u64` cross products for the two count fractions, then the existing proved `u128` fraction comparator for thresholds and ranking. A clean interval is a subset of first-correct opportunities. Require a positive median exactly for non-empty clean evidence. A valid error comparison does not need timing floors. Distinguish insufficient evidence from an observed flat result. Check identity, disjointness and local days are host facts, not elapsed-time estimates. [Public preview exit](https://github.com/cadence-typing/cadence/issues/127).

2026-12-16 — Accepted under agent default. Reconstructed from #107 and #111–113 because the linked draft was unavailable. Thresholds and window are initial policy hypotheses, not efficacy claims. No unresolved owner blocker.
