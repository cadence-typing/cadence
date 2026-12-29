//! Six first-class daily activity generators wired to Law II unified skill scores
//! and Law V diversity-constrained greedy selection.

use std::collections::{HashMap, HashSet};

use rand::Rng;

use crate::calculus::{Activity, Candidate, select_block};
use crate::corpus::{Corpus, CorpusItem};
use crate::store::ProfileSnapshot;

/// Non-empty exercise prompt identifier validated by Sovel refinement (`!value.is_empty()`).
#[tauten::refined(!value.is_empty(), serde)]
pub struct PromptId(String);

impl PromptId {
    #[tauten::pure]
    #[must_use]
    pub fn from_or_fallback(raw: String, fallback: &str) -> Self {
        Self::try_new(raw)
            .or_else(|| Self::try_new(fallback.to_string()))
            .unwrap_or_else(|| Self("prompt".to_string()))
    }
}

/// One concrete exercise prompt ready for `Ledger`.
#[derive(Debug, Clone)]
pub struct ExercisePrompt {
    pub id: PromptId,
    pub activity: Activity,
    pub text: String,
    pub source_label: String,
    pub focus_hint: String,
}

/// Generates exercises for any of the six activities, adapting continuously to the
/// unified skill model and due SRS queue.
pub struct ActivityGenerator {
    numpad_step: usize,
    symbol_step: usize,
    seen_ids: HashSet<String>,
}

impl Default for ActivityGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ActivityGenerator {
    #[must_use]
    pub fn new() -> Self {
        Self {
            numpad_step: 0,
            symbol_step: 0,
            seen_ids: HashSet::new(),
        }
    }

    /// Produce the next prompt for `activity` using Law II priorities and Law V selection.
    pub fn next_prompt(
        &mut self,
        activity: Activity,
        corpus: &Corpus,
        profile: &ProfileSnapshot,
        today: u64,
        rng: &mut impl Rng,
    ) -> ExercisePrompt {
        let skill_scores = build_skill_priority_map(profile);
        match activity {
            Activity::Prose => self.pick_from_items(activity, &corpus.prose, &skill_scores),
            Activity::Code => self.pick_from_items(activity, &corpus.code, &skill_scores),
            Activity::Shell => self.pick_from_items(activity, &corpus.shell, &skill_scores),
            Activity::Chords => {
                self.build_chords_prompt(corpus, profile, today, &skill_scores, rng)
            }
            Activity::Symbols => self.build_symbols_prompt(&skill_scores, rng),
            Activity::Numpad => self.build_numpad_prompt(rng),
        }
    }

