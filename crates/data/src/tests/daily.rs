//! Daily practice after full-keypad sessions (#109).

use super::{TestResult, checkpoint, chunked};
use crate::ProgressStore;
use cadence_core::comparison::{Keypad, PracticeBasis};
use cadence_core::learning::{
    KeyLane, PaceMove, PaceRecord, PlanRecord, PlannerMode, ProbeReason, ProbeRecord,
    SessionLearning, Skill, SkillKey, SkillTally, WordTally,
};
use cadence_core::progress::{Checkpoint, ContentClass, ProgressStatus, Track};
use cadence_core::{Layout, PassageId, TrainingChar, WordId};

#[test]
fn targets_and_samples_use_the_same_partition_but_exposure_is_permanent() -> TestResult {
    let dir = tempfile::tempdir()?;
    let letter = SkillKey {
        lane: KeyLane::Main,
        skill: Skill::Unit(TrainingChar::new('t', Layout::Us)?),
    };
    let keypad = SkillKey {
        lane: KeyLane::Numpad,
        skill: Skill::Unit(TrainingChar::new('2', Layout::Us)?),
    };
    let star = SkillKey {
        lane: KeyLane::Numpad,
        skill: Skill::Unit(TrainingChar::new('*', Layout::Us)?),
    };
    let word = WordId::new(42)?;
    for (id, layout, class, target) in [
        (1, Layout::Us, ContentClass::Operators, 150),
        (2, Layout::Us, ContentClass::Standard, 200),
        (3, Layout::Uk, ContentClass::Operators, 250),
        (4, Layout::Us, ContentClass::Code, 300),
        (5, Layout::Us, ContentClass::Imported, 350),
        (6, Layout::Us, ContentClass::Operators, 400),
    ] {
        let mut store = ProgressStore::open_in(dir.path())?;
        let mut base = checkpoint(id, 1, ProgressStatus::Completed)?;
        base.progress.layout = Some(layout);
        base.progress.content_class = class;
        base.progress.tracks[0].track = Track::Numpad;
        if matches!(class, ContentClass::Imported | ContentClass::Code) {
            base.progress.pack_digest = Some("ab".repeat(32));
        }
        let mut evidence = SessionLearning::new(PlanRecord {
            seed: id,
            mode: PlannerMode::ColdStart,
            focus: vec![],
        });
        for key in [letter, keypad, star] {
            if key != star || class == ContentClass::Operators {
                evidence.skills.insert(
                    key,
                    SkillTally {
                        attempts: 20,
                        errors: 5,
                        timed: 0,
                        timed_micros: 0,
                    },
                );
            }
        }
        evidence.words.insert(
            word,
            WordTally {
                attempts: 1,
                errors: 1,
            },
        );
        for track in [Track::Numpad, Track::Words, Track::NumberRow, Track::Prose] {
            evidence.pace.push(PaceRecord {
                track,
                target_cpm: Some(target),
                moved: PaceMove::Steady,
            });
        }
        evidence.probe = Some(ProbeRecord {
            passage: PassageId::new(id)?,
            strata: 3,
            comparable: id == 3,
            reason: if id == 3 {
                ProbeReason::Comparable
            } else {
                ProbeReason::Paused
            },
        });
        let saved = Checkpoint::new(
            base.key.session,
            base.key.sequence,
            base.progress,
            chunked(&[evidence])?,
        )?;
        store.apply_checkpoint(&saved)?;
        store.apply_checkpoint(&saved)?;
        if id == 6 {
            store.mark_synthetic(base.key.session)?;
        }
    }
    let store = ProgressStore::open_in(dir.path())?;
    for (mode, expected) in [(Keypad::Full, 150), (Keypad::Plain, 200)] {
        let basis = PracticeBasis {
            layout: Some(Layout::Us),
            keypad: mode,
        };
        let startup = store.bootstrap_for(60, basis)?;
        let sessions = &startup.learner.sessions;
        assert_eq!(sessions.len(), 3);
        for entry in sessions {
            assert!(entry.learning.skills.contains_key(&letter));
            assert_eq!(entry.learning.words[&word].errors, 1);
            let matched = (entry.session.get(), mode);
            assert_eq!(
                entry.learning.skills.contains_key(&keypad),
                matches!(matched, (1, Keypad::Full) | (2, Keypad::Plain))
            );
            assert_eq!(
                entry.learning.skills.contains_key(&star),
                matched == (1, Keypad::Full)
            );
        }
        assert_eq!(startup.pace_recent.len(), 1);
        assert_eq!(startup.pace_targets.len(), 4);
        assert!(startup.pace_targets.contains(&(Track::Numpad, expected)));
        for track in [Track::Words, Track::Prose, Track::NumberRow] {
            assert!(startup.pace_targets.contains(&(track, 200)));
        }
        assert_eq!(
            startup.probes.shown,
            [PassageId::new(1)?, PassageId::new(2)?, PassageId::new(3)?].into()
        );
        assert_eq!(startup.history.comparable_probes, 0);
        assert_eq!(startup.probes.last_comparable_strata, None);
    }
    Ok(())
}
