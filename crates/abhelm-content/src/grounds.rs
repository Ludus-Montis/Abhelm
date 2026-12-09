//! Grounds: what a tile is made of (`grass`, `brush`, `tree`, `camp`), each a content
//! entry, so a new ground needs no code (Decision 0137-4).

use schemars::JsonSchema;
use serde::Deserialize;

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
/// alike, so a ground needs no checking beyond the raw stage.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Ground",
    description = "What a tile is made of, keyed by id in `grounds`."
)]
pub struct RawGround {
    /// A line describing the ground.
    pub description: String,
}

/// A ground as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedGround {
    /// A line describing the ground.
    pub description: String,
}

impl From<RawGround> for CheckedGround {
    fn from(raw: RawGround) -> Self {
        CheckedGround {
            description: raw.description,
        }
    }
}
