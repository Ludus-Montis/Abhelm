//! Body plans: the parts a creature entry names by reference (Decisions 0078-1, 0078-3).
//!
//! A plan is a list of parts, each with a part kind, the part it is inside of, and the
//! senses that can reveal it. A creature names one plan; the sim copies it at spawn.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::Sourced;
use crate::traits::Sense;

/// A body plan's id, the key it is listed under in `body_plans`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct BodyPlanId(pub String);

impl From<&str> for BodyPlanId {
    fn from(id: &str) -> Self {
        BodyPlanId(id.to_owned())
    }
}

/// A part's id, the key it is listed under in its plan's `parts`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct PartId(pub String);

impl From<&str> for PartId {
    fn from(id: &str) -> Self {
        PartId(id.to_owned())
    }
}

/// What kind of part a part is: a closed enum that grows with the anatomy slice (#81). A
/// kind content names that isn't here fails the load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    /// A head.
    Head,
    /// A torso: the trunk the other parts hang from or sit inside.
    Torso,
    /// A leg.
    Leg,
    /// A tail.
    Tail,
    /// A heart.
    Heart,
}

impl PartKind {
    /// Its key, as content writes it and the sim holds it (`leg`, `heart`).
    pub fn key(self) -> &'static str {
        match self {
            PartKind::Head => "head",
            PartKind::Torso => "torso",
            PartKind::Leg => "leg",
            PartKind::Tail => "tail",
            PartKind::Heart => "heart",
        }
    }
}

/// A part as authored. `kind` is required by serde and schema alike; `inside` and
/// `revealed_by` may be left out, but not given as `null`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Part",
    description = "A node of a body plan, keyed by id in the plan's `parts`."
)]
pub struct RawPart {
    /// The part's kind.
    pub kind: PartKind,
    /// The part of the same plan this one is inside of, if any.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub inside: Option<PartId>,
    /// The senses that can reveal the part; none means only knowledge can supply it.
    #[serde(default)]
    pub revealed_by: BTreeSet<Sense>,
}

/// A body plan entry as authored. It inherits nothing (Decision 0078-1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "BodyPlan",
    description = "The parts a creature is made of, keyed by id in `body_plans`."
)]
pub struct RawBodyPlan {
    /// The plan's parts, by id.
    pub parts: BTreeMap<PartId, RawPart>,
}

/// A part as the sim receives it: its `inside` names a part of the same plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedPart {
    /// The part's kind.
    pub kind: PartKind,
    /// The part of the same plan this one is inside of, if any.
    pub inside: Option<PartId>,
    /// The senses that can reveal the part.
    pub revealed_by: BTreeSet<Sense>,
}

/// A body plan as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedBodyPlan {
    /// The plan's parts, by id.
    pub parts: BTreeMap<PartId, CheckedPart>,
}

/// Reads a field that may be left out but not given as `null`: with `#[serde(default)]`,
/// a missing field is `None` and a present one must be a `T`.
pub(crate) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// Checks every raw plan; a plan with a part `inside` a part not in it is left out and a
/// dangling reference pushed at that `inside`. An `inside` chain is not checked for cycles
/// (a part inside itself loads), so code that walks `inside` upwards must bound the walk.
pub fn check(
    plans: BTreeMap<BodyPlanId, Sourced<RawBodyPlan>>,
    errors: &mut Vec<ContentError>,
) -> BTreeMap<BodyPlanId, CheckedBodyPlan> {
    let mut checked = BTreeMap::new();
    for (id, sourced) in plans {
        let parts = &sourced.entry.parts;
        let mut dangling = false;
        for (part_id, part) in parts {
            let Some(inside) = &part.inside else { continue };
            if !parts.contains_key(inside) {
                dangling = true;
                errors.push(ContentError {
                    file: sourced.file.clone(),
                    json_path: JsonPath(format!(
                        "$.body_plans.{}.parts.{}.inside",
                        id.0, part_id.0
                    )),
                    kind: ContentErrorKind::DanglingReference {
                        id: inside.0.clone(),
                    },
                });
            }
        }
        if !dangling {
            let parts = sourced
                .entry
                .parts
                .into_iter()
                .map(|(part_id, part)| (part_id, CheckedPart::from(part)))
                .collect();
            checked.insert(id, CheckedBodyPlan { parts });
        }
    }
    checked
}

impl From<RawPart> for CheckedPart {
    fn from(raw: RawPart) -> Self {
        CheckedPart {
            kind: raw.kind,
            inside: raw.inside,
            revealed_by: raw.revealed_by,
        }
    }
}
