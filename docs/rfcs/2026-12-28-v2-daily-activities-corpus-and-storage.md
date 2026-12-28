---
rfc: "2026-12-28-v2-daily-activities-corpus-and-storage"
title: "Six daily typing activities, local [sources] corpus sync, and synchronous Schema v1 storage"
status: accepted
implementation: in-progress
authors:
  - tknawara
  - antigravity
created: 2026-12-28
updated: 2026-12-28
issue: "https://github.com/cadence-typing/cadence/issues/174"
milestone: "v2.0-core"
supersedes:
  - "2026-11-26-configuration-layout-and-settings"
  - "2026-11-26-local-imports-and-code-practice"
  - "2026-11-27-full-numeric-keypad-practice"
  - "2026-12-18-programming-languages"
superseded_by: []
blocked_on: []
---

# RFC: Six daily typing activities, local `[sources]` corpus sync, and synchronous Schema v1 storage

## Summary and motivation

Cadence v1 missed major parts of a developer's real daily typing (shifted symbols, capitalization/punctuation focus, realistic CLI commands, Lean 4 / SQL / TOML code, multiline auto-indent, `Ctrl+W`, and custom corpora feeding the learner) while maintaining 10 SQLite migrations, 6 dead settings, async background workers, and one-use snippet retirement.

Cadence v2 makes all **six daily typing activities** first-class citizens feeding **one unified skill model**, integrates local code/note/CLI files directly via `[sources]` in `config.toml`, and collapses persistence into a clean 3-table synchronous SQLite WAL store.

## Observable behaviour

### 1. Six First-Class Daily Activities
Every enabled activity participates in Law IV's multi-day deficit scheduler (typically picking 4–5 activities per 15-minute sitting so every phase is substantial, >=90s, while covering all 6 over every 2-day window):

1. **Prose (`prose`):** Natural paragraphs with real capitalization and punctuation (`, . ; : ? ! " ' - ( )`) from `corpus/prose-en-v2.tsv` plus local note sources.
2. **Chords & Vocabulary (`chords`):** High-frequency words (`corpus/words-en-v2.tsv`) blended with dynamically generated prompts targeting your weakest unified chords, capitalization shifts, punctuation transitions, and due SRS lexemes.
3. **Code (`code`):** Multi-line real idioms across Rust, Python, TypeScript, Lean 4 (ASCII syntax), SQL, and TOML—plus chunks from your own repos configured in `[sources]`. Pressing `Enter` matches `'\n'` and **auto-advances leading structural indentation** (scored neutrally per Law I); `Tab` jumps to expected indent; `Ctrl+W` / `Alt+Backspace` deletes the previous word without erasing first-attempt history.
4. **Shell & CLI (`shell`):** Realistic terminal commands (`git`, `rg`, `cargo`, `docker`, `jq`, `ssh`, `awk`, pipes `|`, redirects `2>&1`, flags `--format=json`, paths `~/.config/cadence`) plus local shell snippet files.
5. **Number & Symbol Row (`symbols`):** Real developer mixed patterns—ISO timestamps (`2026-12-28T11:30Z`), semver (`v2.0.0-rc.1`), hex (`0x7fff_4a20`), shifted symbols (`!@#$%^&*()_+-=`), bracketed generics (`Vec<&'a str>`), currency/percentages (`$49.50`, `98.4%`), and CLI key=value flags. Never `"box 4821"` again.
6. **Numpad (`numpad`):** The proven 5-family Enter-submitted cycle (plain integers, decimals, signed values, arithmetic operations, chained expressions).

### 2. Local `[sources]` Corpus Sync
In `~/.config/cadence/v2.toml`:
```toml
[sources]
code = ["~/workspace/my-project/src"]
prose = ["~/notes"]
shell = ["~/.config/cadence/cli-snippets.sh"]
```
Cadence scans configured paths at startup (bounded, deterministic, skipping binaries/minified lines/secrets patterns), splits code into clean multi-line logical chunks (2–6 lines, 40–220 chars) and prose into natural sentences/paragraphs, and feeds them directly into daily sessions, unified skill tracking, and SRS.

### 3. Wired-Only Configuration (`v2.toml`)
Every single setting in `Config` is actively wired—zero phantom knobs:
- `daily_minutes` (default `15`, range `5..=60`)
- `activities` (enabled list + optional weights; defaults to all 6)
- `accuracy_target_pct` (default `98`, range `90..=100` — actually drives Law VI pace gating!)
- `correction_mode` (`"required" | "flow"`)
- `theme` (`"dark" | "light" | "terminal"`)
- `text_size` (`"auto" | "large" | "normal"`)
- `show_live_pace` (`true | false` — actually toggles live WPM/pace indicator in Practice!)
- `sources` (`code`, `prose`, `shell` local paths)

### 4. Synchronous SQLite WAL Store (`v2.sqlite`, Schema v1)
Three clean tables, committed synchronously in WAL mode between exercises and at session end (<0.5 ms):
1. `sessions` — completed session summaries, per-activity WPM/accuracy/seconds, cumulative activity deficit snapshots, and pace targets.
2. `skills` — unified skill posterior state (`skill_key`, `kind`, `attempts`, `misses`, `mean_iki_us`, `last_session_seq`).
3. `srs_items` — per-lexeme spaced-repetition state (`item_key`, `activity`, `rung`, `due_day`, `last_clean_day`, `lapses`).

No background `SaveWorker`, no `ConfigWorker`, no hash-chained binary chunks, no snippet retirement ledger, and restoring a backup works cleanly without disabling anything.

## Proof obligations

- Scoring, auto-indent neutrality, unified skill posterior updates, SRS transitions, daily activity deficit scheduling, candidate selection, and pace updates all follow the exact equations proved in [2026-12-28-v2-lean-calculus-of-practice.md](2026-12-28-v2-lean-calculus-of-practice.md) and are verified via differential tests against `cadence-calc`.
- SQLite persistence, TOML config round-trip, and `[sources]` chunking are verified via unit and integration tests using temporary directories (`tempfile`).

## Design and boundaries

- `src/config.rs`: typed config with validated bounds and clean TOML round-trip.
- `src/store.rs`: synchronous `rusqlite` WAL wrapper with 3-table Schema v1 and atomic transactions.
- `src/corpus.rs`: embedded/shipped corpus loader + `[sources]` scanner/chunker.
- `src/activities.rs`: 6 activity prompt builders wired to Law V's diversity-constrained selector.

## Decision log

- **2026-12-28 (owner):** Accepted as part of the Cadence v2 reboot.