    fn pick_from_items(
        &mut self,
        activity: Activity,
        items: &[CorpusItem],
        skill_scores: &HashMap<String, u64>,
    ) -> ExercisePrompt {
        if items.is_empty() {
            return ExercisePrompt {
                id: PromptId::from_or_fallback(format!("fallback-{}", activity.slug()), "fallback"),
                activity,
                text: "Practice steadily with clean accuracy before speed.".to_string(),
                source_label: "fallback".to_string(),
                focus_hint: "steady flow".to_string(),
            };
        }
        // Reset seen history if we've cycled through the whole bank.
        if self.seen_ids.len() >= items.len() {
            self.seen_ids.clear();
        }
        let mut cands = Vec::with_capacity(items.len());
        let mut top_skill_by_idx: Vec<String> = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let (score, dominant_skill) = score_text(&item.text, skill_scores);
            let freshness_bonus = if self.seen_ids.contains(&item.id) {
                0
            } else {
                500
            };
            cands.push(Candidate {
                id: idx,
                skill: hash_skill(&dominant_skill),
                score: score.saturating_add(freshness_bonus),
            });
            top_skill_by_idx.push(dominant_skill);
        }
        let picked = select_block(&cands, 1, 3, 2);
        let chosen_idx = picked.first().map_or(0, |c| c.id);
        let item = items.get(chosen_idx).unwrap_or(&items[0]);
        self.seen_ids.insert(item.id.clone());
        let focus = top_skill_by_idx
            .get(chosen_idx)
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| item.source.clone());
        ExercisePrompt {
            id: PromptId::from_or_fallback(item.id.clone(), "item"),
            activity,
            text: item.text.clone(),
            source_label: item.source.clone(),
            focus_hint: format!("focus: {focus}"),
        }
    }

    /// Targeted Words + Shift Capitalization + Punctuation Chords + Due SRS Review.
    fn build_chords_prompt(
        &mut self,
        corpus: &Corpus,
        profile: &ProfileSnapshot,
        today: u64,
        skill_scores: &HashMap<String, u64>,
        rng: &mut impl Rng,
    ) -> ExercisePrompt {
        let mut tokens: Vec<String> = Vec::with_capacity(14);
        let mut hint = String::from("adaptive words & chords");

        // 1. Up to 3 due SRS items (Law III FIFO queue).
        for rec in profile
            .due_items(today, Some(Activity::Chords))
            .into_iter()
            .take(3)
        {
            tokens.push(rec.item_key.clone());
            hint = format!("due review + weak chords ({})", rec.item_key);
        }

        // 2. Score a deterministic window of words by unified skill priority via Law V.
        if !corpus.words.is_empty() {
            let mut cands = Vec::with_capacity(300);
            let step = (corpus.words.len() / 300).max(1);
            let offset = rng.random_range(0..step);
            let mut idx = offset;
            while idx < corpus.words.len() && cands.len() < 300 {
                if let Some(w) = corpus.words.get(idx) {
                    let (score, dom) = score_text(w, skill_scores);
                    cands.push(Candidate {
                        id: idx,
                        skill: hash_skill(&dom),
                        score,
                    });
                }
                idx = idx.saturating_add(step);
            }
            let need = 12usize.saturating_sub(tokens.len());
            let picked = select_block(&cands, need, 4, 3);
            for (pos, cand) in picked.into_iter().enumerate() {
                if let Some(word) = corpus.words.get(cand.id) {
                    // Inject realistic Shift capitalization & punctuation transitions
                    // so uppercase and punctuation actually enter the unified learner!
                    let formatted = match pos % 5 {
                        0 => capitalize(word),
                        2 => format!("{word},"),
                        4 => format!("\"{word}\""),
                        _ => word.clone(),
                    };
                    tokens.push(formatted);
                }
            }
        }

        if tokens.is_empty() {
            tokens = vec![
                "Steady",
                "rhythm,",
                "clean",
                "\"chords\"",
                "build",
                "speed.",
            ]
            .into_iter()
            .map(String::from)
            .collect();
        }
        let text = tokens.join(" ");
        let id = PromptId::from_or_fallback(format!("chords-{}", rng.random::<u32>()), "chords");
        ExercisePrompt {
            id,
            activity: Activity::Chords,
            text,
            source_label: "adaptive".to_string(),
            focus_hint: hint,
        }
    }

    /// Realistic developer Number & Symbol Row patterns (zero "box 4821" toys!).
    fn build_symbols_prompt(
        &mut self,
        _skill_scores: &HashMap<String, u64>,
        rng: &mut impl Rng,
    ) -> ExercisePrompt {
        let family = self.symbol_step % 6;
        self.symbol_step = self.symbol_step.saturating_add(1);

        let (label, text) = match family {
            0 => {
                // ISO timestamps + semver tags
                let y = rng.random_range(2024..=2028);
                let mo = rng.random_range(1..=12);
                let d = rng.random_range(1..=28);
                let h = rng.random_range(0..=23);
                let mi = rng.random_range(0..=59);
                let maj = rng.random_range(1..=4);
                let min = rng.random_range(0..=19);
                let pat = rng.random_range(0..=9);
                (
                    "timestamps & semver",
                    format!(
                        "{y}-{mo:02}-{d:02}T{h:02}:{mi:02}Z v{maj}.{min}.{pat}-rc.{} #{}",
                        rng.random_range(1..=6),
                        rng.random_range(100..=999)
                    ),
                )
            }
            1 => {
                // CLI flags, key=value, and paths
                let threads = rng.random_range(2..=32);
                let port = rng.random_range(3000..=9090);
                (
                    "flags & paths",
                    format!(
                        "--threads={threads} --bind=127.0.0.1:{port} ~/.config/cadence/v2.toml"
                    ),
                )
            }
            2 => {
                // Shifted number-row symbols & brackets
                let n1 = rng.random_range(10..=99);
                let n2 = rng.random_range(1..=9);
                (
                    "shifted symbols",
                    format!("(!@#) $49.{n1} + {n2}0% == (a_b & c^d) | [x*y] != 0"),
                )
            }
            3 => {
                // Hex literals, bitmasks, and generics
                let hex1: u16 = rng.random();
                let hex2: u16 = rng.random();
                (
                    "hex & generics",
                    format!("0x{hex1:04x}_{hex2:04x} Result<Vec<&'a str>, IoError>"),
                )
            }
            4 => {
                // Currency, ratios, and percentages
                let d1 = rng.random_range(12..=450);
                let c1 = rng.random_range(10..=99);
                let pct = rng.random_range(91..=99);
                let dec = rng.random_range(1..=9);
                (
                    "rates & currency",
                    format!("${d1}.{c1} ({pct}.{dec}%) delta=+{dec}.5ms ratio=3/4"),
                )
            }
            _ => {
                // Env vars, URLs, and query params
                let id = rng.random_range(100..=999);
                let lim = rng.random_range(10..=50);
                (
                    "urls & env",
                    format!("RUST_LOG=info https://host:8443/v2/items?id={id}&limit={lim}"),
                )
            }
        };

        ExercisePrompt {
            id: PromptId::from_or_fallback(format!("symbols-{}", self.symbol_step), "symbols"),
            activity: Activity::Symbols,
            text,
            source_label: label.to_string(),
            focus_hint: format!("row & symbols: {label}"),
        }
    }

    /// Proven 5-family Numpad cycle: plain, decimal, signed, operation, chain (Enter-submitted).
    fn build_numpad_prompt(&mut self, rng: &mut impl Rng) -> ExercisePrompt {
        // 10-slot cycle: 3 plain, 2 decimal, 1 signed, 3 operation, 1 chain
        let slot = self.numpad_step % 10;
        self.numpad_step = self.numpad_step.saturating_add(1);
        let ops = ['+', '-', '*', '/'];

        let (family, text) = match slot {
            0 | 3 | 6 => {
                let n = rng.random_range(100..=99_999);
                ("plain", format!("{n}"))
            }
            1 | 5 => {
                let whole = rng.random_range(0..=999);
                let frac = rng.random_range(0..=99);
                ("decimal", format!("{whole}.{frac:02}"))
            }
            2 => {
                let whole = rng.random_range(1..=999);
                let frac = rng.random_range(0..=99);
                ("signed", format!("-{whole}.{frac:02}"))
            }
            4 | 7 | 8 => {
                let a = rng.random_range(10..=999);
                let b = rng.random_range(2..=99);
                let op = ops[rng.random_range(0..ops.len())];
                ("operation", format!("{a}{op}{b}"))
            }
            _ => {
                let a = rng.random_range(10..=250);
                let b = rng.random_range(2..=50);
                let c = rng.random_range(1..=25);
                let op1 = ops[rng.random_range(0..2)];
                let op2 = ops[rng.random_range(0..ops.len())];
                ("chain", format!("{a}{op1}{b}{op2}{c}"))
            }
        };

        ExercisePrompt {
            id: PromptId::from_or_fallback(format!("numpad-{}", self.numpad_step), "numpad"),
            activity: Activity::Numpad,
            text,
            source_label: format!("numpad:{family}"),
            focus_hint: format!("keypad {family} (Enter to submit)"),
        }
    }
}

