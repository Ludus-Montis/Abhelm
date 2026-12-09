//! Senses: the ways a character perceives (Decision 0137-4).

use serde::Deserialize;

/// A way a character perceives: a closed enum that grows one variant per sense (#79); sight
/// is the first. A sense content names that isn't here yet fails the load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Sense {
    /// Seeing: what is in sight range.
    Sight,
}
