//! Traits: data-defined qualities with a level, kept in a registry (Decisions 0004-7,
//! 0078-2).
//!
//! Every trait is one kind: it may confer other traits (`fiendish` confers
//! `fire_affinity 2`), and may later carry modifiers too (#67). Expansion takes the traits a
//! holder lists and returns every trait it holds, at spawn and again whenever any trait is
//! gained or lost.

mod check;
mod expand;
mod registry;

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

pub use check::check;
pub use expand::UnregisteredTrait;
pub use registry::{CheckedTrait, TraitRegistry};

/// A trait's id, the key it is listed under in `traits`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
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
#[serde(transparent)]
pub struct TraitLevel(pub u32);

/// A trait entry as authored. It takes no `parent` and inherits nothing (Decision 0078-1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawTrait {
    /// A line describing the trait.
    pub description: String,
    /// The traits held by whatever holds this one, each at its level. A set: an id given
    /// twice is a load error.
    #[serde(default, deserialize_with = "trait_set")]
    pub confers: BTreeMap<TraitId, TraitLevel>,
}

/// Deserialises a set of traits with levels, rejecting an id given twice (Decision 0078-1)
/// rather than letting the last one silently win.
fn trait_set<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<TraitId, TraitLevel>, D::Error> {
    struct TraitSet;

    impl<'de> Visitor<'de> for TraitSet {
        type Value = BTreeMap<TraitId, TraitLevel>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a map of trait id to level")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut set = BTreeMap::new();
            while let Some((id, level)) = map.next_entry::<TraitId, TraitLevel>()? {
                if set.contains_key(&id) {
                    let message = format!("trait `{}` is given twice", id.0);
                    return Err(serde::de::Error::custom(message));
                }
                set.insert(id, level);
            }
            Ok(set)
        }
    }

    deserializer.deserialize_map(TraitSet)
}
