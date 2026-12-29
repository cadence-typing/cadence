//! Pure Rust runtime mirroring the proved Lean 4 Calculus of Practice (Laws II–VI).
//!
//! Every arithmetic formula matches `lean/Calculus/{Skill,SRS,Schedule,Select,Pace}.lean`
//! and is differentially tested against the compiled Lean oracle `cadence-calc`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Bounded basis points (`0..=10_000`), aligned with `Calculus.Skill.errorPosteriorBps_le_10000`
/// and `Calculus.Ledger.accuracyBps_le_10000`.
#[tauten::refined(value <= 10_000, serde)]
#[tauten::persisted]
pub struct BasisPoints(u64);

impl BasisPoints {
    pub const ZERO: Self = Self::lit::<0>();
    pub const FULL: Self = Self::lit::<10_000>();

    /// Clamp any raw `u64` into the valid `0..=10_000` basis-point range.
    #[must_use]
    pub const fn clamped(raw: u64) -> Self {
        match Self::try_new(if raw > 10_000 { 10_000 } else { raw }) {
            Some(v) => v,
            None => Self::FULL,
        }
    }
}

/// Bounded spaced-repetition ladder rung (`0..=4`), aligned with `Calculus.SRS.rung_bounded`.
#[tauten::refined(value <= 4, serde)]
#[tauten::persisted]
pub struct SrsRung(u64);

impl SrsRung {
    pub const ZERO: Self = Self::lit::<0>();
    pub const MAX: Self = Self::lit::<4>();

    /// Clamp any raw `u64` into the valid `0..=4` rung range.
    #[must_use]
    pub const fn clamped(raw: u64) -> Self {
        match Self::try_new(if raw > 4 { 4 } else { raw }) {
            Some(v) => v,
            None => Self::MAX,
        }
    }
}

/// Strictly positive pace target in WPM (`>= 1`), aligned with `Calculus.Pace.stepPace_pos`.
#[tauten::refined(value >= 1, serde)]
#[tauten::persisted]
pub struct PaceTargetWpm(u64);

impl PaceTargetWpm {
    pub const FLOOR: Self = Self::lit::<1>();

    /// Clamp any raw `u64` to at least `1` WPM.
    #[must_use]
    pub const fn clamped(raw: u64) -> Self {
        match Self::try_new(if raw == 0 { 1 } else { raw }) {
            Some(v) => v,
            None => Self::FLOOR,
        }
    }
}

/// The six first-class daily typing activities.
#[tauten::persisted]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Activity {
    /// Natural prose paragraphs with capitalization and punctuation.
    Prose,
    /// Targeted vocabulary, Shift chords, and weak transitions.
    Chords,
    /// Multi-line programming idioms (Rust, Python, TypeScript, Lean 4, SQL, TOML + local repos).
    Code,
    /// Realistic terminal/CLI commands, pipes, flags, redirects, and paths.
    Shell,
    /// Number row + shifted symbols, ISO dates, semver, hex, brackets, and key=value flags.
    Symbols,
    /// Full numeric keypad (plain, decimal, signed, operations, chains).
    Numpad,
}

impl Activity {
    /// Canonical order of all six activities.
    pub const ALL: [Self; 6] = [
        Self::Prose,
        Self::Chords,
        Self::Code,
        Self::Shell,
        Self::Symbols,
        Self::Numpad,
    ];

    /// Stable numeric ID matching Lean's `Nat` activity identifiers.
    #[must_use]
    pub const fn id(self) -> usize {
        match self {
            Self::Prose => 0,
            Self::Chords => 1,
            Self::Code => 2,
            Self::Shell => 3,
            Self::Symbols => 4,
            Self::Numpad => 5,
        }
    }

    /// Reconstruct from stable numeric ID.
    #[must_use]
    pub const fn from_id(id: usize) -> Option<Self> {
        match id {
            0 => Some(Self::Prose),
            1 => Some(Self::Chords),
            2 => Some(Self::Code),
            3 => Some(Self::Shell),
            4 => Some(Self::Symbols),
            5 => Some(Self::Numpad),
            _ => None,
        }
    }

    /// Parse from config/database slug.
    #[must_use]
    pub fn from_slug(s: &str) -> Option<Self> {
        match s {
            "prose" => Some(Self::Prose),
            "chords" => Some(Self::Chords),
            "code" => Some(Self::Code),
            "shell" => Some(Self::Shell),
            "symbols" => Some(Self::Symbols),
            "numpad" => Some(Self::Numpad),
            _ => None,
        }
    }

