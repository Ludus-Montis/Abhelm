//! Loads game content (Decision 0004-7).
//!
//! Loading is staged, and the sim sees only the last stage:
//! 1. **raw** ([`raw`]): each file deserialised, strictly (`deny_unknown_fields`);
//! 2. **flattened** ([`flatten`]): templates resolved, each entry's fields overriding its
//!    `parent`'s down the chain;
//! 3. **checked** ([`checked`]): every field present, seconds converted to ticks, and
//!    trait conferrals resolved and acyclic ([`traits`]).
//!
//! Every stage collects its errors, each with its file and JSON path, and [`load`] returns
//! them all at once. The result doesn't depend on the order the files are given in.

pub mod checked;
mod error;
mod file;
pub mod flatten;
pub mod raw;
pub mod schema;
pub mod traits;

pub use checked::{CheckedContent, CheckedCreature};
pub use error::{ContentError, ContentErrorKind, ContentErrors, JsonPath};
pub use file::ContentFile;
pub use raw::CreatureId;
pub use traits::{CheckedTrait, TraitId, TraitLevel, TraitRegistry, UnregisteredTrait};

/// Loads `files` through every stage into [`CheckedContent`].
///
/// # Errors
/// Every error from every stage, sorted by file and JSON path.
pub fn load(files: &[ContentFile]) -> Result<CheckedContent, ContentErrors> {
    let mut errors = Vec::new();
    let raw = raw::parse(files, &mut errors);
    let flattened = flatten::flatten(&raw.creatures, &mut errors);
    let mut checked = checked::check(flattened, &mut errors);
    checked.traits = traits::check(&raw.traits, &mut errors);
    if errors.is_empty() {
        return Ok(checked);
    }
    errors
        .sort_by(|left, right| (&left.file, &left.json_path).cmp(&(&right.file, &right.json_path)));
    Err(ContentErrors { errors })
}
