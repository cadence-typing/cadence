//! One targeted lesson prepared off the key path. Reserved prompts remain
//! sealed and never enter the repeatable list, including on exhaustion.
use super::{Finding, measurement, recommend};
use crate::packs::bank::{Bank, CheckScope, Match, Proposal, SnippetId};
use crate::{ExerciseKind, PlanError, PlanRng, PlannedExercise, TrainerPolicy};
use cadence_core::UtcDay;
use cadence_core::chunks::code_pairs::Purpose;
use cadence_core::code::{CheckStage, Role};
use cadence_core::code_history::{Bands, Direction, History, Lesson};
use cadence_core::retirement::{Item, Run};
use cadence_core::word_window::{Stage, Support};
use rand::SeedableRng;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Authority is issued only by an opened live writer. Synthetic sessions
/// can rehearse repeatable material but never retire fresh checks.
pub enum Authority {
    /// No live run available, including a restored profile.
    Unavailable,
    /// Freshly advanced writer run and durable exclusions.
    Live(Run, BTreeSet<Item>),
}

/// Why this particular session has its current material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// No supported direction.
    Mixed,
    /// Deliberate examples interleaved with unrelated prompts.
    Drill,
    /// A live reserved set is available, subject to writer acknowledgements.
    Check,
    /// No later day, or final checks already collected.
    Review,
    /// No eligible set or no authority. Ordinary practice, never check credit.
    Unavailable,
}

/// A bounded, single-use agenda. Never clone a run or log sealed material.
pub struct Agenda {
    /// Effective measurement on entry.
    pub finding: Option<Finding>,
    /// Actual material kind, including fallback.
    pub activity: Activity,
    /// Repeatable list only. None keeps the prebuilt sample.
    pub repeatable: Option<Vec<PlannedExercise>>,
    /// One fresh run and a bounded queue of still-sealed proposals.
    pub checks: Option<(Run, VecDeque<Proposal>)>,
}

fn failure(error: impl ToString) -> PlanError {
    PlanError::Content(error.to_string())
}

/// Resolve one frozen lesson. No request is sent until programming begins.
///
/// # Errors
/// Any stale dependency, missing index entry or inconsistent distribution.
pub fn prepare(
    policy: &TrainerPolicy,
    history: &History,
    today: UtcDay,
    seed: u64,
    authority: Authority,
) -> Result<Agenda, PlanError> {
    let query = history.query();
    let bank = Bank::shipped(query.revision.language).map_err(failure)?;
    if &bank
        .query(policy, query.layout, query.mode)
        .map_err(failure)?
        != query
    {
        return Err(failure("stale programming catalog"));
    }
    let finding = recommend(policy, history, today).map_err(failure)?;
    let mut agenda = Agenda {
        finding,
        activity: Activity::Mixed,
        repeatable: None,
        checks: None,
    };
    let Some(found) = finding else {
        return Ok(agenda);
    };
    agenda.activity = Activity::Unavailable;
    if matches!(found.stage, Stage::Wait | Stage::Finished) {
        agenda.activity = Activity::Review;
        return Ok(agenda);
    }
    let mut contrast =
        crate::plan::programming::sample(policy, query.revision.language, query.layout, seed)?;
    let matches: BTreeSet<_> = bank
        .occurrences(found.direction.pair())
        .map(|p| p.id)
        .collect();
    contrast.retain_mut(|exercise| {
        let ExerciseKind::Programming(_, id, role) = &mut exercise.kind else {
            return false;
        };
        *role = Purpose::Contrast;
        !matches.contains(id)
    });
    if contrast.is_empty() {
        return Ok(agenda);
    }
    if found.stage == Stage::Drill {
        let list = drill(&bank, policy, found.direction, query.layout, seed, contrast)?;
        if !list.is_empty() {
            agenda.activity = Activity::Drill;
            agenda.repeatable = Some(list);
        }
        return Ok(agenda);
    }
    let Authority::Live(run, retired) = authority else {
        return Ok(agenda);
    };
    let unavailable = bank.exclusions(&retired);
    let empty = Lesson::default();
    let lesson = history.lesson(found.direction).unwrap_or(&empty);
    let stage = match found.stage {
        Stage::Baseline => CheckStage::Baseline,
        Stage::FollowUp => CheckStage::FollowUp(
            lesson
                .drill_day()
                .ok_or_else(|| failure("missing drill day"))?
                .days_since_epoch(),
        ),
        Stage::Drill | Stage::Wait | Stage::Finished => return Err(failure("non-check stage")),
    };
    let draw = CheckDraw {
        history,
        bank: &bank,
        unavailable: &unavailable,
        direction: found.direction,
        today,
        stage,
    };
    let proposals = draw.proposals(lesson, measurement(policy).minimum)?;
    if !proposals.is_empty() {
        agenda.activity = Activity::Check;
        agenda.checks = Some((run, proposals));
        agenda.repeatable = Some(contrast);
    }
    Ok(agenda)
}