    /// Canonical lowercase slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Prose => "prose",
            Self::Chords => "chords",
            Self::Code => "code",
            Self::Shell => "shell",
            Self::Symbols => "symbols",
            Self::Numpad => "numpad",
        }
    }

    /// Human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Prose => "Prose & Punctuation",
            Self::Chords => "Words & Weak Chords",
            Self::Code => "Code",
            Self::Shell => "Shell & CLI",
            Self::Symbols => "Number & Symbol Row",
            Self::Numpad => "Numpad",
        }
    }

    /// Default relative share weight (sums to 10,000 bps across all six).
    #[must_use]
    pub const fn default_weight(self) -> u64 {
        match self {
            Self::Prose => 2_000,
            Self::Chords => 2_000,
            Self::Code => 2_200,
            Self::Shell => 1_400,
            Self::Symbols => 1_400,
            Self::Numpad => 1_000,
        }
    }

    /// Minimum viable phase duration in seconds so no phase feels truncated.
    #[must_use]
    pub const fn min_seconds(self) -> u64 {
        90
    }

    /// Whether exercises in this activity use multiline code auto-indentation.
    #[must_use]
    pub const fn uses_auto_indent(self) -> bool {
        matches!(self, Self::Code)
    }

    /// Whether exercises in this activity require Enter submission (Numpad).
    #[must_use]
    pub const fn enter_to_submit(self) -> bool {
        matches!(self, Self::Numpad)
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

// ============================================================================
// Law II: Unified Skill Lattice & Recency Posterior (`Calculus.Skill`)
// ============================================================================

/// Kind of typing skill in the unified skill space.
#[tauten::persisted]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillKind {
    /// Single key or shifted chord (e.g. `A`, `(`, `$`, `;`).
    Chord,
    /// Two-character motor transition (e.g. `th`, `::`, `->`, `$(`, `T->h`).
    Transition,
    /// Full word, flag, or code lexeme.
    Lexeme,
}

impl SkillKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chord => "chord",
            Self::Transition => "transition",
            Self::Lexeme => "lexeme",
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "chord" => Some(Self::Chord),
            "transition" => Some(Self::Transition),
            "lexeme" => Some(Self::Lexeme),
            _ => None,
        }
    }
}

/// Beta(1, 19) prior alpha (5% baseline error prior).
pub const PRIOR_ALPHA: u64 = 1;
/// Beta(1, 19) prior beta.
pub const PRIOR_BETA: u64 = 19;
/// Recency decay half-life in completed sessions.
pub const HALF_LIFE_SESSIONS: u64 = 7;
/// Attempt count below which a skill receives a strictly positive exploration bonus.
pub const COLD_THRESHOLD: u64 = 12;
/// Maximum cold-skill exploration bonus in basis points.
pub const EXPLORATION_SCALE: u64 = 400;

/// Beta(1, 19) posterior error weakness in basis points (`0..=10000`).
#[tauten::pure]
#[tauten::ensures(result <= 10_000)]
#[must_use]
pub fn error_posterior_bps(attempts: u64, misses: u64) -> u64 {
    let m = misses.min(attempts);
    let num = u128::from(m)
        .saturating_add(u128::from(PRIOR_ALPHA))
        .saturating_mul(10_000);
    let den = u128::from(attempts)
        .saturating_add(u128::from(PRIOR_ALPHA))
        .saturating_add(u128::from(PRIOR_BETA));
    let q = num.checked_div(den).unwrap_or(0);
    u64::try_from(q).unwrap_or(10_000)
}

/// Typed Sovel refinement wrapper for [`error_posterior_bps`].
#[tauten::pure]
#[must_use]
pub fn error_posterior_refined(attempts: u64, misses: u64) -> BasisPoints {
    BasisPoints::clamped(error_posterior_bps(attempts, misses))
}

/// Integer exponential recency decay with half-life `7` sessions.
#[tauten::pure]
#[tauten::ensures(result <= weight)]
#[must_use]
pub fn decay_weight(weight: u64, age_sessions: u64) -> u64 {
    let halvings = age_sessions / HALF_LIFE_SESSIONS;
    if halvings >= 64 {
        return 0;
    }
    let shift = u32::try_from(halvings).unwrap_or(63);
    weight >> shift
}

/// Strictly positive exploration bonus for under-sampled / newly imported skills.
#[tauten::pure]
#[must_use]
pub fn exploration_bonus(attempts: u64) -> u64 {
    if attempts < COLD_THRESHOLD {
        COLD_THRESHOLD
            .saturating_sub(attempts)
            .saturating_mul(EXPLORATION_SCALE)
            / COLD_THRESHOLD
    } else {
        0
    }
}

