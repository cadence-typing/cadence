//! Synchronous 3-table SQLite WAL store (Schema v1).
//!
//! No background SaveWorker, no hash-chained binary chunks, no snippet retirement.
//! Commits between exercises take <0.5 ms synchronously in WAL mode.

use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use jiff::{Timestamp, tz::TimeZone};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, params};
use tauten::cap::WriteDir;

use crate::calculus::{
    Activity, SkillKind, SrsCard, SrsOutcome, decay_weight, priority_score, step_card,
};
use crate::ledger::{ExerciseSummary, SkillObservation};

/// Stored unified skill state.
#[tauten::persisted]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRecord {
    pub key: String,
    pub kind: SkillKind,
    pub attempts: u64,
    pub misses: u64,
    pub mean_iki_us: u64,
    pub last_session_seq: u64,
}

impl SkillRecord {
    /// Law II priority score using recency decay relative to `current_session_seq`.
    #[must_use]
    pub fn effective_priority(&self, current_session_seq: u64, baseline_iki_us: u64) -> u64 {
        let latency_excess_bps = if baseline_iki_us == 0 || self.mean_iki_us <= baseline_iki_us {
            0
        } else {
            let excess = self.mean_iki_us.saturating_sub(baseline_iki_us);
            excess
                .saturating_mul(1_000)
                .checked_div(baseline_iki_us)
                .unwrap_or(0)
                .min(2_000)
        };
        let raw = priority_score(self.attempts, self.misses, latency_excess_bps);
        let age = current_session_seq.saturating_sub(self.last_session_seq);
        // Preserve exploration floor even across idle weeks.
        let decayed = decay_weight(raw, age);
        decayed.max(crate::calculus::exploration_bonus(self.attempts))
    }
}

/// Stored spaced-repetition item.
#[tauten::persisted]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrsRecord {
    pub item_key: String,
    pub activity: Activity,
    pub card: SrsCard,
}

/// Completed session record for Progress and deficit/pace continuity.
#[tauten::persisted]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: u64,
    pub day: u64,
    pub duration_sec: u64,
    pub summary: ExerciseSummary,
    pub per_activity_sec: HashMap<Activity, u64>,
    pub per_activity_wpm_x10: HashMap<Activity, u64>,
    pub per_activity_acc_bps: HashMap<Activity, u64>,
}

/// Snapshot loaded at startup and after commits.
#[tauten::persisted]
#[derive(Debug, Clone, Default)]
pub struct ProfileSnapshot {
    pub session_count: u64,
    pub deficits: HashMap<Activity, i64>,
    pub pace_targets: HashMap<Activity, u64>,
    pub skills: HashMap<(SkillKind, String), SkillRecord>,
    pub srs_items: Vec<SrsRecord>,
    pub recent_sessions: Vec<SessionRecord>,
}

impl ProfileSnapshot {
    /// Items due on or before `today`, ordered FIFO by `(due_day, item_key)` per Law III.
    #[must_use]
    pub fn due_items(&self, today: u64, activity: Option<Activity>) -> Vec<&SrsRecord> {
        let mut due: Vec<&SrsRecord> = self
            .srs_items
            .iter()
            .filter(|r| r.card.due_day <= today && activity.is_none_or(|a| r.activity == a))
            .collect();
        due.sort_by(|a, b| {
            a.card
                .due_day
                .cmp(&b.card.due_day)
                .then_with(|| a.item_key.cmp(&b.item_key))
        });
        due
    }

    /// Top N weakest skills ordered by Law II priority score.
    #[must_use]
    pub fn weakest_skills(&self, limit: usize) -> Vec<(&SkillRecord, u64)> {
        let baseline_iki = self.median_iki_us();
        let mut scored: Vec<(&SkillRecord, u64)> = self
            .skills
            .values()
            .filter(|r| r.attempts >= 3)
            .map(|r| (r, r.effective_priority(self.session_count, baseline_iki)))
            .collect();
        scored.sort_by(|(ra, sa), (rb, sb)| sb.cmp(sa).then_with(|| ra.key.cmp(&rb.key)));
        scored.truncate(limit);
        scored
    }

