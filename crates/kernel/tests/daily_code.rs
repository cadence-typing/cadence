#![cfg(test)]
//! Daily programming v1 with the real phase allocator (#124).

use cadence_kernel::daily_code::{
    Language, Mode, Partition, Phase, Setting, advance, contributes, language, schedule,
};
use cadence_kernel::plan::{Allocation, allocate};
use cadence_kernel::transition::Origin;

#[test]
fn one_daily_slice_within_every_supported_budget() {
    for lang in [Language::Rust, Language::Shell] {
        for keypad in [false, true] {
            let plan = schedule(Mode::Daily, Some(lang), keypad).expect("opted in");
            let phases: Vec<_> = plan.into_iter().flatten().collect();
            let minimums: Vec<_> = phases.iter().map(|p| p.minimum).collect();
            let weights: Vec<_> = phases.iter().map(|p| p.weight).collect();
            let mut seconds = vec![0; phases.len()];
            let mut remainders = vec![0; phases.len()];
            let mut order = vec![Phase::WarmUp, Phase::Words, Phase::NumberRow];
            if keypad {
                order.push(Phase::Keypad);
            }
            order.extend([Phase::Code(lang), Phase::Prose, Phase::Review]);
            assert_eq!(phases.iter().map(|p| p.phase).collect::<Vec<_>>(), order);
            for budget in 300..=1800 {
                assert_eq!(
                    allocate(budget, &minimums, &weights, &mut seconds, &mut remainders),
                    Allocation::Done
                );
                assert_eq!(seconds.iter().sum::<u64>(), budget);
                assert!(seconds.iter().zip(&minimums).all(|(s, m)| s >= m));
                if budget == 900 && keypad {
                    assert_eq!(seconds, [60, 240, 120, 120, 120, 180, 60]);
                }
            }
        }
    }
}

#[test]
fn daily_opt_in_never_replans_a_track_or_pack() {
    for mode in [Mode::Daily, Mode::Track, Mode::Pack] {
        assert!(schedule(mode, None, true).is_none());
    }
    for mode in [Mode::Track, Mode::Pack] {
        assert!(schedule(mode, Some(Language::Rust), false).is_none());
        assert!(schedule(mode, Some(Language::Shell), true).is_none());
    }
}

#[test]
fn only_a_real_completed_daily_phase_consumes_a_turn() {
    let rust = Some(Language::Rust);
    let shell = Some(Language::Shell);
    assert_eq!(language(Setting::Alternate, None), rust);
    let last = advance(None, Mode::Daily, Origin::Complete, rust);
    assert_eq!(language(Setting::Alternate, last), shell);
    assert_eq!(language(Setting::Alternate, shell), rust);
    assert_eq!(language(Setting::Fixed(Language::Rust), last), rust);
    assert_eq!(language(Setting::Off, last), None);
    for origin in [Origin::Interrupted, Origin::Synthetic, Origin::Outside] {
        assert_eq!(advance(last, Mode::Daily, origin, shell), last);
    }
    assert_eq!(advance(last, Mode::Daily, Origin::Complete, None), last);
    assert_eq!(advance(last, Mode::Pack, Origin::Complete, shell), last);
    assert_eq!(advance(last, Mode::Track, Origin::Complete, shell), last);
}

#[test]
fn no_cross_language_or_ordinary_pooling_in_either_direction() {
    let partitions = [
        Partition::Ordinary,
        Partition::Code(Language::Rust),
        Partition::Code(Language::Shell),
    ];
    for source in partitions {
        for report in partitions {
            assert_eq!(contributes(source, report), source == report);
        }
    }
}