/// Unified priority score combining Beta error posterior, latency excess, and exploration floor.
#[tauten::pure]
#[must_use]
pub fn priority_score(attempts: u64, misses: u64, latency_excess_bps: u64) -> u64 {
    error_posterior_bps(attempts, misses)
        .saturating_add(latency_excess_bps)
        .saturating_add(exploration_bonus(attempts))
}

// ============================================================================
// Law III: Vacation-Safe Spaced Repetition (`Calculus.SRS`)
// ============================================================================

/// Maximum SRS ladder rung (intervals: 1, 3, 7, 14, 30 days).
pub const MAX_RUNG: u64 = 4;

/// Spaced interval in local calendar days for a rung.
#[tauten::pure]
#[tauten::ensures(result >= 1)]
#[must_use]
pub const fn interval_for(rung: u64) -> u64 {
    match rung {
        0 => 1,
        1 => 3,
        2 => 7,
        3 => 14,
        _ => 30,
    }
}

/// Spaced-repetition state for one item/lexeme.
#[tauten::persisted]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SrsCard {
    pub rung: u64,
    pub due_day: u64,
    pub lapses: u64,
}

impl SrsCard {
    /// View the card's rung as a Sovel-refined [`SrsRung`].
    #[tauten::pure]
    #[must_use]
    pub const fn refined_rung(self) -> SrsRung {
        SrsRung::clamped(self.rung)
    }
}

/// Practice outcome for an SRS card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrsOutcome {
    Clean,
    Mistake,
}

/// Advance an SRS card on local calendar day `today`.
#[tauten::pure]
#[tauten::ensures(result.rung <= MAX_RUNG)]
#[must_use]
pub fn step_card(card: SrsCard, today: u64, outcome: SrsOutcome) -> SrsCard {
    match outcome {
        SrsOutcome::Mistake => SrsCard {
            rung: 0,
            due_day: today.saturating_add(interval_for(0)),
            lapses: card.lapses.saturating_add(1),
        },
        SrsOutcome::Clean => {
            if today < card.due_day {
                SrsCard {
                    rung: card.rung.min(MAX_RUNG),
                    due_day: card.due_day,
                    lapses: card.lapses,
                }
            } else {
                let next_rung = card.rung.saturating_add(1).min(MAX_RUNG);
                SrsCard {
                    rung: next_rung,
                    due_day: today.saturating_add(interval_for(next_rung)),
                    lapses: card.lapses,
                }
            }
        }
    }
}

/// Daily review time cap (at most 1/3 of session seconds).
#[tauten::pure]
#[tauten::ensures(result.saturating_mul(3) <= session_seconds)]
#[must_use]
pub const fn review_budget(session_seconds: u64) -> u64 {
    session_seconds / 3
}

/// Fresh/targeted practice budget (at least 2/3 of session seconds).
#[tauten::pure]
#[tauten::ensures(result.saturating_add(review_budget(session_seconds)) == session_seconds)]
#[must_use]
pub const fn fresh_budget(session_seconds: u64) -> u64 {
    session_seconds.saturating_sub(review_budget(session_seconds))
}

// ============================================================================
// Law IV: Multi-Activity Fair Daily Scheduler (`Calculus.Schedule`)
// ============================================================================

/// Activity specification for D'Hondt house-monotone apportionment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivitySpec {
    pub id: usize,
    pub weight: u64,
    pub min_sec: u64,
}

/// Allocated duration slot for one activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocSlot {
    pub id: usize,
    pub weight: u64,
    pub min_sec: u64,
    pub alloc: u64,
}

fn dhondt_beats(a: AllocSlot, b: AllocSlot) -> bool {
    let ea = u128::from(a.alloc.saturating_sub(a.min_sec)).saturating_add(1);
    let eb = u128::from(b.alloc.saturating_sub(b.min_sec)).saturating_add(1);
    u128::from(a.weight).saturating_mul(eb) > u128::from(b.weight).saturating_mul(ea)
}

/// House-monotone D'Hondt apportionment of `budget` seconds across `specs`.
/// Exact mirror of `Calculus.Schedule.apportion`.
#[tauten::pure]
#[tauten::ensures(result.len() == specs.len())]
#[must_use]
pub fn apportion(specs: &[ActivitySpec], budget: u64) -> Vec<AllocSlot> {
    let mut slots: Vec<AllocSlot> = specs
        .iter()
        .map(|s| AllocSlot {
            id: s.id,
            weight: s.weight,
            min_sec: s.min_sec,
            alloc: s.min_sec,
        })
        .collect();
    if slots.is_empty() {
        return slots;
    }
    let min_sum: u64 = specs
        .iter()
        .fold(0u64, |acc, s| acc.saturating_add(s.min_sec));
    let surplus = budget.saturating_sub(min_sum);
    for _ in 0..surplus {
        let mut best_idx = 0usize;
        for i in 1..slots.len() {
            if let (Some(&cand), Some(&best)) = (slots.get(i), slots.get(best_idx))
                && dhondt_beats(cand, best)
            {
                best_idx = i;
            }
        }
        if let Some(slot) = slots.get_mut(best_idx) {
            slot.alloc = slot.alloc.saturating_add(1);
        }
    }
    slots
}

