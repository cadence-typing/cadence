#![cfg(test)]
//! Boundaries for the shared transition decisions (#111).

use cadence_kernel::evidence::{Interval, Mark};
use cadence_kernel::first::Slot;
use cadence_kernel::transition::{
    Anchor, Checks, Excess, Insertion, Observation, Origin, Policy, Sample, Scope, Signal, Support,
    Target, Verdict, eligible, observe, prefer, signal, verdict,
};

const FLOOR: Support = Support {
    count: 20,
    sessions: 2,
};
const POLICY: Policy = Policy {
    minimum: FLOOR,
    error_bp: 300,
    gap_bp: 2500,
};
const CHECKS: Checks = Checks {
    matched: true,
    disjoint: true,
    drill_day: 30,
    follow_up_day: 31,
};

fn sample(n: u32, misses: u32, gap: u64) -> Sample {
    Sample {
        attempts: Support {
            count: n,
            sessions: 2,
        },
        misses,
        clean: Support {
            count: n - misses,
            sessions: 2,
        },
        median_us: Some(gap),
    }
}

#[test]
fn a_repair_is_neither_a_new_opportunity_nor_a_clean_anchor() {
    let key = Insertion {
        previous: Slot::Correct,
        prior: Slot::Open,
        matched: true,
        position: 1,
        active_us: 200,
        segment: 1,
    };
    let mark = Anchor::First(Mark {
        present: true,
        position: 0,
        active_us: 100,
        segment: 1,
    });
    let gap = Observation::Gap;
    assert_eq!(observe(key, mark, 100), gap(Interval::Timed(100)));
    assert_eq!(observe(key, mark, 99), gap(Interval::AboveCeiling));
    assert_eq!(
        observe(
            Insertion {
                active_us: 100,
                ..key
            },
            mark,
            100
        ),
        gap(Interval::Unresolved)
    );
    assert_eq!(
        observe(
            Insertion {
                active_us: 99,
                ..key
            },
            mark,
            100
        ),
        gap(Interval::Backward)
    );
    assert_eq!(
        observe(Insertion { segment: 2, ..key }, mark, 100),
        gap(Interval::CrossesPause)
    );
    assert_eq!(
        observe(Insertion { position: 2, ..key }, mark, 100),
        gap(Interval::NotAdjacent)
    );
    assert_eq!(observe(key, Anchor::Edited, 100), Observation::Edited);
    assert_eq!(observe(key, Anchor::Break, 100), Observation::Break);
    assert_eq!(
        observe(
            Insertion {
                matched: false,
                ..key
            },
            mark,
            100
        ),
        Observation::Miss
    );
    assert_eq!(
        observe(
            Insertion {
                previous: Slot::Incorrect,
                ..key
            },
            Anchor::Edited,
            100
        ),
        Observation::Miss
    );
    for prior in [Slot::Correct, Slot::Incorrect] {
        assert_eq!(
            observe(Insertion { prior, ..key }, mark, 100),
            Observation::Ignore
        );
    }
}

#[test]
fn no_synthetic_interrupted_or_mismatched_history() {
    let s = Scope {
        layout: 1,
        lane: 2,
        track: 3,
        content: 4,
        policy: 5,
        role: 6,
        context: 7,
    };
    assert!(eligible(Origin::Complete, s, s));
    for source in [Origin::Interrupted, Origin::Synthetic, Origin::Outside] {
        assert!(!eligible(source, s, s));
    }
    for other in [
        Scope { layout: 2, ..s },
        Scope { lane: 3, ..s },
        Scope { track: 4, ..s },
        Scope { content: 5, ..s },
        Scope { policy: 6, ..s },
        Scope { role: 7, ..s },
        Scope { context: 8, ..s },
    ] {
        assert!(!eligible(Origin::Complete, s, other));
    }
}