    #[must_use]
    pub fn median_iki_us(&self) -> u64 {
        let mut ikis: Vec<u64> = self
            .skills
            .values()
            .filter(|r| r.mean_iki_us > 0)
            .map(|r| r.mean_iki_us)
            .collect();
        if ikis.is_empty() {
            return 180_000;
        }
        ikis.sort_unstable();
        ikis.get(ikis.len() / 2).copied().unwrap_or(180_000)
    }
}

/// Errors from SQLite storage.
#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
    Sql(rusqlite::Error),
    Rollback {
        write: rusqlite::Error,
        rollback: Box<rusqlite::Error>,
    },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "storage I/O error: {e}"),
            Self::Sql(e) => write!(f, "sqlite error: {e}"),
            Self::Rollback { write, rollback } => {
                write!(f, "sqlite error: {write}; rollback failed: {rollback}")
            }
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

/// A write must be explicitly committed or rolled back, including on SQL errors.
#[tauten::must_finish]
struct PendingWrite<'db>(Transaction<'db>);

impl PendingWrite<'_> {
    fn finish(self, result: rusqlite::Result<()>) -> Result<(), StoreError> {
        match result {
            Ok(()) => self.0.commit().map_err(StoreError::Sql),
            Err(write) => match self.0.rollback() {
                Ok(()) => Err(StoreError::Sql(write)),
                Err(rollback) => Err(StoreError::Rollback {
                    write,
                    rollback: Box::new(rollback),
                }),
            },
        }
    }
}

