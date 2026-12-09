//! Stage 1, raw: each file deserialised strictly, its entries gathered by id.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use abhelm_quantities::{Length, Seconds};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::body_plans::{BodyPlanId, RawBodyPlan, present};
use crate::classifications::{ClassificationId, RawClassification};
use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::file::ContentFile;
use crate::grounds::{GroundId, RawGround};
use crate::traits::{RawTrait, TraitId, TraitSet};

/// A creature entry's id, the key it is listed under in `creatures`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct CreatureId(pub String);

impl From<&str> for CreatureId {
    fn from(id: &str) -> Self {
        CreatureId(id.to_owned())
    }
}

/// A duration in seconds as authored: [`Seconds`], read from a JSON number.
///
/// Its own type lets a raw field be a plain `Option`, which serde reads as `None` when the
/// field is missing, with no `#[serde(default)]` to make the schema call it optional.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(from = "f64")]
pub struct RawSeconds(pub Seconds);

impl From<f64> for RawSeconds {
    fn from(seconds: f64) -> Self {
        RawSeconds(Seconds(seconds))
    }
}

/// A length in metres as authored: [`Length`], read from a JSON number.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(from = "f64")]
pub struct RawLength(pub Length);

impl From<f64> for RawLength {
    fn from(metres: f64) -> Self {
        RawLength(Length(metres))
    }
}

/// A creature entry as authored. It inherits nothing: every field it needs is its own
/// (Decision 0078-1). Fields are optional here so that the checked stage can report each
/// missing one at its own JSON path.
///
/// The schema describes the valid shape instead (Decisions 0105-1, 0105-4): each field the checked
/// stage requires is `required` and typed without `null` (`with`), and each duration is
/// above zero. It is named by its glossary term (Decision 0105-2).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    rename = "Creature",
    description = "A kind of living thing, keyed by id in `creatures`."
)]
pub struct RawCreature {
    /// A line describing the creature.
    #[schemars(required, with = "String")]
    pub description: Option<String>,
    /// The wind-up of the creature's action, in seconds.
    #[schemars(required, with = "f64", extend("exclusiveMinimum" = 0))]
    pub wind_up: Option<RawSeconds>,
    /// The recovery after the creature's action, in seconds.
    #[schemars(required, with = "f64", extend("exclusiveMinimum" = 0))]
    pub recovery: Option<RawSeconds>,
    /// The traits the creature lists, each at its level: kept as authored and expanded
    /// on demand (Decision 0078-2). A set: an id given twice is a load error. May be left
    /// out, but not given as `null`.
    #[serde(default)]
    pub traits: TraitSet,
    /// The body plan the creature is made from, by reference (Decision 0078-3). May be
    /// left out, but not given as `null`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "BodyPlanId")]
    pub body_plan: Option<BodyPlanId>,
    /// The creature's typical size, in metres. May be left out, but not given as `null`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "f64", extend("exclusiveMinimum" = 0))]
    pub size: Option<RawLength>,
}

/// One content file's shape: a section per kind of entry.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(
    title = "Content file",
    description = "One JSON file under `content/`: a section per kind of entry, each mapping ids to entries."
)]
pub(crate) struct RawContentFile {
    /// The schema this file is written against, for an editor without a mapping; the
    /// loader ignores it (Decision 0105-3).
    #[serde(default, rename = "$schema")]
    #[expect(dead_code, reason = "read by editors, not by the loader")]
    schema: String,
    /// The creature entries, by id.
    #[serde(default)]
    creatures: BTreeMap<CreatureId, RawCreature>,
    /// The trait entries, by id.
    #[serde(default)]
    traits: BTreeMap<TraitId, RawTrait>,
    /// The ground entries, by id.
    #[serde(default)]
    grounds: BTreeMap<GroundId, RawGround>,
    /// The body plan entries, by id.
    #[serde(default)]
    body_plans: BTreeMap<BodyPlanId, RawBodyPlan>,
    /// The classification entries, by id.
    #[serde(default)]
    classifications: BTreeMap<ClassificationId, RawClassification>,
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
    /// The ground entries.
    pub grounds: BTreeMap<GroundId, Sourced<RawGround>>,
    /// The body plan entries.
    pub body_plans: BTreeMap<BodyPlanId, Sourced<RawBodyPlan>>,
    /// The classification entries.
    pub classifications: BTreeMap<ClassificationId, Sourced<RawClassification>>,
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
    let grounds = raw
        .grounds
        .into_iter()
        .map(|(id, entry)| (id.0.clone(), id, entry));
    gather_section(&mut content.grounds, "grounds", file, grounds, errors);
    let body_plans = raw
        .body_plans
        .into_iter()
        .map(|(id, entry)| (id.0.clone(), id, entry));
    gather_section(
        &mut content.body_plans,
        "body_plans",
        file,
        body_plans,
        errors,
    );
    let classifications = raw
        .classifications
        .into_iter()
        .map(|(id, entry)| (id.0.clone(), id, entry));
    gather_section(
        &mut content.classifications,
        "classifications",
        file,
        classifications,
        errors,
    );
}

/// Gathers one section's entries, each given with its id's text, reporting an id already
/// gathered as a duplicate at `$.<section>.<id>`.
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
