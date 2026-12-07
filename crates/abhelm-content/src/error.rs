//! Content errors: what went wrong, in which file, at which JSON path.

use std::fmt;
use std::path::PathBuf;

use abhelm_quantities::TickConversionError;

use crate::raw::CreatureId;
use crate::traits::TraitId;

/// A location inside a JSON document, as `$.creatures.grey_wolf.wind_up`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct JsonPath(pub String);

impl From<&str> for JsonPath {
    fn from(path: &str) -> Self {
        JsonPath(path.to_owned())
    }
}

impl JsonPath {
    /// The path of a field of the creature `id`.
    pub(crate) fn creature_field(id: &CreatureId, field: &str) -> JsonPath {
        JsonPath(format!("$.creatures.{}.{field}", id.0))
    }

    /// The path of a field of the trait `id`.
    pub(crate) fn trait_field(id: &TraitId, field: &str) -> JsonPath {
        JsonPath(format!("$.traits.{}.{field}", id.0))
    }
}

impl fmt::Display for JsonPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// What is wrong with a piece of content.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentErrorKind {
    /// Not valid JSON, or not the content's shape (an unknown field, a wrong type).
    Malformed {
        /// The parser's description.
        message: String,
    },
    /// The same id is defined in two places.
    DuplicateId {
        /// The other file that defines it.
        other_file: PathBuf,
    },
    /// A reference names an entry that doesn't exist.
    DanglingReference {
        /// The id named.
        id: String,
    },
    /// A template chain leads back to itself; the first id is repeated at the end.
    TemplateCycle {
        /// The chain, as `a → b → a`.
        cycle: Vec<CreatureId>,
    },
    /// A chain of conferrals leads back to its trait; the first id is repeated at the end.
    TraitCycle {
        /// The chain, as `a → b → a`.
        cycle: Vec<TraitId>,
    },
    /// A field neither the entry nor any template in its chain gives.
    MissingField,
    /// A duration in seconds that can't become ticks.
    TickConversion(TickConversionError),
}

/// One content error, with the file and JSON path it is at.
#[derive(Debug, Clone, PartialEq)]
pub struct ContentError {
    /// The file the error is in.
    pub file: PathBuf,
    /// Where in that file.
    pub json_path: JsonPath,
    /// What is wrong.
    pub kind: ContentErrorKind,
}

impl fmt::Display for ContentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}: ", self.file.display(), self.json_path)?;
        match &self.kind {
            ContentErrorKind::Malformed { message } => formatter.write_str(message),
            ContentErrorKind::DuplicateId { other_file } => {
                write!(formatter, "also defined in {}", other_file.display())
            }
            ContentErrorKind::DanglingReference { id } => write!(formatter, "no entry `{id}`"),
            ContentErrorKind::TemplateCycle { cycle } => {
                let ids: Vec<&str> = cycle.iter().map(|id| id.0.as_str()).collect();
                write!(formatter, "template cycle {}", ids.join(" → "))
            }
            ContentErrorKind::TraitCycle { cycle } => {
                let ids: Vec<&str> = cycle.iter().map(|id| id.0.as_str()).collect();
                write!(formatter, "trait conferral cycle {}", ids.join(" → "))
            }
            ContentErrorKind::MissingField => {
                formatter.write_str("missing, and no template in the chain gives it")
            }
            ContentErrorKind::TickConversion(error) => error.fmt(formatter),
        }
    }
}

/// Every error a load found, sorted by file and JSON path.
#[derive(Debug, Clone, PartialEq)]
pub struct ContentErrors {
    /// The errors, sorted.
    pub errors: Vec<ContentError>,
}

impl fmt::Display for ContentErrors {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for error in &self.errors {
            writeln!(formatter, "{error}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ContentErrors {}