/// Synchronous local SQLite WAL store.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Open or initialize the 3-table Schema v1 database confined inside a startup-minted [`WriteDir`].
    pub fn open_in(dir: &WriteDir, file_name: &str) -> Result<Self, StoreError> {
        let rel = Path::new(file_name);
        if rel.file_name() != Some(file_name.as_ref()) {
            return Err(StoreError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("database filename escapes capability root: {file_name}"),
            )));
        }
        // WriteDir::open already created the parent at startup.
        let flags = OpenFlags::default() | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        Self::initialize(Connection::open_with_flags(dir.root().join(rel), flags)?)
    }

    fn initialize(conn: Connection) -> Result<Self, StoreError> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS sessions (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 day INTEGER NOT NULL,
                 duration_sec INTEGER NOT NULL,
                 scored_units INTEGER NOT NULL,
                 attempted_units INTEGER NOT NULL,
                 correct_units INTEGER NOT NULL,
                 active_us INTEGER NOT NULL,
                 activity_stats TEXT NOT NULL,
                 deficits TEXT NOT NULL,
                 pace_targets TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS skills (
                 kind TEXT NOT NULL,
                 skill_key TEXT NOT NULL,
                 attempts INTEGER NOT NULL,
                 misses INTEGER NOT NULL,
                 mean_iki_us INTEGER NOT NULL,
                 last_session_seq INTEGER NOT NULL,
                 PRIMARY KEY (kind, skill_key)
             );
             CREATE TABLE IF NOT EXISTS srs_items (
                 item_key TEXT NOT NULL,
                 activity TEXT NOT NULL,
                 rung INTEGER NOT NULL,
                 due_day INTEGER NOT NULL,
                 lapses INTEGER NOT NULL,
                 PRIMARY KEY (item_key, activity)
             );",
        )?;
        Ok(Self { conn })
    }

    #[cfg(test)]
    fn open_in_memory() -> Result<Self, StoreError> {
        Self::initialize(Connection::open_in_memory()?)
    }

    /// Load the complete personal profile snapshot (fast: typically <1 ms).
    pub fn load_snapshot(&self) -> Result<ProfileSnapshot, StoreError> {
        let mut snap = ProfileSnapshot::default();

        let session_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))?;
        snap.session_count = u64::try_from(session_count.max(0)).unwrap_or(0);

        let mut stmt = self.conn.prepare(
            "SELECT id, day, duration_sec, scored_units, attempted_units, correct_units,
                    active_us, activity_stats, deficits, pace_targets
             FROM sessions ORDER BY id DESC LIMIT 30",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
            ))
        })?;

        let mut newest = true;
        for row in rows {
            let (id, day, dur, sc, att, cor, us, stats_raw, def_raw, pace_raw) = row?;
            if newest {
                snap.deficits = decode_i64_map(&def_raw);
                snap.pace_targets = decode_u64_map(&pace_raw);
                newest = false;
            }
            let (per_sec, per_wpm, per_acc) = decode_activity_stats(&stats_raw);
            snap.recent_sessions.push(SessionRecord {
                id: u64::try_from(id.max(0)).unwrap_or(0),
                day: u64::try_from(day.max(0)).unwrap_or(0),
                duration_sec: u64::try_from(dur.max(0)).unwrap_or(0),
                summary: ExerciseSummary {
                    scored: u64::try_from(sc.max(0)).unwrap_or(0),
                    attempted: u64::try_from(att.max(0)).unwrap_or(0),
                    correct: u64::try_from(cor.max(0)).unwrap_or(0),
                    active_us: u64::try_from(us.max(0)).unwrap_or(0),
                },
                per_activity_sec: per_sec,
                per_activity_wpm_x10: per_wpm,
                per_activity_acc_bps: per_acc,
            });
        }

        let mut sk_stmt = self.conn.prepare(
            "SELECT kind, skill_key, attempts, misses, mean_iki_us, last_session_seq FROM skills",
        )?;
        let sk_rows = sk_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
            ))
        })?;
        for row in sk_rows {
            let (kind_s, key, att, miss, iki, seq) = row?;
            if let Some(kind) = SkillKind::parse(&kind_s) {
                snap.skills.insert(
                    (kind, key.clone()),
                    SkillRecord {
                        key,
                        kind,
                        attempts: u64::try_from(att.max(0)).unwrap_or(0),
                        misses: u64::try_from(miss.max(0)).unwrap_or(0),
                        mean_iki_us: u64::try_from(iki.max(0)).unwrap_or(0),
                        last_session_seq: u64::try_from(seq.max(0)).unwrap_or(0),
                    },
                );
            }
        }

        let mut srs_stmt = self
            .conn
            .prepare("SELECT item_key, activity, rung, due_day, lapses FROM srs_items")?;
        let srs_rows = srs_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })?;
        for row in srs_rows {
            let (item_key, act_s, rung, due_day, lapses) = row?;
            if let Some(activity) = Activity::from_slug(&act_s) {
                snap.srs_items.push(SrsRecord {
                    item_key,
                    activity,
                    card: SrsCard {
                        rung: u64::try_from(rung.max(0)).unwrap_or(0),
                        due_day: u64::try_from(due_day.max(0)).unwrap_or(0),
                        lapses: u64::try_from(lapses.max(0)).unwrap_or(0),
                    },
                });
            }
        }

        Ok(snap)
    }

    fn write(
        &mut self,
        apply: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<()>,
    ) -> Result<(), StoreError> {
        let pending = PendingWrite(self.conn.transaction()?);
        // Keep `?` inside the callback so no failure can skip finish.
        let result = apply(&pending.0);
        pending.finish(result)
    }

    /// Synchronously persist skill observations and SRS updates from a finished exercise.
    pub fn record_exercise(
        &mut self,
        activity: Activity,
        today: u64,
        session_seq: u64,
        observations: &[SkillObservation],
        lexemes: &[(String, bool)],
    ) -> Result<(), StoreError> {
        self.write(|tx| {
            Self::update_skills(tx, session_seq, observations)?;
            Self::update_srs(tx, activity, today, lexemes)
        })
    }

    fn update_skills(
        tx: &Transaction<'_>,
        session_seq: u64,
        observations: &[SkillObservation],
    ) -> rusqlite::Result<()> {
        for obs in observations {
            let kind_s = obs.kind.as_str();
            let existing: Option<(i64, i64, i64)> = tx
                .query_row(
                    "SELECT attempts, misses, mean_iki_us FROM skills WHERE kind = ?1 AND skill_key = ?2",
                    params![kind_s, &obs.key],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let (prev_att, prev_miss, prev_iki) = existing.unwrap_or((0, 0, 0));
            let att = u64::try_from(prev_att.max(0))
                .unwrap_or(0)
                .saturating_add(1);
            let miss = u64::try_from(prev_miss.max(0))
                .unwrap_or(0)
                .saturating_add(u64::from(!obs.correct));
            let prev_iki_u = u64::try_from(prev_iki.max(0)).unwrap_or(0);
            let next_iki = if obs.iki_us == 0 {
                prev_iki_u
            } else if prev_iki_u == 0 {
                obs.iki_us.min(2_000_000)
            } else {
                // Smooth exponential moving average (7/8 prev + 1/8 obs).
                prev_iki_u
                    .saturating_mul(7)
                    .saturating_add(obs.iki_us.min(2_000_000))
                    / 8
            };
            tx.execute(
                "INSERT INTO skills (kind, skill_key, attempts, misses, mean_iki_us, last_session_seq)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(kind, skill_key) DO UPDATE SET
                   attempts = excluded.attempts,
                   misses = excluded.misses,
                   mean_iki_us = excluded.mean_iki_us,
                   last_session_seq = excluded.last_session_seq",
                params![
                    kind_s,
                    &obs.key,
                    i64::try_from(att).unwrap_or(i64::MAX),
                    i64::try_from(miss).unwrap_or(i64::MAX),
                    i64::try_from(next_iki).unwrap_or(i64::MAX),
                    i64::try_from(session_seq).unwrap_or(i64::MAX),
                ],
            )?;
        }

        Ok(())
    }

    fn update_srs(
        tx: &Transaction<'_>,
        activity: Activity,
        today: u64,
        lexemes: &[(String, bool)],
    ) -> rusqlite::Result<()> {
        let act_s = activity.slug();
        for (word, clean) in lexemes {
            let existing: Option<(i64, i64, i64)> = tx
                .query_row(
                    "SELECT rung, due_day, lapses FROM srs_items WHERE item_key = ?1 AND activity = ?2",
                    params![word, act_s],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;

            let next_card = match existing {
                Some((r, due, lap)) => {
                    let card = SrsCard {
                        rung: u64::try_from(r.max(0)).unwrap_or(0),
                        due_day: u64::try_from(due.max(0)).unwrap_or(0),
                        lapses: u64::try_from(lap.max(0)).unwrap_or(0),
                    };
                    let outcome = if *clean {
                        SrsOutcome::Clean
                    } else {
                        SrsOutcome::Mistake
                    };
                    Some(step_card(card, today, outcome))
                }
                None if !*clean => {
                    // Only enroll lexemes into SRS when missed (prevents unbounded SRS bloat).
                    Some(step_card(
                        SrsCard {
                            rung: 0,
                            due_day: today,
                            lapses: 0,
                        },
                        today,
                        SrsOutcome::Mistake,
                    ))
                }
                None => None,
            };

            if let Some(card) = next_card {
                tx.execute(
                    "INSERT INTO srs_items (item_key, activity, rung, due_day, lapses)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(item_key, activity) DO UPDATE SET
                       rung = excluded.rung,
                       due_day = excluded.due_day,
                       lapses = excluded.lapses",
                    params![
                        word,
                        act_s,
                        i64::try_from(card.rung).unwrap_or(0),
                        i64::try_from(card.due_day).unwrap_or(0),
                        i64::try_from(card.lapses).unwrap_or(0),
                    ],
                )?;
            }
        }
        Ok(())
    }

    /// Synchronously commit a completed daily session with updated deficits and pace targets.
    pub fn commit_session(
        &mut self,
        day: u64,
        duration_sec: u64,
        summary: ExerciseSummary,
        per_activity: &[(Activity, u64, ExerciseSummary)],
        deficits: &HashMap<Activity, i64>,
        pace_targets: &HashMap<Activity, u64>,
    ) -> Result<(), StoreError> {
        let stats_raw = encode_activity_stats(per_activity);
        let def_raw = encode_i64_map(deficits);
        let pace_raw = encode_u64_map(pace_targets);
        self.write(|tx| {
            tx.execute(
                "INSERT INTO sessions (day, duration_sec, scored_units, attempted_units, correct_units,
                                       active_us, activity_stats, deficits, pace_targets)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    i64::try_from(day).unwrap_or(0),
                    i64::try_from(duration_sec).unwrap_or(0),
                    i64::try_from(summary.scored).unwrap_or(0),
                    i64::try_from(summary.attempted).unwrap_or(0),
                    i64::try_from(summary.correct).unwrap_or(0),
                    i64::try_from(summary.active_us).unwrap_or(0),
                    stats_raw,
                    def_raw,
                    pace_raw,
                ],
            )?;
            Ok(())
        })
    }
}