fn drill(
    bank: &Bank,
    policy: &TrainerPolicy,
    direction: Direction,
    layout: cadence_core::Layout,
    seed: u64,
    contrast: Vec<PlannedExercise>,
) -> Result<Vec<PlannedExercise>, PlanError> {
    const DRILL_STREAM: u64 = u64::from_be_bytes(*b"drill-v1");
    let mut rng = PlanRng::seed_from_u64(seed ^ DRILL_STREAM);
    let mut families: Vec<_> = bank
        .entries()
        .filter(|e| e.context != direction.context)
        .map(|e| e.family)
        .collect();
    let mut list = Vec::new();
    for other in contrast {
        let Some(next) = bank
            .practice(
                Some(direction.pair()),
                &families,
                &policy.selection,
                &mut rng,
            )
            .map_err(failure)?
        else {
            break;
        };
        families.push(next.family);
        let mut exercise = bank.practice_exercise(next.id, layout).map_err(failure)?;
        exercise.kind =
            ExerciseKind::Programming(bank.revision(), next.id, Purpose::Drill(direction.pair()));
        list.push(exercise);
        list.push(other);
    }
    Ok(list)
}

struct CheckDraw<'a> {
    history: &'a History,
    bank: &'a Bank,
    unavailable: &'a BTreeSet<SnippetId>,
    direction: Direction,
    today: UtcDay,
    stage: CheckStage,
}
impl CheckDraw<'_> {
    fn inventory(&self, lesson: &Lesson) -> Result<BTreeMap<Bands, usize>, PlanError> {
        let before = lesson.baseline.bands().map_err(failure)?;
        let (mut stock, used) = match self.stage {
            CheckStage::FollowUp(_) => (before, lesson.follow_up.bands().map_err(failure)?),
            CheckStage::Baseline => {
                let mut stock = BTreeMap::new();
                for item in self.bank.entries().filter(|entry| {
                    entry.role == Role::FollowUp && !self.unavailable.contains(&entry.id)
                }) {
                    let entry = self
                        .history
                        .query()
                        .entries
                        .get(item.id.key())
                        .ok_or_else(|| failure("missing check entry"))?;
                    if entry.context == self.direction.context
                        && entry
                            .positions
                            .values()
                            .any(|units| *units == self.direction.units)
                    {
                        let count = stock.entry(item.bands).or_insert(0_usize);
                        *count = count
                            .checked_add(1)
                            .ok_or_else(|| failure("check stock overflow"))?;
                    }
                }
                (stock, before)
            }
            CheckStage::Practice => return Err(failure("practice is not a check")),
        };
        for (band, n) in used {
            let Some(left) = stock.get_mut(&band) else {
                return Ok(BTreeMap::new());
            };
            let Some(remaining) = left.checked_sub(n) else {
                return Ok(BTreeMap::new());
            };
            *left = remaining;
        }
        Ok(stock)
    }
    fn proposals(
        &self,
        lesson: &Lesson,
        minimum: Support,
    ) -> Result<VecDeque<Proposal>, PlanError> {
        let mut stock = self.inventory(lesson)?;
        let query = self.history.query();
        let sessions = std::num::NonZeroU32::new(minimum.sessions)
            .ok_or_else(|| failure("zero session floor"))?;
        let cap = usize::try_from(minimum.count.div_ceil(sessions.get())).map_err(failure)?;
        let mut proposals = VecDeque::new();
        for (bands, left) in &mut stock {
            if *left == 0 {
                continue;
            }
            let target = Match {
                pair: self.direction.pair(),
                context: self.direction.context,
                bands: *bands,
            };
            let scope = CheckScope {
                mode: query.mode,
                layout: query.layout,
                pack: query.revision.pack,
                policy: query.policy,
                target,
                stage: self.stage,
                today: self.today,
            };
            for item in self
                .bank
                .check_candidates(target, self.stage, self.today, self.unavailable)
                .take(*left)
            {
                if proposals.len() >= cap {
                    return Ok(proposals);
                }
                proposals.push_back(
                    self.bank
                        .propose(scope, item.id, self.unavailable)
                        .map_err(failure)?,
                );
            }
        }
        Ok(proposals)
    }
}
