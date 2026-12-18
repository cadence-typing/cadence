//! Schema 9 / encoding 3. One reached snippet, one contiguous prefix of
//! first outcomes. Resolve each target against the exact bank on read;
//! never persist typed text, targets, or absolute timestamps in this feed.

use serde::{Serialize, Serializer, ser::SerializeStruct};
use serde_json::Value;

use super::{invalid, word_pairs::Outcome};
use crate::{
    ContentDigest, CoreError, Micros, TextUnitIndex,
    code::{Language, Pair},
    retirement::Item,
};

/// Independently revisioned code material. The ordinary corpus digest stays
/// separate so a code update does not invalidate unrelated word evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revision {
    /// Shipped language of this bank.
    pub language: Language,
    /// Full plain-pack digest, not the practice file.
    pub pack: ContentDigest,
    /// Full coach practice file digest.
    pub practice: ContentDigest,
    /// Full coach reserved file digest.
    pub reserved: ContentDigest,
}

/// Why this snippet was served. Direction is explicit only on targeted
/// material, never inferred from the learner's later recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Unselected mixed sample.
    Mixed,
    /// Deliberately unrelated example during a lesson, not mixed evidence.
    Contrast,
    /// Teaching example, never a check.
    Drill(Pair),
    /// Reserved before-practice material.
    Baseline(Pair),
    /// Reserved later-day material.
    FollowUp(Pair),
}

impl Purpose {
    fn wire(self) -> (&'static str, Option<[u8; 2]>) {
        let bytes = |pair: Pair| Some([pair.first, pair.second]);
        match self {
            Self::Mixed => ("mixed", None),
            Self::Contrast => ("contrast", None),
            Self::Drill(pair) => ("drill", bytes(pair)),
            Self::Baseline(pair) => ("baseline", bytes(pair)),
            Self::FollowUp(pair) => ("follow-up", bytes(pair)),
        }
    }

    fn decode(value: &Value) -> Result<Self, CoreError> {
        let (role, units): (&str, Option<[u8; 2]>) = serde::Deserialize::deserialize(value)
            .map_err(|_shape| invalid("malformed code purpose"))?;
        let direction = units.map(|[first, second]| Pair { first, second });
        match (role, direction) {
            ("mixed", None) => Ok(Self::Mixed),
            ("contrast", None) => Ok(Self::Contrast),
            ("drill", Some(pair)) => Ok(Self::Drill(pair)),
            ("baseline", Some(pair)) => Ok(Self::Baseline(pair)),
            ("follow-up", Some(pair)) => Ok(Self::FollowUp(pair)),
            _ => Err(invalid("invalid code purpose")),
        }
    }
}

/// Decoded ASCII length bound in the authored bank v1 contract.
pub const SNIPPET_UNITS: std::ops::RangeInclusive<usize> = 20..=300;

/// Exact outcomes at offsets 1 through `observations().len()`, inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePairs {
    item: Item,
    revision: Revision,
    purpose: Purpose,
    last: TextUnitIndex,
    ceiling: Micros,
    observations: Vec<Outcome>,
}

impl CodePairs {
    /// Reserve one row per potential transition before typing starts.
    ///
    /// # Errors
    /// Reject invalid lengths, language mismatch or unmeasurable ceiling.
    pub fn new(
        item: Item,
        revision: Revision,
        purpose: Purpose,
        units: usize,
        ceiling: Micros,
    ) -> Result<Self, CoreError> {
        let prefix = match revision.language {
            Language::Rust => "rust-",
            Language::Shell => "shell-",
        };
        if !item.key().starts_with(prefix)
            || !SNIPPET_UNITS.contains(&units)
            || ceiling == Micros::ZERO
        {
            return Err(invalid("invalid code measurement"));
        }
        if let Some(direction) = purpose.wire().1
            && !direction.iter().all(u8::is_ascii_punctuation)
        {
            return Err(invalid("invalid symbol pair"));
        }
        let count = units
            .checked_sub(1)
            .ok_or_else(|| invalid("empty code target"))?;
        let last =
            TextUnitIndex::new(u32::try_from(count).map_err(|_wide| invalid("long code target"))?)?;
        Ok(Self {
            item,
            revision,
            purpose,
            last,
            ceiling,
            observations: Vec::with_capacity(count),
        })
    }

    /// Append the second position of a first-attempt pair.
    ///
    /// # Errors
    /// Any gap, duplicate, overflow or inadmissible time.
    pub fn push(&mut self, position: usize, outcome: Outcome) -> Result<(), CoreError> {
        if self.observations.len().checked_add(1) != Some(position)
            || u32::try_from(position)
                .ok()
                .is_none_or(|offset| offset > self.last.get())
            || matches!(outcome,Outcome::Timed(us) if us==Micros::ZERO || us>self.ceiling)
        {
            return Err(invalid("invalid code transition"));
        }
        self.observations.push(outcome);
        Ok(())
    }

    /// Full stable language and content ID.
    #[must_use]
    pub const fn item(&self) -> &Item {
        &self.item
    }
    /// All three file identities.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }
    /// Actual reason for serving this exercise.
    #[must_use]
    pub const fn purpose(&self) -> Purpose {
        self.purpose
    }
    /// Final possible target position, inclusive.
    #[must_use]
    pub const fn last(&self) -> TextUnitIndex {
        self.last
    }
    /// Maximum clean gap in this measurement.
    #[must_use]
    pub const fn ceiling(&self) -> Micros {
        self.ceiling
    }
    /// Ordered outcomes on this exact material.
    #[must_use]
    pub fn observations(&self) -> &[Outcome] {
        &self.observations
    }

    pub(super) fn decode(value: &Value) -> Result<Self, CoreError> {
        let bad = || invalid("malformed programming delta");
        let field = |key: &str| value.get(key).ok_or_else(bad);
        let text = |key: &str| field(key)?.as_str().ok_or_else(bad);
        let digest = |key: &str| ContentDigest::parse_hex(text(key)?);
        let item = Item::parse(text("item")?)?;
        let revision = Revision {
            language: if item.key().starts_with("rust-") {
                Language::Rust
            } else {
                Language::Shell
            },
            pack: digest("pack")?,
            practice: digest("practice")?,
            reserved: digest("reserved")?,
        };
        let units = field("last")?
            .as_u64()
            .and_then(|n| n.checked_add(1))
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(bad)?;
        let ceiling = Micros::from_us(field("ceiling_us")?.as_u64().ok_or_else(bad)?);
        let mut batch = Self::new(
            item,
            revision,
            Purpose::decode(field("purpose")?)?,
            units,
            ceiling,
        )?;
        for (position, row) in (1..).zip(field("observations")?.as_array().ok_or_else(bad)?) {
            batch.push(position, Outcome::decode(row)?)?;
        }
        Ok(batch)
    }
}

impl Serialize for CodePairs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("CodePairs", 8)?;
        fields.serialize_field("ceiling_us", &self.ceiling.as_us())?;
        fields.serialize_field("item", self.item.key())?;
        fields.serialize_field("last", &self.last.get())?;
        fields.serialize_field("observations", self.observations())?;
        fields.serialize_field("pack", &self.revision.pack.to_hex())?;
        fields.serialize_field("practice", &self.revision.practice.to_hex())?;
        fields.serialize_field("purpose", &self.purpose.wire())?;
        fields.serialize_field("reserved", &self.revision.reserved.to_hex())?;
        fields.end()
    }
}
