#![cfg(test)]
//! Boundaries for opt-in word coaching (#113).

use cadence_kernel::slots::SlotLane;
use cadence_kernel::transition::Support;
use cadence_kernel::word_coach::{
    Band, Check, Context, Exposure, Focus, Offer, Position, Stage, context, slot, stage,
};

#[test]
fn only_pairs_inside_words_have_context_and_start_wins() {
    assert_eq!(context(0, 0), None);
    assert_eq!(context(0, 4), None);
    assert_eq!(context(5, 4), None);
    for (second, last, band, position) in [
        (1, 1, Band::Short, Position::Start),
        (3, 3, Band::Short, Position::End),
        (1, 4, Band::Medium, Position::Start),
        (3, 7, Band::Medium, Position::Interior),
        (8, 8, Band::Long, Position::End),
        (u32::MAX, u32::MAX, Band::Long, Position::End),
    ] {
        assert_eq!(context(second, last), Some(Context { band, position }));
    }
}

#[test]
fn collect_before_teaching_and_wait_for_a_later_local_day() {
    let floor = Support {
        count: 20,
        sessions: 2,
    };
    let enough = Check {
        attempts: floor,
        clean: floor,
    };
    let errors_only = Check {
        attempts: Support {
            count: 21,
            sessions: 2,
        },
        clean: Support {
            count: 20,
            sessions: 1,
        },
    };
    let sparse = Check {
        attempts: Support {
            count: 19,
            sessions: 2,
        },
        clean: Support {
            count: 3,
            sessions: 1,
        },
    };
    assert_eq!(
        stage(Focus::Accuracy, sparse, enough, floor, None, 7),
        Stage::Baseline
    );
    assert_eq!(
        stage(Focus::Timing, errors_only, enough, floor, None, 7),
        Stage::Baseline
    );
    assert_eq!(
        stage(Focus::Accuracy, errors_only, sparse, floor, None, 7),
        Stage::Drill
    );
    for day in [i64::MIN, 6, 7] {
        assert_eq!(
            stage(Focus::Timing, enough, sparse, floor, Some(7), day),
            Stage::Wait
        );
    }
    assert_eq!(
        stage(Focus::Timing, enough, errors_only, floor, Some(7), 8),
        Stage::FollowUp
    );
    assert_eq!(
        stage(Focus::Accuracy, enough, errors_only, floor, Some(7), 8),
        Stage::Finished
    );
    assert_eq!(
        stage(
            Focus::Timing,
            enough,
            enough,
            floor,
            Some(i64::MAX),
            i64::MAX
        ),
        Stage::Wait
    );
}

#[test]
fn only_fresh_spaced_matched_targets_inside_existing_caps() {
    let offer = Offer {
        lane: SlotLane::Target,
        due: false,
        admissible: true,
        matched: true,
        exposure: Exposure::Fresh,
        adjacent: false,
        owned: 2,
        cap: 3,
    };
    assert!(!slot(Stage::Wait, offer));
    assert!(!slot(Stage::Finished, offer));
    for stage in [Stage::Baseline, Stage::Drill, Stage::FollowUp] {
        assert!(slot(stage, offer));
        for denied in [
            Offer {
                lane: SlotLane::Broad,
                ..offer
            },
            Offer {
                lane: SlotLane::Review,
                ..offer
            },
            Offer { due: true, ..offer },
            Offer {
                admissible: false,
                ..offer
            },
            Offer {
                matched: false,
                ..offer
            },
            Offer {
                exposure: Exposure::Checked,
                ..offer
            },
            Offer {
                exposure: Exposure::Drilled,
                ..offer
            },
            Offer {
                exposure: Exposure::Planned,
                ..offer
            },
            Offer {
                adjacent: true,
                ..offer
            },
            Offer { owned: 3, ..offer },
            Offer {
                owned: u32::MAX,
                cap: u32::MAX,
                ..offer
            },
        ] {
            assert!(!slot(stage, denied));
        }
    }
}
