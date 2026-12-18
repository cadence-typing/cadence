#![cfg(test)]
//! Resolve real catalog offsets, roles and bounded opportunities. No prompt
//! access or display grant is needed to construct synthetic codec fixtures.
use cadence_core::chunks::{
    ObservationChunk,
    code_pairs::{CodePairs, Purpose},
    word_pairs::{Exclusion, Outcome},
};
use cadence_core::code::{Language, Mode, Role};
use cadence_core::code_history::{Direction, History, Query};
use cadence_core::learning::{PlanRecord, PlannerMode, SessionLearning};
use cadence_core::progress::{ContentClass, ProgressStatus, SessionProgress, TrackProgress};
use cadence_core::retirement::Item;
use cadence_core::word_window::{Support, Verdict};
use cadence_core::{ContentDigest, Layout, Micros, SessionId};
use cadence_trainer::packs::bank::Bank;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const ARROW: Direction = Direction {
    units: *b"=>",
    context: "mapping",
};
const MISS: Outcome = Outcome::Excluded(Exclusion::Miss);
const CLEAN: Outcome = Outcome::Timed(Micros::from_us(150_000));
fn query() -> TestResult<Query> {
    let policy =
        cadence_trainer::parse_policy(include_bytes!("../../../policies/trainer-v5.toml"))?;
    Ok(Bank::shipped(Language::Rust)?.query(&policy, Layout::Us, Mode::Pack)?)
}
fn progress(query: &Query, day: i64) -> SessionProgress {
    let mut row = TrackProgress::empty(query.track());
    row.first_attempted = 50;
    SessionProgress {
        profile: "sample".into(),
        day,
        utc_offset_minutes: None,
        layout: Some(query.layout),
        content_class: ContentClass::Code,
        pack_digest: Some(query.revision.pack.to_hex()),
        policy_digest: query.policy.to_hex(),
        corpus_digest: "af".repeat(32),
        status: ProgressStatus::Completed,
        tracks: vec![row],
        active_micros: 0,
    }
}
fn ids(query: &Query, role: Role) -> Vec<&'static str> {
    query
        .entries
        .iter()
        .filter_map(|(&id, entry)| {
            (entry.role == role
                && entry.context == ARROW.context
                && entry.positions.values().any(|units| *units == ARROW.units))
            .then_some(id)
        })
        .collect()
}
fn chunk(
    query: &Query,
    id: &str,
    purpose: Purpose,
    outcome: Outcome,
    seq: u64,
) -> TestResult<ObservationChunk> {
    let entry = &query.entries[id];
    let length = usize::try_from(entry.last.get())?
        .checked_add(1)
        .ok_or("length")?;
    let mut pairs = CodePairs::new(
        Item::parse(id)?,
        query.revision,
        purpose,
        length,
        query.ceiling,
    )?;
    for index in 1..length {
        pairs.push(index, outcome)?;
    }
    let empty = SessionLearning::new(PlanRecord {
        seed: 1,
        mode: PlannerMode::ColdStart,
        focus: vec![],
    });
    Ok(ObservationChunk::between(seq, query.track(), &empty, &empty)?.with_code_pairs(pairs)?)
}
fn change(digest: ContentDigest) -> ContentDigest {
    let mut bytes = *digest.as_bytes();
    *bytes.last_mut().expect("full hash") ^= 1;
    ContentDigest::from_bytes(bytes)
}

#[test]
fn last_digest_byte_and_full_origin_must_match_before_lookup() -> TestResult {
    let q = query()?;
    let id = ids(&q, Role::Practice)[0];
    let original = chunk(&q, id, Purpose::Mixed, MISS, 1)?;
    let session = SessionId::new(1)?;
    let mut history = History::new(q.clone());
    for field in 0..7 {
        let mut progress = progress(&q, 1);
        match field {
            0 => progress.status = ProgressStatus::Abandoned,
            1 => progress.layout = Some(Layout::Uk),
            2 => progress.content_class = ContentClass::Imported,
            3 => progress.pack_digest = Some(change(q.revision.pack).to_hex()),
            4 => progress.policy_digest = change(q.policy).to_hex(),
            5 => progress.tracks.clear(),
            _ => progress.layout = None,
        }
        history.append_live(session, &progress, &original)?;
    }
    let p = progress(&q, 1);
    for file in 0..4 {
        let mut other = q.clone();
        match file {
            0 => other.revision.practice = change(q.revision.practice),
            1 => other.revision.reserved = change(q.revision.reserved),
            2 => other.revision.pack = change(q.revision.pack),
            _ => other.ceiling = Micros::from_us(500_000),
        }
        history.append_live(session, &p, &chunk(&other, id, Purpose::Mixed, MISS, 1)?)?;
    }
    assert!(history.comparisons()?.is_empty());
    history.append_live(session, &p, &original)?;
    assert!(!history.comparisons()?.is_empty());
    assert!(history.append_live(session, &p, &original).is_err());
    let wrong = chunk(&q, id, Purpose::Baseline(ARROW.pair()), MISS, 2)?;
    assert!(
        History::new(q.clone())
            .append_live(session, &p, &wrong)
            .is_err()
    );
    let mut missing = q.clone();
    missing.entries.remove(id);
    assert!(
        History::new(missing)
            .append_live(session, &p, &original)
            .is_err()
    );
    Ok(())
}

