//! Classifications: forms a creature fits (`quadruped`, `reptile`), each a predicate as
//! data (Decision 0078-3). A classification lists the traits a creature must hold and the
//! part kinds its body must have, each with an exact count. It is never held: [`fits`]
//! derives it from a creature's traits and parts. Near misses wait for #81.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::body_plans::PartKind;
use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::Sourced;
use crate::traits::{TraitId, TraitLevel, TraitRegistry};

/// A classification's id, the key it is listed under in `classifications`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ClassificationId(pub String);

impl From<&str> for ClassificationId {
    fn from(id: &str) -> Self {
        ClassificationId(id.to_owned())
    }
}

/// A classification entry as authored. It inherits nothing (Decision 0078-1).
/// `description` is required by serde and schema alike; `traits` and `parts` may be left
/// out, but not given as `null`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Classification",
    description = "A form a creature fits, derived from its traits and parts, keyed by id in `classifications`."
)]
pub struct RawClassification {
    /// A line describing the classification.
    pub description: String,
    /// The traits a creature must hold, at any level.
    #[serde(default)]
    #[schemars(with = "Vec<String>")]
    pub traits: Vec<TraitId>,
    /// The part kinds a creature's body must have, each with its exact count; a count of 0
    /// means the body has none of that kind.
    #[serde(default)]
    pub parts: BTreeMap<PartKind, u32>,
}

/// A classification as the sim receives it: every trait it requires is registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedClassification {
    /// A line describing the classification.
    pub description: String,
    /// The traits a creature must hold, at any level.
    pub traits: BTreeSet<TraitId>,
    /// The part kinds a creature's body must have, each with its exact count.
    pub parts: BTreeMap<PartKind, u32>,
}

/// Whether a creature holding `traits` (its expanded set) with a body of `parts` fits
/// `classification`: it holds every required trait, and has exactly the required count of
/// each required part kind. Part kinds the classification doesn't name are free.
pub fn fits(
    classification: &CheckedClassification,
    traits: &BTreeMap<TraitId, TraitLevel>,
    parts: impl IntoIterator<Item = PartKind>,
) -> bool {
    if !classification
        .traits
        .iter()
        .all(|id| traits.contains_key(id))
    {
        return false;
    }
    let mut counts: BTreeMap<PartKind, u32> = BTreeMap::new();
    for kind in parts {
        *counts.entry(kind).or_default() += 1;
    }
    classification
        .parts
        .iter()
        .all(|(kind, count)| counts.get(kind).copied().unwrap_or(0) == *count)
}

/// Checks every raw classification against the checked `traits`; one requiring a trait
/// not registered is left out and a dangling reference pushed at `traits[<index>]`.
pub fn check(
    classifications: BTreeMap<ClassificationId, Sourced<RawClassification>>,
    registry: &TraitRegistry,
    errors: &mut Vec<ContentError>,
) -> BTreeMap<ClassificationId, CheckedClassification> {
    let mut checked = BTreeMap::new();
    for (id, sourced) in classifications {
        let mut dangling = false;
        for (index, trait_id) in sourced.entry.traits.iter().enumerate() {
            if registry.get(trait_id).is_none() {
                dangling = true;
                errors.push(ContentError {
                    file: sourced.file.clone(),
                    json_path: JsonPath(format!("$.classifications.{}.traits[{index}]", id.0)),
                    kind: ContentErrorKind::DanglingReference {
                        id: trait_id.0.clone(),
                    },
                });
            }
        }
        if !dangling {
            checked.insert(id, CheckedClassification::from(sourced.entry));
        }
    }
    checked
}

impl From<RawClassification> for CheckedClassification {
    fn from(raw: RawClassification) -> Self {
        CheckedClassification {
            description: raw.description,
            traits: raw.traits.into_iter().collect(),
            parts: raw.parts,
        }
    }
}
