---
rfc: 2026-12-16-personal-transition-coaching
title: Personal transition coaching in daily practice
status: accepted
implementation: in-progress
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

## Decision log

2026-12-18 — Accepted #113 check staging, length bands and fallback before implementation. Use first-pass support even for timing checks to avoid comparing accuracy on sparse data.

2026-12-18 — Start #111 after #109 landed. Bound attempted and clean counts (including pooled peers) and contributing sessions to `u32`; adapters must refuse non-representable inputs. Use exact `u64` cross products for the two count fractions, then the existing proved `u128` fraction comparator for thresholds and ranking. A clean interval is a subset of first-correct opportunities. Require a positive median exactly for non-empty clean evidence. A valid error comparison does not need timing floors. Distinguish insufficient evidence from an observed flat result. Check identity, disjointness and local days are host facts, not elapsed-time estimates. [Public preview exit](https://github.com/cadence-typing/cadence/issues/127).

2026-12-16 — Accepted under agent default. Reconstructed from #107 and #111–113 because the linked draft was unavailable. Thresholds and window are initial policy hypotheses, not efficacy claims. No unresolved owner blocker.
