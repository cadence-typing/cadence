//! Bounded, seeded practice draws and metadata-only reserved eligibility.
//! All corpus operations happen before key admission.

use std::collections::BTreeSet;

use cadence_core::UtcDay;
use cadence_core::code::{Candidate, CheckStage, Draw, Pair, check_slot, choose, contains_pair};
use rand::RngCore;

use super::{Bands, Bank, BankError, Metadata, Posting, SnippetId};
use crate::{PlanRng, SelectionPolicy};

/// Authored material match for one direction within a single language bank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// Adjacent units in typing order.
    pub pair: Pair,
    /// Authored context shared by both reserved roles.
    pub context: &'static str,
    /// Length and punctuation-count buckets, not an accuracy estimate.
    pub bands: Bands,
}

impl Bank {
    /// All occurrences, including overlaps, in stable ID and offset order.
    /// A posting cannot span the end of a snippet.
    pub fn occurrences(&self, pair: Pair) -> impl Iterator<Item = Posting> + '_ {
        self.starts(pair.first)
            .iter()
            .copied()
            .filter(move |posting| {
                let Some(item) = self.items.get(&posting.id) else {
                    return false;
                };
                let Ok(offset) = usize::try_from(posting.offset.get()) else {
                    return false;
                };
                contains_pair(item.decoded.as_bytes(), offset, pair)
            })
    }

    fn matching_ids(&self, pair: Pair) -> BTreeSet<SnippetId> {
        self.occurrences(pair).map(|posting| posting.id).collect()
    }

    /// One seeded ticket per ID in the prefix, even for an ineligible row.
    /// No draw rather than widening the prefix or borrowing reserved text.
    ///
    /// # Errors
    /// Refuse an unrepresentable bound or position.
    pub fn practice(
        &self,
        target: Option<Pair>,
        recent_families: &[&str],
        selection: &SelectionPolicy,
        rng: &mut PlanRng,
    ) -> Result<Option<Metadata>, BankError> {
        let prefix = selection.maximum_candidates_per_slot;
        let bound = u32::try_from(prefix).map_err(|_width| BankError::Prefix)?;
        let ids = target.map(|pair| self.matching_ids(pair));
        let mut best = None;
        let mut winner = None;
        for (index, item) in self.entries().take(prefix).enumerate() {
            let draw = Draw {
                index: u32::try_from(index).map_err(|_width| BankError::Prefix)?,
                ticket: rng.next_u64(),
            };
            best = choose(
                best,
                Candidate {
                    draw,
                    role: item.role,
                    matched: ids
                        .as_ref()
                        .is_none_or(|matches| matches.contains(&item.id)),
                    repeated: recent_families.contains(&item.family),
                },
                bound,
            );
            if best == Some(draw) {
                winner = Some(item);
            }
        }
        Ok(winner)
    }

    /// Stable, unique candidates for a matched check. The caller still needs
    /// a successful one-use retirement before any reserved text is revealed.
    pub fn check_candidates<'a>(
        &'a self,
        target: Match,
        stage: CheckStage,
        today: UtcDay,
        retired: &'a BTreeSet<SnippetId>,
    ) -> impl Iterator<Item = Metadata> + 'a {
        let ids = self.matching_ids(target.pair);
        self.entries().filter(move |item| {
            let matched = item.context == target.context
                && item.bands == target.bands
                && ids.contains(&item.id);
            check_slot(
                stage,
                item.role,
                today.days_since_epoch(),
                matched,
                retired.contains(&item.id),
            )
        })
    }
}