/// Days since 1970-01-01 in the local time zone captured at startup.
#[tauten::pure]
#[must_use]
pub fn day_from_system_time(now: SystemTime, zone: TimeZone) -> u64 {
    let ts = Timestamp::try_from(now).unwrap_or(Timestamp::UNIX_EPOCH);
    let zoned = ts.to_zoned(zone);
    let epoch = jiff::civil::date(1970, 1, 1);
    let days = epoch.until(zoned.date()).map_or(0, |span| span.get_days());
    u64::try_from(days.max(0)).unwrap_or(0)
}

fn encode_i64_map(map: &HashMap<Activity, i64>) -> String {
    Activity::ALL
        .iter()
        .filter_map(|a| map.get(a).map(|v| format!("{}={v}", a.slug())))
        .collect::<Vec<_>>()
        .join(";")
}

fn decode_i64_map(raw: &str) -> HashMap<Activity, i64> {
    let mut out = HashMap::new();
    for pair in raw.split(';').filter(|s| !s.is_empty()) {
        if let Some((k, v)) = pair.split_once('=')
            && let (Some(a), Ok(val)) = (Activity::from_slug(k), v.parse::<i64>())
        {
            out.insert(a, val);
        }
    }
    out
}

fn encode_u64_map(map: &HashMap<Activity, u64>) -> String {
    Activity::ALL
        .iter()
        .filter_map(|a| map.get(a).map(|v| format!("{}={v}", a.slug())))
        .collect::<Vec<_>>()
        .join(";")
}

