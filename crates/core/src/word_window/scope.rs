//! Word context identifiers. This is an ordering schema, not a classifier.

/// Stable context tie-break: increasing length band then start, interior, end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WordContext {
    /// Short word, initial pair.
    ShortStart,
    /// Short word, internal pair.
    ShortInterior,
    /// Short word, final pair.
    ShortEnd,
    /// Medium word, initial pair.
    MediumStart,
    /// Medium word, internal pair.
    MediumInterior,
    /// Medium word, final pair.
    MediumEnd,
    /// Long word, initial pair.
    LongStart,
    /// Long word, internal pair.
    LongInterior,
    /// Long word, final pair.
    LongEnd,
}

impl WordContext {
    /// Stable key for `transition::prefer`, independent of encountered order.
    #[must_use]
    pub const fn ordinal(self) -> u64 {
        match self {
            Self::ShortStart => 0,
            Self::ShortInterior => 1,
            Self::ShortEnd => 2,
            Self::MediumStart => 3,
            Self::MediumInterior => 4,
            Self::MediumEnd => 5,
            Self::LongStart => 6,
            Self::LongInterior => 7,
            Self::LongEnd => 8,
        }
    }
}
