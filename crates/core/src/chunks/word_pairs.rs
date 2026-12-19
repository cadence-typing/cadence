//! Encoding 2: ordered, bounded within-word first outcomes (#112).
//! Pure wire types. No inference from legacy totals, scoring, or selection.

use serde::{Serialize, Serializer};
use serde_json::Value;

use super::invalid;
use crate::{CoreError, Micros, TextUnitIndex, TrainingChar, WordId};

/// Purpose of this opportunity, not the other pairs in the same word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Ordinary word practice.
    Ordinary,
    /// A labelled check before drilling.
    Baseline,
    /// A teaching example, not evidence of improvement.
    Drill,
    /// An independent check after drilling.
    FollowUp,
}

impl Role {
    const fn key(self) -> &'static str {
        match self {
            Self::Ordinary => "ordinary",
            Self::Baseline => "baseline",
            Self::Drill => "drill",
            Self::FollowUp => "follow-up",
        }
    }

    fn parse(text: &str) -> Result<Self, CoreError> {
        [Self::Ordinary, Self::Baseline, Self::Drill, Self::FollowUp]
            .into_iter()
            .find(|role| role.key() == text)
            .ok_or_else(|| invalid("unknown transition role"))
    }
}

/// A single reason for not contributing an interval. Only `Miss` means
/// first-incorrect; all other outcomes preserve a first-correct pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exclusion {
    /// At least one wrong first attempt.
    Miss,
    /// Edit or retype.
    Edit,
    /// Interrupted anchor, e.g. discarded paste.
    Break,
    /// Missing timing anchor.
    NoAnchor,
    /// Anchor at another position.
    NotAdjacent,
    /// Segment changed.
    Pause,
    /// Unresolved equal timestamps.
    Tie,
    /// Active clock went backwards.
    Backward,
    /// Beyond the inclusive ceiling.
    AboveCeiling,
}

impl Exclusion {
    const fn key(self) -> &'static str {
        match self {
            Self::Miss => "miss",
            Self::Edit => "edit",
            Self::Break => "break",
            Self::NoAnchor => "no-anchor",
            Self::NotAdjacent => "not-adjacent",
            Self::Pause => "pause",
            Self::Tie => "tie",
            Self::Backward => "backward",
            Self::AboveCeiling => "above-ceiling",
        }
    }

    fn parse(text: &str) -> Result<Self, CoreError> {
        [
            Self::Miss,
            Self::Edit,
            Self::Break,
            Self::NoAnchor,
            Self::NotAdjacent,
            Self::Pause,
            Self::Tie,
            Self::Backward,
            Self::AboveCeiling,
        ]
        .into_iter()
        .find(|reason| reason.key() == text)
        .ok_or_else(|| invalid("unknown transition exclusion"))
    }
}

/// The first result of a directed transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Clean interval between first matches.
    Timed(Micros),
    /// Why no interval was recorded.
    Excluded(Exclusion),
}

/// One actual word after any substitutions, with inclusive exercise offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServedWord {
    /// Stable ID in the enclosing session's corpus.
    pub id: WordId,
    /// First target unit of the word.
    pub start: TextUnitIndex,
    /// Final target unit of the word.
    pub last: TextUnitIndex,
}

/// One ordered pair of expected units, never the user's wrong input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordPair {
    /// Exercise position of the second unit.
    pub position: TextUnitIndex,
    /// Expected first and second unit in that order.
    pub target: [TrainingChar; 2],
    /// Actual word and context.
    pub word: ServedWord,
    /// Why this opportunity was served.
    pub role: Role,
    /// Exactly one clean gap or exclusion.
    pub outcome: Outcome,
}

impl Serialize for WordPair {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error;
        let [a, b] = self.target;
        let ascii = |unit: TrainingChar| u8::try_from(unit.get()).map_err(S::Error::custom);
        let bytes = [ascii(a)?, ascii(b)?];
        let pair = core::str::from_utf8(&bytes).map_err(S::Error::custom)?;
        (
            self.position.get(),
            pair,
            self.word.id.get(),
            self.word.start.get(),
            self.word.last.get(),
            self.role.key(),
            self.outcome,
        )
            .serialize(serializer)
    }
}

impl Serialize for Outcome {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Timed(gap) => serializer.serialize_u64(gap.as_us()),
            Self::Excluded(reason) => serializer.serialize_str(reason.key()),
        }
    }
}

impl Outcome {
    pub(super) fn decode(result: &Value) -> Result<Self, CoreError> {
        match result.as_str() {
            Some(key) => Ok(Self::Excluded(Exclusion::parse(key)?)),
            None => Ok(Self::Timed(Micros::from_us(
                result
                    .as_u64()
                    .ok_or_else(|| invalid("malformed transition outcome"))?,
            ))),
        }
    }
}

