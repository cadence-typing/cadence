---
rfc: 2026-12-16-alder-terminal-palette
title: Alder colour in the terminal
status: accepted
implementation: complete
authors: [astra]
created: 2026-12-16
updated: 2026-12-16
issue: https://github.com/cadence-typing/cadence/issues/117
milestone: 0.1.0-rc.3
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Alder colour in the terminal

## Decision and scope

Amend only the mint direction in [visual focus](2026-10-19-visual-focus.md) and the interpretation of U-02. Keep the hash-pinned handover, centring, quiet practice, native double-height rows and minimum viewport. No kernel decisions, score, protocol or profile changes. This is tested rendering in `cadence-tui`, not a proof claim.

Use [Alder's website tokens](https://github.com/alderlinux/alderlinux.github.io/blob/41a15bb/site/assets/tokens.css), not colours sampled from a screenshot or a claim to reproduce Sanzo Wada's book. Follow the Fen palette's idea of a few colours with different jobs. The current mint does two jobs: where to type and what was right. Separate them.

| Role | Light | Dark |
|---|---|---|
| Paper / raised panel | `#F7F4ED` / `#FDFBF6` | `#201E1C` / `#2A2826` |
| Ink / secondary ink | `#1D2320` / `#565E57` | `#EFEBE3` / `#ADA79E` |
| Here: copper `accent-text` | `#9A4A1E` | `#EDA06E` |
| Correct: `ok-text` | `#2F6548` | `#8CCBA6` |
| Error: `danger-text` | `#963329` | `#EB958D` |
| Warning: `warn-text` | `#855C0E` | `#E8C272` |

Use opaque blends on paper for rules, selected rows and error bands. Keep measurements in ink, not action copper. Use text variants rather than fill colours for legibility. Target at least 4.5:1 for text on its actual surfaces; decorative separators carry no meaning. Cursor and mistakes keep different modifiers. Verify complete frames including empty cells and overlay edges, normal and native rows, at 60×18 and larger.

Keep `dark` as default and `light` as an explicit paper ground even in a dark terminal. `terminal`, high contrast and custom files retain their interfaces and precedence; no new setting, external theme fetch or dependency on a neighbouring checkout. A fourth theme would keep the ambiguous default. Undo by reverting the built-ins; no migration or backup impact.

## Decision log

2026-12-16 — Accepted under agent default at the owner's request, [#117](https://github.com/cadence-typing/cadence/issues/117). No unresolved blocker.

2026-12-16 — Implemented in `292afd3`. `theme_boundary` checks foreground contrast on all four grounds, painted gutters, normal and native cursor treatments, and colourless error cues. The shared capture suite and PTY gate passed. These are not measurements of a particular monitor or a user's terminal settings.
