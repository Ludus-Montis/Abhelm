//! Traits: data-defined qualities with a level, kept in a registry. A trait may confer
//! other traits; expansion takes the traits an entity lists and returns every trait it
//! holds (Decision 0004-7).

mod check;
mod expand;
mod registry;

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

pub use check::check;
pub use expand::UnregisteredTrait;
pub use registry::{CheckedTrait, TraitRegistry};

/// A trait's id, the key it is listed under in `traits`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct TraitId(pub String);

impl From<&str> for TraitId {
    fn from(id: &str) -> Self {
        TraitId(id.to_owned())
    }
}

/// How strongly a trait is held (`fire_affinity 2`). Where one trait arrives at two
/// levels, the higher wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct TraitLevel(pub u32);

/// A trait entry as authored.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawTrait {
    /// A line describing the trait.
    pub description: String,
    /// The traits held by whatever holds this one, each at its level.
    #[serde(default)]
    pub confers: BTreeMap<TraitId, TraitLevel>,
}