#[tauten::pure]
fn build_skill_priority_map(profile: &ProfileSnapshot) -> HashMap<String, u64> {
    let baseline_iki = profile.median_iki_us();
    let mut map = HashMap::with_capacity(profile.skills.len());
    for rec in profile.skills.values() {
        let p = rec.effective_priority(profile.session_count, baseline_iki);
        let entry = map.entry(rec.key.clone()).or_insert(0);
        *entry = (*entry).max(p);
    }
    map
}

/// Score a candidate text by the average/peak unified skill priority of its chords & transitions.
#[tauten::pure]
fn score_text(text: &str, skill_scores: &HashMap<String, u64>) -> (u64, String) {
    let mut best_skill = String::new();
    let mut best_score = 0u64;
    let mut total = 0u64;
    let mut count = 0u64;

    // Default cold-skill score ensures unseen chords/transitions always have positive pull (Law II).
    let cold_default = crate::calculus::priority_score(0, 0, 0);

    let mut previous = None;
    for ch in text.chars() {
        if ch.is_whitespace() {
            previous = None;
            continue;
        }
        let key = ch.to_string();
        let sc = skill_scores.get(&key).copied().unwrap_or(cold_default);
        total = total.saturating_add(sc);
        count = count.saturating_add(1);
        if sc > best_score {
            best_score = sc;
            best_skill = key;
        }
        if let Some(prev) = previous.replace(ch) {
            let mut bi = String::with_capacity(2);
            bi.push(prev);
            bi.push(ch);
            let bsc = skill_scores.get(&bi).copied().unwrap_or(cold_default);
            total = total.saturating_add(bsc);
            count = count.saturating_add(1);
            if bsc > best_score {
                best_score = bsc;
                best_skill = bi;
            }
        }
    }
    let avg = total.checked_div(count).unwrap_or(cold_default);
    (avg.saturating_add(best_score / 2), best_skill)
}

#[tauten::pure]
fn hash_skill(skill: &str) -> usize {
    let mut h: usize = 5381;
    for b in skill.bytes() {
        h = h.wrapping_mul(33).wrapping_add(usize::from(b));
    }
    h
}

#[tauten::pure]
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(word.len());
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn score_text_counts_adjacent_transitions_but_not_across_whitespace() {
        let scores = HashMap::from([("a".into(), 2), ("b".into(), 4), ("ab".into(), 12)]);
        assert_eq!(score_text("ab", &scores), (12, "ab".into()));
        assert_eq!(score_text(" a\nb ", &scores), (5, "b".into()));
    }

    #[test]
    fn all_six_activities_generate_realistic_prompts() {
        let corpus = Corpus::embedded();
        let profile = ProfileSnapshot::default();
        let mut generator = ActivityGenerator::new();
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        for activity in Activity::ALL {
            let p = generator.next_prompt(activity, &corpus, &profile, 20_000, &mut rng);
            assert!(!p.text.is_empty(), "{activity:?} produced empty prompt");
            assert_eq!(p.activity, activity);
        }

        // Verify Number & Symbol Row covers shifted symbols across its 6 families.
        let mut symbol_texts = Vec::new();
        for _ in 0..6 {
            symbol_texts.push(
                generator
                    .next_prompt(Activity::Symbols, &corpus, &profile, 20_000, &mut rng)
                    .text,
            );
        }
        let joined = symbol_texts.join(" ");
        assert!(joined.contains("--"), "expected CLI flags in symbols");
        assert!(joined.contains("0x"), "expected hex literals in symbols");
        assert!(joined.contains('!'), "expected shifted symbols");
    }
}
