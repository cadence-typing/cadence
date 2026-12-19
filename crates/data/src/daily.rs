//! Project live sessions onto the next daily plan without altering stored
//! observations or the all-content recaps used for display (#109).

use cadence_core::Layout;
use cadence_core::comparison::PracticeBasis;
use cadence_core::learning::{
    HistoricSession, KeyLane, LearnerHistory, PaceTargets, ProbeHistory, Skill, SkillKey,
};
use cadence_core::progress::{
    ContentClass, HistorySummary, ProgressStatus, RECENT_SESSION_CAPACITY, SaveKey, SessionRecap,
    Track,
};

use crate::{StoreError, store::StoredSession};

fn daily(session: &&StoredSession) -> bool {
    matches!(
        session.checkpoint.progress.content_class,
        ContentClass::Standard | ContentClass::Operators
    )
}

/// The rotation follows commit identity, not local calendar order. Input
/// has already been filtered for live provenance. The end of a completed
/// daily session implies its programming phase reached its deadline. A
/// phase with no actual first attempt is not evidence of a language turn.
pub(crate) fn prior_language(sessions: &[StoredSession]) -> Option<cadence_core::code::Language> {
    use cadence_core::code::{Mode, Origin, Partition, advance};
    sessions
        .iter()
        .filter(daily)
        .filter_map(|session| {
            let checkpoint = &session.checkpoint;
            let progress = &checkpoint.progress;
            let origin = match progress.status {
                ProgressStatus::Completed => Origin::Complete,
                ProgressStatus::Running | ProgressStatus::Abandoned => Origin::Interrupted,
            };
            let completed = progress
                .tracks
                .iter()
                .find_map(|row| match row.track.partition() {
                    Partition::Code(language) if row.first_attempted > 0 => Some(language),
                    Partition::Code(_) | Partition::Ordinary => None,
                });
            advance(None, Mode::Daily, origin, completed)
                .map(|language| (checkpoint.key.session.get(), language))
        })
        .max_by_key(|(session, _)| *session)
        .map(|(_, language)| language)
}

/// A letter or letter-pair skill on the main lane: the same keys on every
/// layout (#77).
fn letters_only(key: SkillKey) -> bool {
    let letter =
        |unit: cadence_core::TrainingChar| unit.get().is_ascii_lowercase() || unit.get() == '\'';
    key.lane == KeyLane::Main
        && match key.skill {
            Skill::Unit(unit) => letter(unit),
            Skill::Bigram(first, second) => letter(first) && letter(second),
        }
}

pub(crate) fn learner(
    sessions: &[StoredSession],
    adopter: Option<Layout>,
    basis: PracticeBasis,
    window: usize,
) -> (LearnerHistory, Vec<SaveKey>) {
    let (mut recent, mut keys): (Vec<_>, Vec<_>) = sessions
        .iter()
        .rev()
        .filter(daily)
        .filter_map(|session| {
            let checkpoint = &session.checkpoint;
            let progress = &checkpoint.progress;
            let layout = progress.layout.or(adopter);
            let mut learning = session.learning.clone()?;
            if !basis.matches(layout, progress.content_class, Track::Words) {
                learning.skills.retain(|key, _| letters_only(*key));
            } else if !basis.matches(layout, progress.content_class, Track::Numpad) {
                learning.skills.retain(|key, _| key.lane != KeyLane::Numpad);
            }
            Some((
                HistoricSession {
                    session: checkpoint.key.session,
                    day: progress.day,
                    learning,
                },
                checkpoint.key,
            ))
        })
        .take(window)
        .unzip();
    recent.reverse();
    keys.reverse();
    (LearnerHistory { sessions: recent }, keys)
}

/// Separate from the display window so even a long run of packs cannot
/// displace daily blocks. The trainer compares each track independently.
pub(crate) fn pace_recent(
    sessions: &[StoredSession],
    adopter: Option<Layout>,
    basis: PracticeBasis,
) -> Vec<SessionRecap> {
    sessions
        .iter()
        .rev()
        .filter(daily)
        .filter_map(|session| {
            let progress = &session.checkpoint.progress;
            let layout = progress.layout.or(adopter);
            let tracks: Vec<_> = progress
                .tracks
                .iter()
                .filter(|t| {
                    t.first_attempted > 0 && basis.matches(layout, progress.content_class, t.track)
                })
                .cloned()
                .collect();
            if tracks.is_empty() {
                return None;
            }
            Some(SessionRecap {
                day: progress.day,
                completed: progress.status == ProgressStatus::Completed,
                tracks,
                layout,
                content_class: progress.content_class,
            })
        })
        .take(RECENT_SESSION_CAPACITY)
        .collect()
}

pub(crate) fn targets_and_probes(
    sessions: &[StoredSession],
    adopter: Option<Layout>,
    basis: PracticeBasis,
    history: &mut HistorySummary,
) -> Result<(PaceTargets, ProbeHistory), StoreError> {
    let mut probes = ProbeHistory::default();
    let mut targets: PaceTargets = Vec::new();
    for session in sessions.iter().filter(daily) {
        let progress = &session.checkpoint.progress;
        let layout = progress.layout.or(adopter);
        for record in session.learning.iter().flat_map(|l| l.pace.iter()) {
            if let Some(cpm) = record.target_cpm
                && basis.matches(layout, progress.content_class, record.track)
            {
                targets.retain(|(track, _)| *track != record.track);
                targets.push((record.track, cpm));
            }
        }
        let probe = session.learning.as_ref().and_then(|l| l.probe);
        // Exposure is permanent even across layouts and invalid results.
        if let Some(record) = probe {
            probes.shown.insert(record.passage);
        }
        if !basis.matches(layout, progress.content_class, Track::Prose) {
            continue;
        }
        if let Some(record) = probe {
            if record.comparable {
                probes.last_comparable_strata = Some(record.strata);
                history.comparable_probes =
                    history
                        .comparable_probes
                        .checked_add(1)
                        .ok_or(StoreError::IntegerRange {
                            field: "comparable probes",
                        })?;
                history.last_comparable_probe = progress
                    .tracks
                    .iter()
                    .find(|t| t.track == Track::Benchmark)
                    .cloned();
            }
            probes.completed_with_prose_since = 0;
        } else if progress.status == ProgressStatus::Completed
            && progress
                .tracks
                .iter()
                .any(|t| t.track == Track::Prose && t.first_attempted > 0)
        {
            probes.completed_with_prose_since = probes
                .completed_with_prose_since
                .checked_add(1)
                .ok_or(StoreError::IntegerRange {
                    field: "prose sessions",
                })?;
        }
    }
    Ok((targets, probes))
}