/// Multi-day cumulative deficit row for one activity (`share_bps` sums to 10,000).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeficitRow {
    pub id: usize,
    pub share_bps: u64,
    pub deficit: i64,
}

/// Update cumulative deficits after a completed session of `budget_sec` seconds.
#[tauten::pure]
#[tauten::requires(rows.len() == served.len())]
#[tauten::ensures(result.len() == rows.len())]
#[must_use]
pub fn update_deficits(rows: &[DeficitRow], served: &[u64], budget_sec: u64) -> Vec<DeficitRow> {
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let s = served.get(i).copied().unwrap_or(0);
            let gain = i128::from(budget_sec).saturating_mul(i128::from(row.share_bps));
            let spent = i128::from(s).saturating_mul(10_000);
            let next = i128::from(row.deficit)
                .saturating_add(gain)
                .saturating_sub(spent);
            let clamped =
                i64::try_from(next.clamp(i128::from(i64::MIN), i128::from(i64::MAX))).unwrap_or(0);
            DeficitRow {
                id: row.id,
                share_bps: row.share_bps,
                deficit: clamped,
            }
        })
        .collect::<Vec<_>>()
}

/// Normalize activity weights into basis-point shares summing to exactly 10,000.
#[must_use]
pub fn normalized_shares_bps(activities: &[Activity]) -> Vec<(Activity, u64)> {
    if activities.is_empty() {
        return Vec::new();
    }
    let specs: Vec<ActivitySpec> = activities
        .iter()
        .map(|&a| ActivitySpec {
            id: a.id(),
            weight: a.default_weight(),
            min_sec: 0,
        })
        .collect();
    let slots = apportion(&specs, 10_000);
    activities
        .iter()
        .zip(slots)
        .map(|(&a, s)| (a, s.alloc))
        .collect()
}

/// Select today's daily phases: pick the highest-deficit activities that fit
/// comfortably within `budget_sec` (at least `min_seconds` each, max 5 phases for calm flow
/// unless total enabled <= 5 and all fit), then apportion `budget_sec` cleanly via Law IV.
#[must_use]
pub fn plan_daily_session(
    enabled: &[Activity],
    deficits: &HashMap<Activity, i64>,
    budget_sec: u64,
) -> Vec<(Activity, u64)> {
    if enabled.is_empty() || budget_sec == 0 {
        return Vec::new();
    }
    let mut ranked: Vec<(Activity, i64)> = enabled
        .iter()
        .map(|&a| (a, deficits.get(&a).copied().unwrap_or(0)))
        .collect();
    // Highest deficit first; break ties by canonical Activity order.
    ranked.sort_by(|(a, da), (b, db)| db.cmp(da).then_with(|| a.id().cmp(&b.id())));

    let max_phases = usize::try_from((budget_sec / 90).clamp(1, 5)).unwrap_or(1);
    let mut chosen: Vec<Activity> = ranked
        .into_iter()
        .take(max_phases)
        .map(|(a, _)| a)
        .collect();
    // Present phases in calm canonical progression order (Prose -> Chords -> Code -> Shell -> Symbols -> Numpad).
    chosen.sort_by_key(|a| a.id());

    let specs: Vec<ActivitySpec> = chosen
        .iter()
        .map(|&a| ActivitySpec {
            id: a.id(),
            weight: a.default_weight(),
            min_sec: a
                .min_seconds()
                .min(budget_sec / u64::try_from(chosen.len()).unwrap_or(1)),
        })
        .collect();
    let slots = apportion(&specs, budget_sec);
    slots
        .into_iter()
        .filter_map(|s| Activity::from_id(s.id).map(|a| (a, s.alloc)))
        .collect()
}

// ============================================================================
// Law V: Diversity-Constrained Greedy Selection (`Calculus.Select`)
// ============================================================================

/// Candidate exercise/item for diversity-constrained greedy selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub id: usize,
    pub skill: usize,
    pub score: u64,
}

