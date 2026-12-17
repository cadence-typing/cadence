---
rfc: 2026-12-16-adaptive-code-practice
title: Adaptive code practice and fresh snippet checks
status: accepted
implementation: not-started
authors: [astra]
created: 2026-12-16
updated: 2026-12-16
issue: https://github.com/cadence-typing/cadence/issues/108
milestone: 0.1.0-rc.5
supersedes: []
superseded_by: []
blocked_on: [https://github.com/cadence-typing/cadence/issues/110, https://github.com/cadence-typing/cadence/issues/112]
---

# RFC: Adaptive code practice and fresh snippet checks

## Proof obligations first

No score or clock change. Require totality and these exact Lean theorems over extracted `cadence_kernel::code_coach` before wiring. Reuse [transition claims](2026-12-16-personal-transition-coaching.md) including the accuracy guard and negative control. All new obligations are pending.

| Entry → intended caller | Exact theorem | Mutant that must fail |
|---|---|---|
| `compatible` → trainer history | `compatible_exact`: live complete coach, layout, language, pack and bank digests, policy and role agree | ignore pack digest |
| `contains_pair` → trainer index | `contains_pair_exact`: adjacent ordered decoded units inside one snippet | accept one colon for `::` or reverse the pair |
| `choose` → pack planner | `choose_exact`: same eligible ordered candidates and seeded tie input give the same bounded choice or no choice | admit a check family into practice, choose outside the prefix |
| `check_slot` → trainer | `check_slot_exact`: matched reserved family, fresh ID, correct stage and day, no repeats | ignore retirement or permit same-day follow-up |
| `allocation_step` → engine | `allocation_step_exact`: reveal only after matching durable retirement | reveal on request or stale receipt |

Model request → commit → acknowledgement → display in TLC, map each action to the production machine and writer in `formal/claims.json`. Check no premature reveal and no duplicate allocation across abort, crash, stale acknowledgement, retry and replay. Require named counterexamples for early display and duplicate grant. Lean covers local decisions, not SQLite durability. Test decoding, indexed candidates against a scan, digest construction, seed stream, migration and crash recovery. Authored difficulty and learning are not proved.

## Observable behaviour

`cadence --pack code-rust --coach --minutes 5` (also `code-shell`) is a standalone session. Reject `--coach` without a shipped code pack, imports and `--track` conflicts before starting practice. Plain `--pack` remains seeded practice over the original bytes. Neither path plans standard probes, due words, goals or learner focus, even on benchmark day. No private-project scanning, execution, network or new raw-text analytics.

Start with a mixed sample. When comparable evidence supports it, show one pair and why, alternate contexts with unrelated examples, then report what was actually served. Keep `->` and `=>` separate; two colons require two positions. Use the shared timing, first-attempt, exclusion, ranking and sparse-state rules with code contexts instead of word positions. Compare only matched reserved baseline and later-day follow-up sets, never drill repeats. Show counts, first-pass accuracy, median, middle half and exclusions. Faster with worse accuracy is not a gain. An exhausted bank says “No fresh check available”; do not borrow a practice item or extend the budget.

## Bank and allocation contract

- [#114](https://github.com/cadence-typing/cadence/issues/114): keep v1 plain pack hashes fixed. Add separately versioned original **practice** and **reserved** banks. Initial Rust targets: `::`, `->`, `=>`, `||`, `!=`, `>=`, `<=`. Shell: `&&`, `||`, `>>`, `$(`, `${`. Store stable ID, role, context, template family and escaped payload. Decode once before counting overlapping opportunities. Match checks by language, ordered pair, context, decoded length band and punctuation-count band. Use versioned ten-unit length and five-symbol bands to keep matching reproducible; actual difficulty still needs review.
- Publish counts by pair, role and context: distinct IDs **and** opportunities. Require at least three distinct practice families for rotation and two disjoint matched check sets each able to meet the shared observation and session floors. This is a minimum capacity, not a promise that every attempt will be clean. Reject insufficient declared coverage; report other pairs unavailable. Reject malformed escapes, duplicate IDs, mismatched manifest counts and cross-role leaks of text or template family, including identifier/literal substitutions. Pin authorship and licence. Never run snippets.
- [#115](https://github.com/cadence-typing/cadence/issues/115): build a bounded index offline or before practice; sort candidates by stable ID before seeded ties. Separate baseline and follow-up IDs and families. A reserved snippet is consumed **before** any frame or prompt exposes it. The reducer requests a unique allocation bound to profile, bank revision, stable ID, session, check and request generation. The single writer inserts a unique retirement transactionally; only the matching successful receipt in the waiting state unlocks one display. Reject conflicting owners. Retry the identical pending request idempotently; failed or stale results cannot unlock a frame. Abort, lost receipt or crash may waste an item, never replenish it. Restart has no pending display. Synthetic replay uses isolated effect fixtures and cannot allocate live checks.
- Persist retirements independently of scored completions, keyed by stable content identity across bank revisions. Migrate atomically with a schema bump, reject unknown versions, include retirements in backup/export, and invalidate an older restored bank for fresh checks unless its retirement history can be reconciled. Offline rollback cannot prove non-exposure after a lost backup; refuse freshness rather than infer it. Downgrade via pre-migration backup only.
- [#116](https://github.com/cadence-typing/cadence/issues/116): one planner, reducer and renderer for terminal, headless and replay. Use #112 chunk evidence, retaining IDs not snippets. Run paired profiles with extra code sessions in one; with identical explicit seed, standard targets, reviews and probe schedule agree. Exercise interruption, restore, layout and digest changes, bank exhaustion, narrow terminals and a due benchmark. Ship CLI examples and receipts only after gates.

Re-shuffling the existing bank cannot guarantee freshness or varied examples. A separate code score folded into daily WPM would hide changes in content. [#110](https://github.com/cadence-typing/cadence/issues/110) restores the existing isolation contract independently of coaching.

## Decision log

2026-12-16 — Accepted under agent default. Reconstructed from #108 and #114–116 because the linked draft was unavailable. Start with two shipped languages; imports stay practice-only. No unresolved owner blocker.
