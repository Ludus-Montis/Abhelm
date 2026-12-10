//! A scenario's actors from content (spec 0004 step 11a, Decisions 0078-1, 0078-2, 0044-1):
//! each actor names a creature entry, and spawns with that entry's listed traits, which the
//! sim expands through the content's trait registry.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use abhelm_content::{CheckedContent, CheckedCreature, ContentFile, load};
use abhelm_quantities::Ticks;
use abhelm_sim::action::Action;
use abhelm_sim::body::Body;
use abhelm_sim::space::TilePosition;
use abhelm_sim::traits::{TraitId, TraitLevel};

use crate::body_copy::copied_body;
use crate::scenario::{ScenarioActor, ScenarioError};

/// Every content file under `directory`, at any depth, loaded and checked.
///
/// # Errors
/// [`ScenarioError::Io`] if a file or directory can't be read, [`ScenarioError::Content`]
/// with every error the load found.
pub fn load_content(directory: &Path) -> Result<CheckedContent, ScenarioError> {
    let mut paths = Vec::new();
    json_files(directory, &mut paths)?;
    let files = paths
        .into_iter()
        .map(ContentFile::read)
        .collect::<Result<Vec<_>, _>>()
        .map_err(ScenarioError::Io)?;
    load(&files).map_err(ScenarioError::Content)
}

/// The `.json` files under `directory`, at any depth. The load doesn't depend on their order.
fn json_files(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<(), ScenarioError> {
    for entry in std::fs::read_dir(directory).map_err(ScenarioError::Io)? {
        let path = entry.map_err(ScenarioError::Io)?.path();
        if path.is_dir() {
            json_files(&path, paths)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }
    Ok(())
}

/// A scenario actor resolved against content: what it lists, what it repeats, and its body.
pub(crate) struct ResolvedActor {
    /// The traits its creature entry lists; the sim expands them at spawn.
    pub listed: BTreeMap<TraitId, TraitLevel>,
    /// What it does again and again.
    pub repeat: Action,
    /// The tile it starts on.
    pub position: TilePosition,
    /// A copy of its plan and its size, if its entry has either.
    pub body: Option<Body>,
}

/// Resolves every one of `actors` against `content`, before anything spawns, so an unknown
/// creature spawns nothing.
///
/// # Errors
/// [`ScenarioError::UnknownCreature`] or [`ScenarioError::RepeatTooLong`], for the first
/// actor that has one.
pub(crate) fn resolve_actors(
    actors: &[ScenarioActor],
    content: &CheckedContent,
) -> Result<Vec<ResolvedActor>, ScenarioError> {
    actors
        .iter()
        .map(|actor| {
            let creature = content
                .creatures
                .get(&actor.creature)
                .ok_or_else(|| ScenarioError::UnknownCreature(actor.creature.clone()))?;
            Ok(ResolvedActor {
                listed: creature.traits.clone(),
                repeat: repeat(actor, creature)?,
                position: actor.position.into(),
                body: copied_body(creature, content),
            })
        })
        .collect()
}

/// What a creature does again and again: waits its wind-up plus its recovery (the owner,
/// on #132: content is the truth for its timing).
fn repeat(actor: &ScenarioActor, creature: &CheckedCreature) -> Result<Action, ScenarioError> {
    creature
        .wind_up
        .0
        .checked_add(creature.recovery.0)
        .map(|ticks| Action::Wait(Ticks(ticks)))
        .ok_or_else(|| ScenarioError::RepeatTooLong(actor.creature.clone()))
}