fn pick_best(cands: &[Candidate]) -> Option<Candidate> {
    let mut iter = cands.iter().copied();
    let mut best = iter.next()?;
    for c in iter {
        if c.score > best.score {
            best = c;
        }
    }
    Some(best)
}

/// Greedy selection honoring hard `repeat_gap` and `max_per_skill` with graceful fallback.
/// Exact mirror of `Calculus.Select.selectBlock`.
#[tauten::pure]
#[tauten::ensures(result.len() <= count)]
#[must_use]
pub fn select_block(
    cands: &[Candidate],
    count: usize,
    repeat_gap: usize,
    max_per_skill: usize,
) -> Vec<Candidate> {
    if cands.is_empty() || count == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(count);
    let mut recent: Vec<usize> = Vec::with_capacity(repeat_gap);
    let mut skill_counts: HashMap<usize, usize> = HashMap::new();

    for _ in 0..count {
        let eligible: Vec<Candidate> = cands
            .iter()
            .copied()
            .filter(|c| {
                !recent.contains(&c.id)
                    && skill_counts.get(&c.skill).copied().unwrap_or(0) < max_per_skill
            })
            .collect();
        let chosen = pick_best(&eligible).or_else(|| pick_best(cands));
        let Some(c) = chosen else {
            break;
        };
        out.push(c);
        recent.insert(0, c.id);
        recent.truncate(repeat_gap);
        let entry = skill_counts.entry(c.skill).or_insert(0);
        *entry = entry.saturating_add(1);
    }
    out
}

// ============================================================================
// Law VI: Adaptive Pace Hysteresis & Comparability (`Calculus.Pace`)
// ============================================================================

/// Pace hysteresis thresholds in basis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaceConfig {
    pub min_acc_bps: u64,
    pub raise_acc_bps: u64,
}

impl PaceConfig {
    /// Construct from user's configured accuracy target percentage (e.g. `98` -> raise 9800, lower < 9600).
    #[must_use]
    pub const fn from_target_pct(target_pct: u8) -> Self {
        let raise = (target_pct as u64) * 100;
        let min = raise.saturating_sub(200);
        Self {
            min_acc_bps: min,
            raise_acc_bps: raise,
        }
    }
}

/// Compute next target WPM using Law VI's bounded hysteresis (`+3% / -5%`, floor `1`).
#[tauten::pure]
#[tauten::ensures(result >= 1)]
#[must_use]
pub fn step_pace(target_wpm: u64, observed_wpm: u64, acc_bps: u64, cfg: PaceConfig) -> u64 {
    if target_wpm == 0 {
        return observed_wpm.max(1);
    }
    if acc_bps < cfg.min_acc_bps {
        let lower = (target_wpm.saturating_mul(5) / 100).max(1);
        target_wpm.saturating_sub(lower).max(1)
    } else if acc_bps >= cfg.raise_acc_bps && observed_wpm >= target_wpm {
        let raise = (target_wpm.saturating_mul(3) / 100).max(1);
        target_wpm.saturating_add(raise)
    } else {
        target_wpm
    }
}

/// Typed Sovel refinement wrapper for [`step_pace`].
#[tauten::pure]
#[must_use]
pub fn step_pace_refined(
    target_wpm: PaceTargetWpm,
    observed_wpm: u64,
    acc_bps: BasisPoints,
    cfg: PaceConfig,
) -> PaceTargetWpm {
    PaceTargetWpm::clamped(step_pace(
        target_wpm.get(),
        observed_wpm,
        acc_bps.get(),
        cfg,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sovel_refinements_align_with_lean_calculus_bounds() {
        assert_eq!(BasisPoints::PREDICATE_LEAN, "(value ≤ 10000)");
        assert_eq!(SrsRung::PREDICATE_LEAN, "(value ≤ 4)");
        assert_eq!(PaceTargetWpm::PREDICATE_LEAN, "(value ≥ 1)");

        assert_eq!(BasisPoints::lit::<9800>().get(), 9800);
        assert!(BasisPoints::try_new(10_001).is_none());

        assert_eq!(SrsRung::lit::<4>().get(), 4);
        assert!(SrsRung::try_new(5).is_none());

        assert_eq!(PaceTargetWpm::lit::<60>().get(), 60);
        assert!(PaceTargetWpm::try_new(0).is_none());

        let post = error_posterior_refined(10, 2);
        assert!(post.get() <= 10_000);
        let next = step_pace_refined(
            PaceTargetWpm::lit::<60>(),
            65,
            BasisPoints::lit::<9900>(),
            PaceConfig::from_target_pct(98),
        );
        assert!(next.get() > 60);
    }
}
