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

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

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

/// A trait entry as authored. It takes no `parent` and inherits nothing (Decision 0078-1).
///
/// The schema names it by its glossary term (Decision 0105-2). `description` is required by
/// serde and schema alike; `confers` may be left out, but not given as `null`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Trait",
    description = "A data-defined quality with a level, keyed by id in `traits`."
)]
pub struct RawTrait {
    /// A line describing the trait.
    pub description: String,
    /// The traits held by whatever holds this one, each at its level. A set: an id given
    /// twice is a load error.
    #[serde(default)]
    pub confers: TraitSet,
}

/// A set of trait ids, each with a level, as authored: an id given twice is an error
/// (Decision 0078-1) rather than letting the last one silently win. Its own `Deserialize`
/// type, as Decision 0105-4 asks of a field that needs custom reading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitSet(pub BTreeMap<TraitId, TraitLevel>);

impl<'de> Deserialize<'de> for TraitSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(TraitSetVisitor)
    }
}

struct TraitSetVisitor;

impl<'de> Visitor<'de> for TraitSetVisitor {
    type Value = TraitSet;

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
        Ok(TraitSet(set))
    }
}

/// Its schema is the map's, inlined: a JSON object can't repeat a key, so the set adds
/// nothing a schema can say.
impl JsonSchema for TraitSet {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("TraitSet")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        BTreeMap::<TraitId, TraitLevel>::json_schema(generator)
    }
}