#[test]
fn eviction_removes_support_but_never_fills_a_check_with_repeated_tokens() -> TestResult {
    let q = query()?;
    let p = progress(&q, 1);
    let id = ids(&q, Role::Practice)
        .into_iter()
        .find(|id| {
            q.entries[id]
                .positions
                .values()
                .filter(|&&units| units == ARROW.units)
                .count()
                > 1
        })
        .ok_or("repeated arrow")?;
    let mut history = History::new(q.clone());
    history.append_live(
        SessionId::new(1)?,
        &p,
        &chunk(&q, id, Purpose::Mixed, CLEAN, 1)?,
    )?;
    for seq in 1..=100 {
        history.append_live(
            SessionId::new(2)?,
            &p,
            &chunk(&q, id, Purpose::Mixed, MISS, seq)?,
        )?;
    }
    let (_, observed, _) = history
        .comparisons()?
        .into_iter()
        .find(|(key, _, _)| *key == ARROW)
        .ok_or("arrow")?;
    assert_eq!(
        (
            observed.attempts,
            observed.sessions,
            observed.misses,
            observed.timed_sessions
        ),
        (100, 1, 100, 0)
    );
    let before = ids(&q, Role::Baseline)[0];
    let baseline = chunk(&q, before, Purpose::Baseline(ARROW.pair()), CLEAN, 1)?;
    history.append_live(SessionId::new(3)?, &p, &baseline)?;
    assert_eq!(
        history
            .lesson(ARROW)
            .ok_or("baseline")?
            .baseline
            .distribution()?
            .attempts,
        1
    );
    assert!(
        history
            .append_live(SessionId::new(4)?, &p, &baseline)
            .is_err()
    );
    Ok(())
}

#[test]
fn a_quicker_but_less_accurate_later_check_cannot_gain_in_progress() -> TestResult {
    let q = query()?;
    let before = ids(&q, Role::Baseline);
    let mut later = ids(&q, Role::FollowUp);
    let mut history = History::new(q.clone());
    let mut add = |session, id: &str, role, outcome| -> TestResult {
        history.append_live(
            SessionId::new(session)?,
            &progress(&q, i64::try_from(session)?),
            &chunk(&q, id, role, outcome, 1)?,
        )?;
        Ok(())
    };
    let matched = |id: &str, after: &mut Vec<&'static str>| -> TestResult<_> {
        let index = after
            .iter()
            .position(|other| q.entries[other].bands == q.entries[id].bands)
            .ok_or("matching check")?;
        Ok(after.remove(index))
    };
    add(1, before[0], Purpose::Baseline(ARROW.pair()), CLEAN)?;
    add(2, before[1], Purpose::Baseline(ARROW.pair()), CLEAN)?;
    add(
        3,
        ids(&q, Role::Practice)[0],
        Purpose::Drill(ARROW.pair()),
        CLEAN,
    )?;
    add(
        4,
        matched(before[0], &mut later)?,
        Purpose::FollowUp(ARROW.pair()),
        Outcome::Timed(Micros::from_us(90_000)),
    )?;
    add(
        5,
        matched(before[1], &mut later)?,
        Purpose::FollowUp(ARROW.pair()),
        MISS,
    )?;
    let floor = Support {
        count: 1,
        sessions: 1,
    };
    let scope = history.report(5, floor, &Default::default(), false)?;
    let row = scope
        .rows
        .iter()
        .find(|r| r.direction == ARROW)
        .ok_or("arrow")?;
    assert_eq!(
        row.verdict,
        Verdict::Compared {
            fewer_errors: false,
            faster: Some(false)
        }
    );
    assert_eq!(
        (
            row.later.sessions,
            row.later.timed_sessions,
            row.later.misses
        ),
        (2, 1, 1)
    );
    assert!(
        history
            .report(61, floor, &Default::default(), false)
            .is_err()
    );
    Ok(())
}

#[test]
fn only_matched_later_checks_enter_guarded_comparison() -> TestResult {
    let q = query()?;
    let baseline = ids(&q, Role::Baseline)[0];
    let matched = ids(&q, Role::FollowUp)
        .into_iter()
        .find(|id| q.entries[id].bands == q.entries[baseline].bands)
        .ok_or("match")?;
    let drill = ids(&q, Role::Practice)[0];
    let floor = Support {
        count: 1,
        sessions: 1,
    };
    for (day, expected) in [
        (1, Verdict::Unavailable),
        (2, Verdict::Unavailable),
        (
            3,
            Verdict::Compared {
                fewer_errors: true,
                faster: None,
            },
        ),
    ] {
        let mut history = History::new(q.clone());
        for (session, when, id, purpose, outcome) in [
            (1, 1, baseline, Purpose::Baseline(ARROW.pair()), MISS),
            (2, 2, drill, Purpose::Drill(ARROW.pair()), CLEAN),
            (3, day, matched, Purpose::FollowUp(ARROW.pair()), CLEAN),
        ] {
            history.append_live(
                SessionId::new(session)?,
                &progress(&q, when),
                &chunk(&q, id, purpose, outcome, 1)?,
            )?;
        }
        assert!(history.comparisons()?.is_empty());
        assert_eq!(
            history.lesson(ARROW).ok_or("checks")?.compare(floor)?,
            expected
        );
        let scope = history.report(3, floor, &[Item::parse(baseline)?].into(), false)?;
        let row = scope
            .rows
            .iter()
            .find(|r| r.direction == ARROW)
            .ok_or("report")?;
        assert_eq!(row.verdict, expected);
        assert_eq!((row.mixed.attempts, row.retired, row.reserved), (0, 1, 40));
        assert_eq!(
            (row.before.misses, row.drill.timed, row.later.timed),
            (1, 1, 1)
        );
    }
    Ok(())
}