#[test]
fn timing_requires_its_own_count_and_sessions_on_both_sides() {
    let peer = sample(20, 0, 400);
    let slow = sample(20, 0, 500);
    assert!(matches!(signal(slow, peer, POLICY), Signal::Timing(_)));
    assert_eq!(signal(sample(20, 0, 499), peer, POLICY), Signal::None);
    for sparse in [
        sample(19, 0, 500),
        Sample {
            clean: Support {
                count: 3,
                sessions: 2,
            },
            ..slow
        },
        Sample {
            clean: Support {
                count: 20,
                sessions: 1,
            },
            attempts: Support {
                count: 21,
                sessions: 2,
            },
            ..slow
        },
    ] {
        assert_eq!(signal(sparse, peer, POLICY), Signal::None);
        assert_eq!(
            signal(
                slow,
                Sample {
                    median_us: Some(100),
                    ..sparse
                },
                POLICY
            ),
            Signal::None
        );
    }
    let sparse = Sample {
        clean: Support {
            count: 3,
            sessions: 1,
        },
        ..sample(20, 1, 500)
    };
    assert!(matches!(signal(sparse, peer, POLICY), Signal::Error(_)));
    assert_eq!(
        signal(
            Sample {
                attempts: Support {
                    count: 20,
                    sessions: 1
                },
                ..sparse
            },
            peer,
            POLICY
        ),
        Signal::None
    );
    let empty = Support {
        count: 0,
        sessions: 0,
    };
    assert_eq!(
        signal(
            slow,
            Sample {
                attempts: empty,
                misses: 0,
                clean: empty,
                median_us: None
            },
            POLICY
        ),
        Signal::None
    );
}

#[test]
fn exact_thresholds_not_rounded_display_values() {
    let peer = sample(100, 2, 400);
    assert!(matches!(
        signal(sample(100, 5, 500), peer, POLICY),
        Signal::Error(_)
    ));
    assert_eq!(signal(sample(101, 5, 400), peer, POLICY), Signal::None);
    let max = u32::MAX;
    let many = sample(max, max - 2, u64::MAX);
    let baseline = sample(max, 0, 1);
    assert_eq!(
        signal(many, baseline, POLICY),
        Signal::Error(Excess {
            difference: u64::from(max - 2) * u64::from(max),
            base: u64::from(max) * u64::from(max)
        })
    );
    assert!(matches!(
        signal(sample(max, 0, u64::MAX), baseline, POLICY),
        Signal::Timing(_)
    ));
    for invalid in [
        Sample {
            misses: 1,
            ..baseline
        },
        Sample {
            median_us: Some(0),
            ..baseline
        },
        Sample {
            median_us: None,
            ..baseline
        },
        Sample {
            clean: Support {
                sessions: 3,
                ..baseline.clean
            },
            ..baseline
        },
    ] {
        assert_eq!(signal(invalid, peer, POLICY), Signal::Invalid);
        assert_eq!(verdict(peer, invalid, CHECKS, FLOOR), Verdict::Invalid);
    }
}

#[test]
fn error_then_fraction_then_direction_and_context() {
    let pair = |a: char, b: char| Target {
        first: a.into(),
        second: b.into(),
        context: 1,
    };
    let err = Signal::Error(Excess {
        difference: 1,
        base: 20,
    });
    let equal = Signal::Error(Excess {
        difference: 2,
        base: 40,
    });
    let more = Signal::Error(Excess {
        difference: 2,
        base: 39,
    });
    let slow = Signal::Timing(Excess {
        difference: 9,
        base: 1,
    });
    let ab = pair('a', 'b');
    let ba = pair('b', 'a');
    assert!(prefer(err, ba, slow, ab));
    assert!(prefer(more, ba, err, ab));
    assert!(prefer(err, ab, equal, ba));
    assert!(!prefer(err, ba, equal, ab));
    assert!(prefer(err, pair(':', ':'), equal, pair(':', '=')));
    assert!(prefer(err, ab, equal, Target { context: 2, ..ab }));
    assert!(!prefer(err, ab, equal, ab));
}

#[test]
fn faster_requires_disjoint_later_checks_without_an_accuracy_drop() {
    let old = sample(30, 1, 400);
    let fast = sample(30, 1, 300);
    for invalid in [
        Checks {
            matched: false,
            ..CHECKS
        },
        Checks {
            disjoint: false,
            ..CHECKS
        },
        Checks {
            follow_up_day: 30,
            ..CHECKS
        },
        Checks {
            follow_up_day: 29,
            ..CHECKS
        },
    ] {
        assert_eq!(verdict(old, fast, invalid, FLOOR), Verdict::Unavailable);
    }
    let check = |new| verdict(old, new, CHECKS, FLOOR);
    let compared = |fewer_errors, faster| Verdict::Compared {
        fewer_errors,
        faster,
    };
    assert_eq!(check(fast), compared(false, Some(true)));
    assert_eq!(check(old), compared(false, Some(false)));
    assert_eq!(check(sample(29, 1, 300)), compared(false, Some(false)));
    assert_eq!(check(sample(60, 2, 300)), compared(false, Some(true)));
    assert_eq!(check(sample(20, 1, 300)), compared(false, None));
    assert_eq!(check(sample(19, 0, 300)), Verdict::Unavailable);
    assert_eq!(check(sample(20, 0, 450)), compared(true, Some(false)));
}
