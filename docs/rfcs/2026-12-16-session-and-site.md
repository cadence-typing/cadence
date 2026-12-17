---
rfc: 2026-12-16-session-and-site
title: Show the next action in the terminal and on the website
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-16
updated: 2026-12-16
issue: https://github.com/cadence-typing/cadence/issues/119
milestone: 0.1.0-rc.3
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Show the next action in the terminal and on the website

## Scope and proof boundary

Amend the presentation of [calm flow](2026-11-14-calm-flow-and-honest-results.md) and [public distribution](2026-11-24-public-distribution.md) using [the Alder palette](2026-12-16-alder-terminal-palette.md). No kernel, score, timing, event, CLI, installer, state or persistence change. Test actual renderer cells and site output; no new proof claim. No release promise.

## Decisions

- [#119](https://github.com/cadence-typing/cadence/issues/119), rc.3: let Today lead with time and the planned practice rather than a generic greeting. Show the ordered route, first task, learning evidence and one prominent action. Keep the centre quiet while typing; locate the current phase and cursor, separate completed and upcoming text, keep reminders and recovery actions legible. In review put the first-pass measure first, keep units and correction counts, and separate numbers from buttons. Check 60×18 and 100×32 frames, large text, disabled colour, save failures and resizing. The TUI paints snapshots only; no independent policy.
- [Website #1](https://github.com/cadence-typing/cadence-typing.github.io/issues/1), **Alder · terminal and site**: show an illustrative terminal beside a short invitation. Explain a corrected word with actual arithmetic. Lead to the unsigned Linux/WSL preview and manual verification, not a list of future features. Keep versioned release notes separate, and restore navigation from missing paths. Use the same palette, explicit text labels, visible focus, responsive layout and system light/dark preference. Check desktop and mobile widths, reading order, overflow, links and installer instructions. No third-party requests, account, script, animation, or new build dependency. Static files stay in the Pages repo; the installer stays in Cadence.

A screenshot alone goes unreadably small on phones. A working browser trainer would duplicate the reducer. Use a labelled, selectable HTML specimen instead, never an input field. Revert the adapters independently; old profiles and bookmarks still work.

## Decision log

2026-12-16 — Accepted under agent default. The owner requested a broader revision across the app and website. Keep the release and proof boundaries visible. No unresolved owner blocker.

2026-12-16 — Implementation: `292afd3` and [site PR #2](https://github.com/cadence-typing/cadence-typing.github.io/pull/2). Local Chrome preview checked in both schemes, desktop (1440) and mobile (360 and 390), including the installer disclosure and links from the missing-page screen. No deployment or new release asserted.
