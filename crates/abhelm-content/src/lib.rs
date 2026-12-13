//! Loads game content (Decisions 0004-7, 0078-1).
//!
//! Loading is staged, and the sim sees only the last stage:
//! 1. **raw** ([`raw`]): each file deserialised, strictly (`deny_unknown_fields`);
//! 2. **checked** ([`checked`]): every required field present, seconds converted to ticks,
//!    trait conferrals resolved and acyclic ([`traits`]), every listed trait registered;
//!    every body plan's `inside` names a part of the plan ([`body_plans`]), every named
//!    body plan exists; every trait a classification requires is registered
//!    ([`classifications`]), and every trait a ground lists ([`grounds`]).
//!
//! Entries compose by reference and inherit nothing: there is no `parent` and no template
//! (Decision 0078-1). Every stage collects its errors, each with its file and JSON path,
//! and [`load`] returns them all at once. The result doesn't depend on the order the files
//! are given in.

pub mod body_plans;
pub mod checked;
pub mod classifications;
mod error;
mod file;
pub mod grounds;
pub mod raw;
pub mod schema;
pub mod traits;

pub use body_plans::{BodyPlanId, CheckedBodyPlan, CheckedPart, PartId, PartKind};
pub use checked::{CheckedContent, CheckedCreature};
pub use classifications::{CheckedClassification, ClassificationId, fits};
pub use error::{ContentError, ContentErrorKind, ContentErrors, JsonPath};
pub use file::ContentFile;
pub use grounds::{CheckedGround, GroundId};
pub use raw::CreatureId;
pub use traits::{CheckedTrait, Sense, TraitId, TraitLevel, TraitRegistry, UnregisteredTrait};

/// Loads `files` through every stage into [`CheckedContent`].
///
/// # Errors
/// Every error from every stage, sorted by file and JSON path.
pub fn load(files: &[ContentFile]) -> Result<CheckedContent, ContentErrors> {
    let mut errors = Vec::new();
    let raw = raw::parse(files, &mut errors);
    let traits = traits::check(&raw.traits, &mut errors);
    let checked = checked::check(raw, traits, &mut errors);
    if errors.is_empty() {
        return Ok(checked);
    }
    errors
        .sort_by(|left, right| (&left.file, &left.json_path).cmp(&(&right.file, &right.json_path)));
    Err(ContentErrors { errors })
}
