//! Independent scan and seeded-ticket oracles for the bank adapters.

use super::*;
use crate::{PlanRng, parse_policy};
use cadence_core::UtcDay;
use cadence_core::code::{CheckStage, Pair};
use rand::{RngCore, SeedableRng};
use std::collections::{BTreeMap, BTreeSet};

fn pair([first, second]: [u8; 2]) -> Pair {
    Pair { first, second }
}

#[test]
fn postings_match_every_decoded_pair_and_overlap() -> TestResult {
    for bank in [
        Bank::shipped(Language::Rust)?,
        Bank::shipped(Language::Shell)?,
        Bank::shipped(Language::Python)?,
        Bank::shipped(Language::TypeScript)?,
        Bank::load(Language::Rust, OVERLAP, ARROWS)?,
    ] {
        let mut expected = BTreeMap::<[u8; 2], Vec<Posting>>::new();
        for (&id, entry) in &bank.items {
            for (i, two) in entry.decoded.as_bytes().windows(2).enumerate() {
                expected.entry(two.try_into()?).or_default().push(Posting {
                    id,
                    offset: TextUnitIndex::new(u32::try_from(i)?)?,
                });
            }
        }
        for (units, postings) in expected {
            assert_eq!(bank.occurrences(pair(units)).collect::<Vec<_>>(), postings);
        }
        assert_eq!(bank.occurrences(pair([0, 0])).count(), 0);
    }
    let bank = Bank::load(Language::Rust, OVERLAP, ARROWS)?;
    let offsets = |units| {
        bank.occurrences(pair(units))
            .map(|p| p.offset.get())
            .collect::<Vec<_>>()
    };
    assert_eq!(offsets(*b"::"), [16, 17]);
    assert_eq!(offsets(*b"->"), [10]);
    assert_eq!(offsets(*b"=>"), [26]);
    assert!(offsets(*b">-").is_empty());
    Ok(())
}

#[test]
fn prefix_tickets_count_items_not_offsets_and_never_draw_reserved_text() -> TestResult {
    let mut policy =
        parse_policy(include_bytes!("../../../../../../policies/trainer-v5.toml"))?.selection;
    for (language, units) in [
        (Language::Rust, *b"::"),
        (Language::Shell, *b"$("),
        (Language::Python, *b"=="),
        (Language::TypeScript, *b"=>"),
    ] {
        let bank = Bank::shipped(language)?;
        let families: Vec<_> = bank.entries().map(|entry| entry.family).collect();
        let mut indexed = PlanRng::seed_from_u64(213);
        let mut scan = indexed.clone();
        for bound in [0, 1, 4, 30, 256] {
            policy.maximum_candidates_per_slot = bound;
            for target in [None, Some(units), Some(*b"~~")] {
                for avoid in [&families[..0], &families[..2], &families[..]] {
                    let expected = bank
                        .items
                        .values()
                        .take(bound)
                        .enumerate()
                        .map(|(i, entry)| (scan.next_u64(), i, entry))
                        .filter(|(_, _, entry)| {
                            entry.metadata.role == Role::Practice
                                && !avoid.contains(&entry.metadata.family)
                                && target.is_none_or(|p| {
                                    entry.decoded.as_bytes().windows(2).any(|w| w == p)
                                })
                        })
                        .min_by_key(|(ticket, index, _)| (*ticket, *index))
                        .map(|(_, _, entry)| entry.metadata);
                    let actual = bank.practice(target.map(pair), avoid, &policy, &mut indexed)?;
                    assert_eq!(actual, expected);
                    assert_eq!(indexed.clone().next_u64(), scan.clone().next_u64());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn checks_use_the_same_context_bands_and_an_unretired_item_on_a_later_day() -> TestResult {
    let bank = Bank::shipped(Language::Rust)?;
    let units = *b"::";
    let today = UtcDay::from_days_since_epoch(51)?;
    let mut seen = BTreeSet::new();
    for entry in bank.entries().filter(|m| m.role == Role::Baseline) {
        let target = Match {
            pair: pair(units),
            context: entry.context,
            bands: entry.bands,
        };
        let reserved = |stage, retired: &BTreeSet<_>| {
            bank.check_candidates(target, stage, today, retired)
                .collect::<Vec<_>>()
        };
        assert!(reserved(CheckStage::Practice, &seen).is_empty());
        assert!(reserved(CheckStage::FollowUp(51), &seen).is_empty());
        for (stage, role) in [
            (CheckStage::Baseline, Role::Baseline),
            (CheckStage::FollowUp(50), Role::FollowUp),
        ] {
            let expected: Vec<_> = bank
                .items
                .values()
                .filter(|item| {
                    let m = item.metadata;
                    m.role == role
                        && m.context == entry.context
                        && m.bands == entry.bands
                        && !seen.contains(&m.id)
                        && item.decoded.as_bytes().windows(2).any(|w| w == units)
                })
                .map(|item| item.metadata)
                .collect();
            assert_eq!(reserved(stage, &seen), expected);
            seen.extend(expected.iter().map(|m| m.id));
            assert!(reserved(stage, &seen).is_empty());
        }
    }
    assert!(seen.len() >= 40);
    Ok(())
}