fn decode_u64_map(raw: &str) -> HashMap<Activity, u64> {
    let mut out = HashMap::new();
    for pair in raw.split(';').filter(|s| !s.is_empty()) {
        if let Some((k, v)) = pair.split_once('=')
            && let (Some(a), Ok(val)) = (Activity::from_slug(k), v.parse::<u64>())
        {
            out.insert(a, val);
        }
    }
    out
}

fn encode_activity_stats(rows: &[(Activity, u64, ExerciseSummary)]) -> String {
    rows.iter()
        .map(|(a, sec, s)| {
            format!(
                "{}={}:{}:{}",
                a.slug(),
                sec,
                s.net_wpm_x10(),
                s.accuracy_bps()
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn decode_activity_stats(
    raw: &str,
) -> (
    HashMap<Activity, u64>,
    HashMap<Activity, u64>,
    HashMap<Activity, u64>,
) {
    let mut sec = HashMap::new();
    let mut wpm = HashMap::new();
    let mut acc = HashMap::new();
    for entry in raw.split(';').filter(|s| !s.is_empty()) {
        if let Some((k, vals)) = entry.split_once('=')
            && let Some(a) = Activity::from_slug(k)
        {
            let mut parts = vals.split(':');
            if let (Some(s), Some(w), Some(ac)) = (parts.next(), parts.next(), parts.next())
                && let (Ok(sv), Ok(wv), Ok(acv)) =
                    (s.parse::<u64>(), w.parse::<u64>(), ac.parse::<u64>())
            {
                sec.insert(a, sv);
                wpm.insert(a, wv);
                acc.insert(a, acv);
            }
        }
    }
    (sec, wpm, acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_persists_skills_srs_and_sessions() {
        let mut store = Store::open_in_memory().unwrap();
        let obs = vec![
            SkillObservation {
                key: "::".into(),
                kind: SkillKind::Transition,
                correct: false,
                iki_us: 240_000,
            },
            SkillObservation {
                key: "::".into(),
                kind: SkillKind::Transition,
                correct: true,
                iki_us: 160_000,
            },
        ];
        let lex = vec![("Vec::new()".into(), false), ("clean".into(), true)];
        store
            .record_exercise(Activity::Code, 20_000, 1, &obs, &lex)
            .unwrap();

        let mut deficits = HashMap::new();
        deficits.insert(Activity::Code, 1200);
        let mut pace = HashMap::new();
        pace.insert(Activity::Code, 54);
        let summary = ExerciseSummary {
            scored: 100,
            attempted: 100,
            correct: 98,
            active_us: 20_000_000,
        };
        store
            .commit_session(
                20_000,
                900,
                summary,
                &[(Activity::Code, 900, summary)],
                &deficits,
                &pace,
            )
            .unwrap();

        let snap = store.load_snapshot().unwrap();
        assert_eq!(snap.session_count, 1);
        assert_eq!(snap.deficits.get(&Activity::Code), Some(&1200));
        assert_eq!(snap.pace_targets.get(&Activity::Code), Some(&54));
        let sk = snap
            .skills
            .get(&(SkillKind::Transition, "::".into()))
            .unwrap();
        assert_eq!(sk.attempts, 2);
        assert_eq!(sk.misses, 1);
        // Only the missed lexeme was enrolled in SRS, due tomorrow (20_001).
        assert_eq!(snap.srs_items.len(), 1);
        assert_eq!(snap.srs_items[0].item_key, "Vec::new()");
        assert_eq!(snap.srs_items[0].card.due_day, 20_001);
        assert_eq!(snap.due_items(20_001, Some(Activity::Code)).len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn profile_cannot_escape_the_write_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = WriteDir::open(tmp.path().join("profile")).unwrap();
        let other = tmp.path().join("other.sqlite");
        std::os::unix::fs::symlink(&other, dir.root().join("link.sqlite")).unwrap();
        assert!(Store::open_in(&dir, "../other.sqlite").is_err());
        assert!(Store::open_in(&dir, "link.sqlite").is_err());
        assert!(!other.exists());
    }

    #[test]
    fn failed_review_rolls_back_skill_updates_and_releases_the_transaction() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .conn
            .execute_batch(
                "CREATE TRIGGER reject_review BEFORE INSERT ON srs_items
                 BEGIN SELECT RAISE(ABORT, 'review rejected'); END;",
            )
            .unwrap();
        let observations = [SkillObservation {
            key: "::".into(),
            kind: SkillKind::Transition,
            correct: false,
            iki_us: 240_000,
        }];
        let error = store
            .record_exercise(
                Activity::Code,
                1,
                1,
                &observations,
                &[("Vec::new()".into(), false)],
            )
            .unwrap_err();
        assert!(error.to_string().contains("review rejected"));
        let snapshot = store.load_snapshot().unwrap();
        assert!(snapshot.skills.is_empty());
        assert!(snapshot.srs_items.is_empty());
        store
            .record_exercise(Activity::Code, 1, 1, &observations, &[])
            .unwrap();
        assert_eq!(store.load_snapshot().unwrap().skills.len(), 1);
    }

    #[test]
    fn malformed_review_is_not_treated_as_a_missing_row() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .conn
            .execute_batch("INSERT INTO srs_items VALUES ('word', 'prose', 'bad', 1, 0)")
            .unwrap();
        let result = store.record_exercise(Activity::Prose, 1, 1, &[], &[("word".into(), false)]);
        assert!(matches!(
            result,
            Err(StoreError::Sql(rusqlite::Error::InvalidColumnType(..)))
        ));
    }

    #[test]
    fn shared_manual_clock_advances_calendar_days_deterministically() {
        use std::time::Duration;
        use tauten::durable::SharedManualClock;

        let clock = SharedManualClock::at_secs(1_767_225_600); // 2026-01-01T00:00:00Z
        let d0 = day_from_system_time(clock.now(), TimeZone::UTC);
        let west = TimeZone::fixed(jiff::tz::offset(-5));
        assert_eq!(day_from_system_time(clock.now(), west), d0 - 1);
        clock.advance(Duration::from_secs(86_400));
        let d1 = day_from_system_time(clock.now(), TimeZone::UTC);
        assert_eq!(d1, d0 + 1);
    }
}
