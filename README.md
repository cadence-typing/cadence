# Cadence v2

A calm, offline, personal daily typing practice TUI covering **all of your real typing activities**, governed by a **proved Lean 4 Calculus of Practice**.

> Cadence v1's final pre-reboot commit is preserved at git tag `v1-final`.

## Six Daily Typing Activities (One Unified Skill Model)

Every enabled activity participates in a fair multi-day deficit schedule (Law IV) and feeds a single unified skill posterior over **chords**, **transitions**, and **lexemes** (Law II):

1. **Prose & Punctuation (`prose`)** — Natural paragraphs with capitalization and punctuation (`corpus/prose-en-v2.tsv` + `[sources].prose`).
2. **Words & Weak Chords (`chords`)** — Adaptive English vocabulary blended with Shift capitalization, punctuation transitions, and due SRS reviews.
3. **Code (`code`)** — Multi-line idioms in Rust, Python, TypeScript, **Lean 4**, SQL, and TOML (+ `[sources].code`), with **score-neutral auto-indent on `Enter`/`Tab`** and **`Ctrl+W` / `Alt+Backspace` word deletion**.
4. **Shell & CLI (`shell`)** — Realistic terminal workflows (`git`, `rg`, `cargo`, `docker`, `jq`, `awk`, pipes, flags, redirects, paths + `[sources].shell`).
5. **Number & Symbol Row (`symbols`)** — ISO timestamps, semver, hex literals, CLI flags, brackets, shifted symbols (`!@#$%^&*()_+-=`), currency, and percentages.
6. **Numpad (`numpad`)** — Enter-submitted 5-family cycle (plain, decimal, signed, operations, chains).

## The Lean 4 Calculus of Practice (`lean/Calculus/` & `proofs/`)

47 verified theorems compiled natively with Lean 4 (`lake build`, zero `sorry`, standard axioms only), audited and machine-calibrated via **`TautenMachine.Calibrate`** (`proofs/Audit.lean`, `cargo tauten proofs`):

| Law | Module | What is proved |
|---|---|---|
| **Law I** | [Ledger.lean](lean/Calculus/Ledger.lean) | Write-once first-attempt immutability across arbitrary `Insert`/`Backspace`/`DeleteWord`/`AutoIndent` traces, auto-indent score neutrality, no-gaming accuracy/WPM monotonicity, commutative-monoid summary composition |
| **Law II** | [Skill.lean](lean/Calculus/Skill.lean) | Beta(1, 19) posterior error monotonicity on misses & antitonicity on clean hits, 7-session half-life recency decay antitonicity, strictly positive cold-skill exploration floor |
| **Law III** | [SRS.lean](lean/Calculus/SRS.lean) | Mistake reset to rung 0, early/same-day clean neutrality, due-day promotion strictly into the future, vacation backlog stability (`reviewBudget ≤ 1/3` session), FIFO rank progress |
| **Law IV** | [Schedule.lean](lean/Calculus/Schedule.lean) | D'Hondt apportionment exact budget conservation, minimum slice preservation, **zero Alabama paradox (house monotonicity)**, exact multi-day deficit conservation, starvation freedom when skipped |
| **Law V** | [Select.lean](lean/Calculus/Select.lean) | Repeat-gap & per-skill saturation enforcement, per-step constrained argmax optimality, graceful fallback totality |
| **Law VI** | [Pace.lean](lean/Calculus/Pace.lean) | Bounded `+3% / -5%` pace hysteresis (floor 1 WPM), accuracy-first gating, steady middle band, comparability equivalence relation |

`lean/Main.lean` compiles to `cadence-calc`, and `tests/lean_differential.rs` differentially verifies the Rust runtime directly against the Lean 4 executable.

## Architecture & tauten 2.0 (`v2.0.3`)

Single-crate purity and capability boundaries are compiler-checked via [`tauten.v2.toml`](tauten.v2.toml) (`cargo tauten check`, `ghcr.io/tauten-dev/tauten-cli:v2.0.3`):

- **Intra-crate `[components.*]` purity:** `calculus`, `ledger`, `activities`, `app`, and `tui` are locked to `effects = []` with acyclic `allowed_deps` (`0` module cycles, `0` unsafe sites).
- **Narrow startup capabilities (`TAU-S050`/`TAU-S051`):** `ReadDir`, `WriteDir`, `WallClock`, and `MonotonicClock` are minted once inside `#[tauten::startup]` in `src/main.rs` and passed into `config`, `corpus`, `store`, and the TUI loop.
- **Sovel refinements & persisted schema lock (`TAU-P001`):** `BasisPoints`, `SrsRung`, `PaceTargetWpm`, `SkillKey`, `PromptId`, `DailyMinutes`, and `AccuracyTargetPct` use `#[tauten::refined(..., serde)]` aligned with `lean/Calculus/`, while `tauten-persisted.lock` locks all transitive persisted ADTs.

## Quickstart

```bash
# Run tauten 2.0 compiler-backed MIR boundary, startup, and persisted lock checks
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/workspace" -w /workspace \
  ghcr.io/tauten-dev/tauten-cli:v2.0.3 cargo-tauten check

# Build & verify Lean 4 proofs + axiom audit + TautenMachine.Calibrate + cadence-calc
./scripts/verify-lean.sh
# (or inside tauten-lean:v2.0.3: `cargo-tauten proofs`)

# Run formatting, Clippy, unit tests, Lean differential tests, and PTY smoke test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Launch the calm daily TUI (native 2x double-height DECDHL canvas when supported)
cargo run --release

# Quick CLI checks
cargo run -- stats
cargo run -- config
```

## Configuration (`~/.config/cadence/v2.toml`)

Every setting is wired (zero dead knobs). Point `[sources]` at your own repositories, notes, or shell snippet files to practice what you actually type:

```toml
daily_minutes = 15
activities = ["prose", "chords", "code", "shell", "symbols", "numpad"]
accuracy_target_pct = 98
correction_mode = "required"   # or "flow"
theme = "dark"                 # "dark", "light", or "terminal"
text_size = "auto"             # "auto", "large", or "normal"
show_live_pace = true

[sources]
code = ["~/workspace/cadence/src"]
prose = ["~/notes"]
shell = ["~/.config/cadence/cli-snippets.sh"]
```

Local history is stored synchronously in SQLite WAL mode at `~/.local/share/cadence/v2.sqlite` (3 tables: `sessions`, `skills`, `srs_items`).
