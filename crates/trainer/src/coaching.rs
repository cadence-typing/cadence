//! Daily coaching (#113): adapt matched, bounded history to the shared
//! decision kernel. Presentation receives the measurements, not a formula.

use cadence_core::chunks::word_pairs::Role;
use cadence_core::word_window::{
    Comparison, OrdinaryContext, Policy, Signal, Support, Target, WordContext, prefer, signal,
};
use cadence_core::{CoreError, TextUnitIndex, TrainingChar, WordId};

use crate::TrainerPolicy;

pub mod code;
mod draw;
mod lesson;
pub use lesson::{Finding, Next, Report, prepare};

/// Identity of the single opportunity labelled by a lesson slot. The
/// reducer binds this to the served word after earlier substitutions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Designation {
    /// Expected corpus identity.
    pub word: WordId,
    /// Zero-based offset of the second letter within the word.
    pub second: TextUnitIndex,
    /// Adjacent lowercase target letters at that offset.
    pub target: [TrainingChar; 2],
    /// Baseline, drill or follow-up. Ordinary slots have no designation.
    pub role: Role,
}

/// Why this direction was selected over the other candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// More first-attempt misses than comparable pairs.
    Accuracy,
    /// Longer clean median than comparable pairs.
    Timing,
}

/// A single explainable recommendation, with both sides of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recommendation {
    /// Length and position used for the comparison.
    pub context: WordContext,
    /// Direction, opportunities, distinct sessions and clean distributions.
    pub comparison: Comparison,
    /// The kernel's winning criterion.
    pub reason: Reason,
}

impl Recommendation {
    fn key(self) -> Target {
        let [a, b] = self.comparison.target;
        Target {
            first: u32::from(a.get()),
            second: u32::from(b.get()),
            context: self.context.ordinal(),
        }
    }
}

/// Versioned fields from the same validated trainer policy as the session.
#[must_use]
pub fn measurement(policy: &TrainerPolicy) -> Policy {
    Policy {
        minimum: Support {
            count: policy.statistics.minimum_observations_for_confident_label,
            sessions: policy.statistics.minimum_sessions_for_confident_label,
        },
        error_bp: u64::from(policy.learning.focus_minimum_error_excess.get()),
        gap_bp: u64::from(policy.learning.focus_minimum_hesitation.get()),
    }
}

/// At most one recommendation across all contexts. No fallback to estimated
/// timings from totals or a weaker single-session rule on a cold start.
///
/// # Errors
/// Refuses inconsistent counts, medians or unrepresentable pooled support.
pub fn recommend<'a>(
    policy: &TrainerPolicy,
    contexts: impl IntoIterator<Item = (&'a WordContext, &'a OrdinaryContext)>,
) -> Result<Option<Recommendation>, CoreError> {
    let thresholds = measurement(policy);
    let mut best: Option<(Recommendation, Signal)> = None;
    for (&context, group) in contexts {
        for comparison in group.comparisons()? {
            let strength = signal(
                comparison.observed.sample(),
                comparison.peers.sample(),
                thresholds,
            );
            let reason = match strength {
                Signal::Invalid => {
                    return Err(CoreError::InvalidIdentity {
                        kind: "word coaching",
                        reason: "inconsistent comparison",
                    });
                }
                Signal::None => continue,
                Signal::Error(_) => Reason::Accuracy,
                Signal::Timing(_) => Reason::Timing,
            };
            let candidate = Recommendation {
                context,
                comparison,
                reason,
            };
            if best.is_none_or(|(prior, previous)| {
                prefer(strength, candidate.key(), previous, prior.key())
            }) {
                best = Some((candidate, strength));
            }
        }
    }
    Ok(best.map(|(recommendation, _strength)| recommendation))
}
