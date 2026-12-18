#![cfg(test)]
//! #113: policy, directed identity and matched distribution adapter.

use cadence_core::chunks::ObservationChunk;
use cadence_core::chunks::word_pairs::{Exclusion, Outcome, Role, ServedWord, WordPair, WordPairs};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::Track;
use cadence_core::word_window::{OrdinaryContext, WordContext, WordSample};
use cadence_core::{Layout, Micros, SessionId, TextUnitIndex, TrainingChar, WordId};
use cadence_trainer::coaching::{Reason, measurement, recommend};
use cadence_trainer::policy::parse_policy;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const POLICY: &[u8] = include_bytes!("../../../policies/trainer-v5.toml");

fn add(
    context: &mut OrdinaryContext,
    session: u64,
    direction: [char; 2],
    outcomes: &[Outcome],
) -> TestResult {
    let learning = SessionLearning::new(PlanRecord {
        seed: 7,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    let mut pairs = WordPairs::new(Micros::from_us(1_500_000))?;
    let [a, b] = direction;
    let id = WordId::new(u64::from(a))?;
    for (start, &outcome) in (0_u32..).step_by(3).zip(outcomes) {
        let last = TextUnitIndex::new(start.checked_add(1).ok_or("last")?)?;
        pairs.push(WordPair {
            position: last,
            target: [
                TrainingChar::new(a, Layout::Us)?,
                TrainingChar::new(b, Layout::Us)?,
            ],
            word: ServedWord {
                id,
                start: TextUnitIndex::new(start)?,
                last,
            },
            role: Role::Ordinary,
            outcome,
        })?;
    }
    let chunk = ObservationChunk::between(id.get(), Track::Words, &learning, &learning)?
        .with_word_pairs(pairs)?;
    for sample in WordSample::in_chunk(SessionId::new(session)?, &chunk)? {
        context.append(sample)?;
    }
    Ok(())
}

#[test]
fn real_policy_and_independent_clean_support_control_a_timing_recommendation() -> TestResult {
    let mut policy = parse_policy(POLICY)?;
    let rules = measurement(&policy);
    assert_eq!(
        (
            rules.minimum.count,
            rules.minimum.sessions,
            rules.error_bp,
            rules.gap_bp
        ),
        (20, 2, 300, 2500)
    );
    let mut context = OrdinaryContext::default();
    let slow = Outcome::Timed(Micros::from_us(125_000));
    let fast = Outcome::Timed(Micros::from_us(100_000));
    let at = WordContext::ShortStart;
    add(&mut context, 1, ['o', 'n'], &[slow; 20])?;
    add(&mut context, 1, ['n', 'o'], &[fast; 20])?;
    assert_eq!(recommend(&policy, [(&at, &context)])?, None);
    add(
        &mut context,
        2,
        ['o', 'n'],
        &[Outcome::Excluded(Exclusion::Edit)],
    )?;
    add(&mut context, 2, ['n', 'o'], &[fast])?;
    assert_eq!(recommend(&policy, [(&at, &context)])?, None);
    add(&mut context, 3, ['o', 'n'], &[slow])?;
    let pick = recommend(&policy, [(&at, &context)])?.ok_or("expected timing signal")?;
    assert_eq!(pick.reason, Reason::Timing);
    assert_eq!(pick.comparison.target.map(TrainingChar::get), ['o', 'n']);
    assert_eq!(pick.comparison.observed.attempts, 22);
    assert_eq!(pick.comparison.observed.timed, 21);
    assert_eq!(pick.comparison.observed.timed_sessions, 2);
    assert_eq!(pick.comparison.peers.timed, 21);
    policy.statistics.minimum_sessions_for_confident_label = 3;
    assert_eq!(recommend(&policy, [(&at, &context)])?, None);
    Ok(())
}

#[test]
fn exact_error_excess_does_not_need_clean_gaps_and_ties_ignore_iteration_order() -> TestResult {
    let policy = parse_policy(POLICY)?;
    let mut group = OrdinaryContext::default();
    let tied = Outcome::Excluded(Exclusion::Tie);
    let mut errors = [tied; 50];
    errors[..3].fill(Outcome::Excluded(Exclusion::Miss));
    for (session, outcomes) in [(1, errors), (2, [tied; 50])] {
        add(&mut group, session, ['i', 'n'], &outcomes)?;
        add(&mut group, session, ['n', 'i'], &[tied; 50])?;
    }
    let earlier = WordContext::ShortStart;
    let later = WordContext::ShortEnd;
    let rows = [(&later, &group), (&earlier, &group)];
    let pick = recommend(&policy, rows)?.ok_or("expected accuracy signal")?;
    assert_eq!(Some(pick), recommend(&policy, rows.into_iter().rev())?);
    assert_eq!(pick.context, earlier);
    assert_eq!(pick.reason, Reason::Accuracy);
    assert_eq!(pick.comparison.observed.misses, 3);
    assert_eq!(pick.comparison.observed.gaps, None);
    Ok(())
}