impl WordPair {
    fn decode(row: &Value) -> Result<Self, CoreError> {
        let bad = || invalid("malformed word transition");
        let [pos, pair, id, start, last, role, result] = row.as_array().ok_or_else(bad)?.as_slice()
        else {
            return Err(bad());
        };
        let offset = |v: &Value| {
            TextUnitIndex::new(u32::try_from(v.as_u64().ok_or_else(bad)?).map_err(|_wide| bad())?)
        };
        let [first, second] = pair.as_str().ok_or_else(bad)?.as_bytes() else {
            return Err(bad());
        };
        let unit = |byte: &u8| {
            TrainingChar::new(char::from(*byte), crate::Layout::Us).map_err(|_invalid| bad())
        };
        let outcome = Outcome::decode(result)?;
        Ok(Self {
            position: offset(pos)?,
            target: [unit(first)?, unit(second)?],
            word: ServedWord {
                id: WordId::new(id.as_u64().ok_or_else(bad)?)?,
                start: offset(start)?,
                last: offset(last)?,
            },
            role: Role::parse(role.as_str().ok_or_else(bad)?)?,
            outcome,
        })
    }
}

/// At most one record per second position in an admitted target. Strict
/// order plus `TextUnitIndex` and `position > start` enforce the bound
/// without counting separately or dropping the oldest row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordPairs {
    ceiling: Micros,
    observations: Vec<WordPair>,
}

impl WordPairs {
    /// Start a batch when the number of observations is not known, e.g. on decode.
    ///
    /// # Errors
    /// A zero ceiling is not a measurement policy.
    pub fn new(ceiling: Micros) -> Result<Self, CoreError> {
        if ceiling == Micros::ZERO {
            return Err(invalid("zero gap ceiling"));
        }
        Ok(Self {
            ceiling,
            observations: Vec::new(),
        })
    }

    /// Reserve once when opening the actual, post-substitution exercise.
    /// Every possible second position fits: the final zero-based offset
    /// equals the maximum number of pairs. No growth during key admission.
    ///
    /// # Errors
    /// Reject zero ceiling or insufficient capacity before practice starts.
    pub fn for_exercise(ceiling: Micros, last: TextUnitIndex) -> Result<Self, CoreError> {
        let mut pairs = Self::new(ceiling)?;
        let full = || CoreError::CapacityExhausted {
            limit: "word transition batch",
        };
        let count = usize::try_from(last.get()).map_err(|_wide| full())?;
        pairs
            .observations
            .try_reserve_exact(count)
            .map_err(|_capacity| full())?;
        Ok(pairs)
    }

    /// The ceiling against which gaps were admitted.
    #[must_use]
    pub const fn ceiling(&self) -> Micros {
        self.ceiling
    }

    /// Rows in target position order.
    #[must_use]
    pub fn observations(&self) -> &[WordPair] {
        &self.observations
    }

    /// Append a single first outcome in constant amortised time.
    ///
    /// # Errors
    /// Reject nonletters, invalid gaps, repeated positions, a pair outside
    /// its word, inconsistent overlapping units or conflicting word spans.
    pub fn push(&mut self, pair: WordPair) -> Result<(), CoreError> {
        if pair.position <= pair.word.start
            || pair.position > pair.word.last
            || !pair
                .target
                .iter()
                .all(|unit| unit.get().is_ascii_lowercase())
        {
            return Err(invalid("transition outside a lowercase word pair"));
        }
        if let Outcome::Timed(gap) = pair.outcome
            && (gap == Micros::ZERO || gap > self.ceiling)
        {
            return Err(invalid("invalid transition gap"));
        }
        if let Some(previous) = self.observations.last() {
            let [_, prev] = previous.target;
            let [next, _] = pair.target;
            if pair.position <= previous.position
                || (pair.word != previous.word && pair.word.start <= previous.word.last)
                || (previous.position.get().checked_add(1) == Some(pair.position.get())
                    && prev != next)
            {
                return Err(invalid("conflicting transition position or word"));
            }
        }
        self.observations.push(pair);
        Ok(())
    }

    pub(super) fn decode(value: &Value) -> Result<Self, CoreError> {
        let bad = || invalid("malformed word transitions");
        let ceiling = value
            .get("ceiling_us")
            .and_then(Value::as_u64)
            .ok_or_else(bad)?;
        let rows = value
            .get("observations")
            .and_then(Value::as_array)
            .ok_or_else(bad)?;
        let mut pairs = Self::new(Micros::from_us(ceiling))?;
        for row in rows {
            pairs.push(WordPair::decode(row)?)?;
        }
        Ok(pairs)
    }
}
