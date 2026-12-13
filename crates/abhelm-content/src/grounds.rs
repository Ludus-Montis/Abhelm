//! Grounds: what a tile is made of (`grass`, `brush`, `tree`, `camp`), each a content
//! entry, so a new ground needs no code (Decision 0137-4). A ground lists the traits sight
//! perceives it by (Decision 0341-4); its description stays truth-side.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::Sourced;
use crate::traits::{TraitId, TraitRegistry};

/// A ground's id, the key it is listed under in `grounds`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct GroundId(pub String);

impl From<&str> for GroundId {
    fn from(id: &str) -> Self {
        GroundId(id.to_owned())
    }
}

/// A ground entry as authored. It inherits nothing (Decision 0078-1); the schema names it
/// by its glossary term (Decision 0105-2). `description` is required by serde and schema
/// alike; `traits` may be left out, but not given as `null`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Ground",
    description = "What a tile is made of, keyed by id in `grounds`."
)]
pub struct RawGround {
    /// A line describing the ground; truth-side, never shown as perceived.
    pub description: String,
    /// The traits the ground has, such as `short` and `green` for grass (Decision 0341-4).
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub traits: Vec<TraitId>,
}

/// A ground as the sim receives it: every trait it lists is registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedGround {
    /// A line describing the ground.
    pub description: String,
    /// The traits the ground has.
    pub traits: BTreeSet<TraitId>,
}

impl From<RawGround> for CheckedGround {
    fn from(raw: RawGround) -> Self {
        CheckedGround {
            description: raw.description,
            traits: raw.traits.into_iter().collect(),
        }
    }
}

/// Checks every raw ground against the checked `registry`; one listing a trait not
/// registered is left out and a dangling reference pushed at `traits[<index>]`.
pub fn check(
    grounds: BTreeMap<GroundId, Sourced<RawGround>>,
    registry: &TraitRegistry,
    errors: &mut Vec<ContentError>,
) -> BTreeMap<GroundId, CheckedGround> {
    let mut checked = BTreeMap::new();
    for (id, sourced) in grounds {
        let mut dangling = false;
        for (index, trait_id) in sourced.entry.traits.iter().enumerate() {
            if registry.get(trait_id).is_none() {
                dangling = true;
                errors.push(ContentError {
                    file: sourced.file.clone(),
                    json_path: JsonPath(format!("$.grounds.{}.traits[{index}]", id.0)),
                    kind: ContentErrorKind::DanglingReference {
                        id: trait_id.0.clone(),
                    },
                });
            }
        }
        if !dangling {
            checked.insert(id, CheckedGround::from(sourced.entry));
        }
    }
    checked
}
