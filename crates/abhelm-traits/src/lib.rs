//! Traits: data-defined qualities with a level, kept in a registry (Decisions 0004-7,
//! 0078-2, 0044-1).
//!
//! Every trait is one kind: it may confer other traits (`fiendish` confers
//! `fire_affinity 2`), and may later carry modifiers too (#67). Expansion takes the traits a
//! holder lists and returns every trait it holds, at spawn and again whenever any trait is
//! gained or lost.
//!
//! This crate holds only the types and expansion, no loading: `abhelm-content` builds the
//! registry from content files, and `abhelm-sim` expands with it when a holder spawns
//! (Decision 0044-1).

mod expand;
mod registry;
mod sense;

use serde::Deserialize;

pub use expand::UnregisteredTrait;
pub use registry::{CheckedTrait, TraitRegistry};
pub use sense::Sense;

/// A trait's id, the key it is listed under in `traits`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct TraitId(pub String);

impl From<&str> for TraitId {
    fn from(id: &str) -> Self {
        TraitId(id.to_owned())
    }
}

/// How strongly a trait is held (`fire_affinity 2`). Where one trait arrives at two
/// levels, the higher wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct TraitLevel(pub u32);
