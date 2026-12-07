//! Stage 1, raw: each file deserialised strictly, its entries gathered by id.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use abhelm_quantities::Seconds;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::file::ContentFile;
use crate::traits::{RawTrait, TraitId};

/// A creature entry's id, the key it is listed under in `creatures`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct CreatureId(pub String);

impl From<&str> for CreatureId {
    fn from(id: &str) -> Self {
        CreatureId(id.to_owned())
    }
}

/// A creature entry as authored. Every field may be left to its `parent` template.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawCreature {
    /// The template this entry inherits from, if any.
    #[serde(default)]
    pub parent: Option<CreatureId>,
    /// A line describing the creature.
    #[serde(default)]
    pub description: Option<String>,
    /// The wind-up of the creature's action.
    #[serde(default, deserialize_with = "seconds")]
    #[schemars(with = "Option<f64>")]
    pub wind_up: Option<Seconds>,
    /// The recovery after the creature's action.
    #[serde(default, deserialize_with = "seconds")]
    #[schemars(with = "Option<f64>")]
    pub recovery: Option<Seconds>,
}

impl RawCreature {
    /// This entry with `child`'s fields overriding it, as a template is overridden.
    #[must_use]
    pub fn overridden_by(self, child: &RawCreature) -> RawCreature {
        RawCreature {
            parent: child.parent.clone(),
            description: child.description.clone().or(self.description),
            wind_up: child.wind_up.or(self.wind_up),
            recovery: child.recovery.or(self.recovery),
        }
    }
}

fn seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Seconds>, D::Error> {
    Ok(Option::<f64>::deserialize(deserializer)?.map(Seconds))
}

/// One content file's shape: a section per kind of entry.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Content file")]
pub(crate) struct RawContentFile {
    /// The schema this file is written against, for editors; the loader ignores it.
    #[serde(default, rename = "$schema")]
    #[allow(dead_code, reason = "read by editors, not by the loader")]
    schema: Option<String>,
    /// The creature entries, by id.
    #[serde(default)]
    creatures: BTreeMap<CreatureId, RawCreature>,
    /// The trait entries, by id.
    #[serde(default)]
    traits: BTreeMap<TraitId, RawTrait>,
}

/// An entry, with the file it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Sourced<T> {
    /// The file the entry is defined in.
    pub file: PathBuf,
    /// The entry.
    pub entry: T,
}

/// Every raw entry of every file, by id.
#[derive(Debug, Default)]
pub struct RawContent {
    /// The creature entries.
    pub creatures: BTreeMap<CreatureId, Sourced<RawCreature>>,
    /// The trait entries.
    pub traits: BTreeMap<TraitId, Sourced<RawTrait>>,
}

/// Deserialises every file and gathers the entries by id.
///
/// Files are taken in path order, so the result and the errors don't depend on the order
/// given. An id defined twice is kept from the first file by path and reported in the other.
pub fn parse(files: &[ContentFile], errors: &mut Vec<ContentError>) -> RawContent {
    let mut by_path: Vec<&ContentFile> = files.iter().collect();
    by_path.sort_by(|left, right| left.path.cmp(&right.path));
    let mut content = RawContent::default();
    for file in by_path {
        match parse_file(file) {
            Ok(raw) => gather(&mut content, &file.path, raw, errors),
            Err(error) => errors.push(error),
        }
    }
    content
}

fn parse_file(file: &ContentFile) -> Result<RawContentFile, ContentError> {
    let mut deserializer = serde_json::Deserializer::from_str(&file.text);
    serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
        let path = error.path().to_string();
        let json_path = if path == "." {
            JsonPath::from("$")
        } else {
            JsonPath(format!("$.{path}"))
        };
        ContentError {
            file: file.path.clone(),
            json_path,
            kind: ContentErrorKind::Malformed {
                message: error.into_inner().to_string(),
            },
        }
    })
}

fn gather(
    content: &mut RawContent,
    file: &Path,
    raw: RawContentFile,
    errors: &mut Vec<ContentError>,
) {
    let creatures = raw
        .creatures
        .into_iter()
        .map(|(id, entry)| (id.0.clone(), id, entry));
    gather_section(&mut content.creatures, "creatures", file, creatures, errors);
    let traits = raw
        .traits
        .into_iter()
        .map(|(id, entry)| (id.0.clone(), id, entry));
    gather_section(&mut content.traits, "traits", file, traits, errors);
}

/// Gathers one section's entries, each given with its id's text, reporting an id
/// already gathered as a duplicate at `$.<section>.<id>`.
fn gather_section<Id: Ord, T>(
    gathered: &mut BTreeMap<Id, Sourced<T>>,
    section: &str,
    file: &Path,
    entries: impl Iterator<Item = (String, Id, T)>,
    errors: &mut Vec<ContentError>,
) {
    for (name, id, entry) in entries {
        if let Some(first) = gathered.get(&id) {
            errors.push(ContentError {
                file: file.to_path_buf(),
                json_path: JsonPath(format!("$.{section}.{name}")),
                kind: ContentErrorKind::DuplicateId {
                    other_file: first.file.clone(),
                },
            });
            continue;
        }
        let sourced = Sourced {
            file: file.to_path_buf(),
            entry,
        };
        gathered.insert(id, sourced);
    }
}
