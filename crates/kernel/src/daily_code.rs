//! Opt-in daily code practice v1 (#124). No extra time: the ordinary
//! allocator distributes the entire selected budget once, across this
//! ordered template instead of the plain template. Probes split prose only.

use crate::transition::Origin;

/// How practice was started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Multi-phase routine from Today.
    Daily,
    /// Explicit track selection.
    Track,
    /// Standalone pack, including coached code packs.
    Pack,
}

/// Shipped coaching languages. New fixed choices never expand Alternate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Rust.
    Rust,
    /// Shell.
    Shell,
    /// Python.
    Python,
    /// TypeScript.
    TypeScript,
}

/// Persistent opt-in; a missing key means `Off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// Preserve the plain routine.
    Off,
    /// One language every day.
    Fixed(Language),
    /// Rotate Rust and shell after a completed daily code phase.
    Alternate,
    /// Explicit rotation through all four languages.
    Cycle,
}

/// Fold in durable order. An incomplete daily phase, synthetic input,
/// non-code session or extra pack cannot consume a turn.
#[must_use]
pub fn advance(
    prior: Option<Language>,
    mode: Mode,
    origin: Origin,
    completed: Option<Language>,
) -> Option<Language> {
    match (mode, origin, completed) {
        (Mode::Daily, Origin::Complete, Some(next)) => Some(next),
        (Mode::Daily, Origin::Complete, None)
        | (Mode::Daily, Origin::Interrupted | Origin::Outside | Origin::Synthetic, _)
        | (Mode::Track | Mode::Pack, _, _) => prior,
    }
}

/// Resolve once before planning, starting with Rust when alternating.
#[must_use]
pub fn language(setting: Setting, prior: Option<Language>) -> Option<Language> {
    match setting {
        Setting::Off => None,
        Setting::Fixed(chosen) => Some(chosen),
        Setting::Alternate => match prior {
            Some(Language::Rust) => Some(Language::Shell),
            Some(Language::Shell | Language::Python | Language::TypeScript) | None => {
                Some(Language::Rust)
            }
        },
        Setting::Cycle => match prior {
            Some(Language::Rust) => Some(Language::Shell),
            Some(Language::Shell) => Some(Language::Python),
            Some(Language::Python) => Some(Language::TypeScript),
            Some(Language::TypeScript) | None => Some(Language::Rust),
        },
    }
}

/// An ordinary slice or a language-specific code slice/report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Partition {
    /// Existing track and headline rules still apply inside this partition.
    Ordinary,
    /// Code metrics never enter ordinary aggregates or another language.
    Code(Language),
}

/// Extra partition check for learner history, reviews, pace and reports.
#[must_use]
pub fn contributes(source: Partition, report: Partition) -> bool {
    matches!(
        (source, report),
        (Partition::Ordinary, Partition::Ordinary)
            | (
                Partition::Code(Language::Rust),
                Partition::Code(Language::Rust)
            )
            | (
                Partition::Code(Language::Shell),
                Partition::Code(Language::Shell)
            )
            | (
                Partition::Code(Language::Python),
                Partition::Code(Language::Python)
            )
            | (
                Partition::Code(Language::TypeScript),
                Partition::Code(Language::TypeScript)
            )
    )
}

/// Order and timing of one enabled phase in the integrated template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Warm-up.
    WarmUp,
    /// Adaptive words.
    Words,
    /// Number row.
    NumberRow,
    /// Keypad, omitted when disabled.
    Keypad,
    /// The sole programming phase.
    Code(Language),
    /// Prose including any due transfer probe.
    Prose,
    /// Review.
    Review,
}

/// Minimum seconds plus residual weight in seconds at the 900-second
/// reference budget. The complete template's weights sum to 640 seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Phase consuming this allocation.
    pub phase: Phase,
    /// Guaranteed positive allocation.
    pub minimum: u64,
    /// Share of remaining seconds, not an additional charge.
    pub weight: u64,
}

// Daily-code v1. Keep the ordinary minima and take 60 s of residual
// weight from each of words and keypad. Code gets 30 s plus 90 s weight.
const WARM_UP: Budget = Budget {
    phase: Phase::WarmUp,
    minimum: 20,
    weight: 40,
};
const WORDS: Budget = Budget {
    phase: Phase::Words,
    minimum: 60,
    weight: 180,
};
const ROW: Budget = Budget {
    phase: Phase::NumberRow,
    minimum: 30,
    weight: 90,
};
const KEYPAD: Budget = Budget {
    phase: Phase::Keypad,
    minimum: 45,
    weight: 75,
};
const PROSE: Budget = Budget {
    phase: Phase::Prose,
    minimum: 60,
    weight: 120,
};
const REVIEW: Budget = Budget {
    phase: Phase::Review,
    minimum: 15,
    weight: 45,
};
const CODE_MINIMUM: u64 = 30;
const CODE_WEIGHT: u64 = 90;

/// The integrated schedule always has seven positions, including one
/// optional keypad position. Flatten before calling `plan::allocate`.
pub type Template = [Option<Budget>; 7];

/// `None` delegates unchanged to ordinary planning or a standalone pack.
#[must_use]
pub fn schedule(mode: Mode, chosen: Option<Language>, keypad: bool) -> Option<Template> {
    let (Mode::Daily, Some(lang)) = (mode, chosen) else {
        return None;
    };
    let code = Budget {
        phase: Phase::Code(lang),
        minimum: CODE_MINIMUM,
        weight: CODE_WEIGHT,
    };
    Some([
        Some(WARM_UP),
        Some(WORDS),
        Some(ROW),
        if keypad { Some(KEYPAD) } else { None },
        Some(code),
        Some(PROSE),
        Some(REVIEW),
    ])
}
