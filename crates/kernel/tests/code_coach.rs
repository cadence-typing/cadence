#![cfg(test)]
//! The code planner's local decisions. No SQLite or timing assumptions.

use cadence_kernel::code_coach::{
    Action, Allocation, Candidate, CheckStage, Cohort, Draw, Event, Owner, Pair, Role,
    allocation_step, check_slot, choose, compatible, contains_pair,
};
use cadence_kernel::transition::{Origin, Scope};

#[test]
fn distinct_languages_modes_and_digests_never_pool() {
    let required = Cohort {
        scope: Scope {
            layout: 1,
            lane: 2,
            track: 3,
            content: 4,
            policy: 5,
            role: 6,
            context: 7,
        },
        language: 1,
        mode: 2,
        pack: 3,
        bank: 4,
    };
    assert!(compatible(Origin::Complete, required, required));
    assert!(!compatible(Origin::Synthetic, required, required));
    for sample in [
        Cohort {
            language: 2,
            ..required
        },
        Cohort {
            mode: 3,
            ..required
        },
        Cohort {
            pack: 4,
            ..required
        },
        Cohort {
            bank: 5,
            ..required
        },
    ] {
        assert!(!compatible(Origin::Complete, sample, required));
    }
}

#[test]
fn ordered_pairs_keep_overlaps_and_cannot_read_off_the_end() {
    for units in [
        b"".as_slice(),
        b":",
        b":::",
        b"-> => >-",
        b"a\n$(x)",
        b"&&||",
    ] {
        for [first, second] in [*b"::", *b"->", *b"=>", *b">-", *b"$(", *b"\n$", *b"&&"] {
            let pair = Pair { first, second };
            for offset in 0..=units.len() {
                assert_eq!(
                    contains_pair(units, offset, pair),
                    units.windows(2).nth(offset) == Some([first, second].as_slice())
                );
            }
            assert!(!contains_pair(units, usize::MAX, pair));
        }
    }
}

#[test]
fn no_reserved_or_out_of_prefix_draw_even_when_the_ticket_is_best() {
    let a = Candidate {
        draw: Draw {
            index: 1,
            ticket: 2,
        },
        role: Role::Practice,
        matched: true,
        repeated: false,
    };
    let b = Candidate {
        draw: Draw {
            index: 0,
            ticket: 2,
        },
        ..a
    };
    let c = Candidate {
        draw: Draw {
            index: 2,
            ticket: 0,
        },
        ..a
    };
    assert_eq!(choose(None, b, 0), None);
    for denied in [
        c,
        Candidate {
            role: Role::Baseline,
            ..b
        },
        Candidate {
            role: Role::FollowUp,
            ..b
        },
        Candidate {
            matched: false,
            ..b
        },
        Candidate {
            repeated: true,
            ..b
        },
    ] {
        assert_eq!(choose(None, denied, 2), None);
        assert_eq!(choose(Some(a.draw), denied, 2), Some(a.draw));
    }
    for order in [[a, b, c], [c, b, a]] {
        let fold = |bound| {
            order
                .into_iter()
                .fold(None, |best, item| choose(best, item, bound))
        };
        assert_eq!(fold(2), Some(b.draw));
        assert_eq!(fold(3), Some(c.draw));
    }
}

#[test]
fn no_same_day_or_retired_follow_up() {
    let stage = CheckStage::FollowUp(4);
    assert!(check_slot(stage, Role::FollowUp, 5, true, false));
    for day in [3, 4] {
        assert!(!check_slot(stage, Role::FollowUp, day, true, false));
    }
    for role in [Role::Practice, Role::Baseline] {
        assert!(!check_slot(stage, role, 5, true, false));
    }
    assert!(!check_slot(stage, Role::FollowUp, 5, false, false));
    assert!(!check_slot(stage, Role::FollowUp, 5, true, true));
    assert!(!check_slot(
        CheckStage::Baseline,
        Role::FollowUp,
        5,
        true,
        false
    ));
    assert!(check_slot(
        CheckStage::Baseline,
        Role::Baseline,
        5,
        true,
        false
    ));
}

#[test]
fn only_one_matching_commit_can_reveal() {
    let id = Owner {
        profile: 1,
        bank: 2,
        item: 3,
        session: 4,
        check: 5,
        generation: 6,
    };
    let waiting = Allocation::Waiting(id);
    let request = Event::Request(id);
    let reveal = Event::Committed(id);
    assert_eq!(
        allocation_step(Allocation::New, reveal),
        (Allocation::New, Action::None)
    );
    assert_eq!(
        allocation_step(Allocation::New, request),
        (waiting, Action::Retire(id))
    );
    assert_eq!(
        allocation_step(waiting, request),
        (waiting, Action::Retire(id))
    );
    for foreign in [
        Owner { profile: 0, ..id },
        Owner { bank: 0, ..id },
        Owner { item: 0, ..id },
        Owner { session: 0, ..id },
        Owner { check: 0, ..id },
        Owner {
            generation: 0,
            ..id
        },
    ] {
        for event in [
            Event::Request(foreign),
            Event::Committed(foreign),
            Event::Refused(foreign),
        ] {
            assert_eq!(allocation_step(waiting, event), (waiting, Action::None));
        }
    }
    for (event, action) in [
        (Event::Abort, Action::None),
        (Event::Refused(id), Action::Unavailable),
        (reveal, Action::Reveal(id)),
    ] {
        let (closed, outcome) = allocation_step(waiting, event);
        assert_eq!((closed, outcome), (Allocation::Closed, action));
        assert_eq!(
            allocation_step(closed, reveal),
            (Allocation::Closed, Action::None)
        );
        assert_eq!(
            allocation_step(closed, request),
            (Allocation::Closed, Action::None)
        );
    }
}
