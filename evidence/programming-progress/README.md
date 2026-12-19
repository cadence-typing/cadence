# Read-only programming Progress · #126

Tested at `7747070` with the RC.5 decision kernel and Rust/shell catalogs. The additional authored material on disk is not yet active. This is not release qualification.

`cargo test -p cadence --bin cadence scoped_history_is_read_only_and_replays_at_minimum_size -- --nocapture` builds two independent SQLite profiles using actual live-mode reductions and save workers. The 60×18 high-contrast captures below come from the real renderer. The reader does not require enabling daily programming. On the first profile the session and check exports before and after browsing are equal; the second reconstructs the same history and replays the trace. The UK rerun cannot use the US observations. A staged restore retains the observations but disables fresh checks.

- In the Rust standalone mapping row `::` has 0/41 first-pass correct in mixed material and 0/20 before. No clean interval can be inferred from those misses. The drill is not a later check. Daily Rust and daily shell have no data. The 20 retired IDs out of 50 are unavailable across modes, not twenty successful scores. A lost reply can retire an item without creating a row.
- `cargo test -p cadence-trainer --test code_history` covers revision mismatch, matched and unmatched material, and the faster-but-less-accurate negative. Counts are per role, not pooled. Historical comparisons use the existing guarded verdict; a drill or a same-day run cannot justify a claim about later transfer. This is not evidence of learning.
- Host: 532 workspace tests, strict Clippy, fmt, Tauten, boundary and verify passed. Only journey 12 changed: view digests on lines 11, 13 and 15 and the Progress hint/modeline on line 15. Docker headless replayed all twelve with both divergence controls; six Linux PTYs and the raw-mode and missing-binary controls passed.
- Docker quality: the first two runs failed with three and four writer/startup deadlines; after running headless/PTY separately another quality attempt hit two writer deadlines. Disk pressure was high during the failures; this is correlation, not a root-cause finding. No timeout, test or code was changed to resolve them. An unchanged quality rerun completed including TLC and the faulty configurations. These results do not guarantee startup time under contention.

```text
  Today   Train   Numpad   PROGRESS             0.1.0-rc.3
────────────────────────────────────────────────────────────

  Programming · Rust · daily · us layout
  0 of last 60 live sessions · newest 100 per row
  != in guard · current bank only
          Right   Ses Clean/Ses Out  Mid [middle half] ms
  Mixed     0/0     0    0/0     0  —
  Before    0/0     0    0/0     0  —
  Drill     0/0     0    0/0     0  —
  Later     0/0     0    0/0     0  —
  Right: first pass · Ses: sessions · Out: excluded gaps
  Checks need 20 tries in 2 sessions per side.
  Not enough matched checks on separate days.
  0/60 check IDs retired across modes · not scores

 READY  progress                       │ 15:00 plan │ local
 Esc back  ← prev mode  → next mode  ↑ prev  ↓ pair  q quit

  Today   Train   Numpad   PROGRESS             0.1.0-rc.3
────────────────────────────────────────────────────────────

  Programming · Rust · standalone · us layout
  5 of last 60 live sessions · newest 100 per row
  :: in mapping · current bank only
          Right   Ses Clean/Ses Out  Mid [middle half] ms
  Mixed     0/41    2    0/0    41  —
  Before    0/20    2    0/0    20  —
  Drill     0/15    1    0/0    15  —
  Later     0/0     0    0/0     0  —
  Right: first pass · Ses: sessions · Out: excluded gaps
  Checks need 20 tries in 2 sessions per side.
  Not enough matched checks on separate days.
  20/50 check IDs retired across modes · not scores

 READY  progress                       │ 15:00 plan │ local
 Esc back  ← prev mode  → next mode  ↑ prev  ↓ pair  q quit
```
