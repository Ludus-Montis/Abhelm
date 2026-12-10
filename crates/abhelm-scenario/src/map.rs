//! A scenario's detail map and its actors' positions (spec 0137 step 4, Decision 0137-4):
//! rows of ground keys and a tile size; the character and each actor on a tile of it.

use abhelm_content::{CheckedContent, GroundId};
use abhelm_quantities::Length;
use abhelm_sim::space::{self, DetailMap, TilePosition};
use serde::Deserialize;

use crate::scenario::{Scenario, ScenarioError};

/// The detail map as a scenario writes it.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioMap {
    /// The length of a tile's side, in metres.
    pub tile_size: f64,
    /// Ground keys from content, north row first, each row west to east.
    pub rows: Vec<Vec<GroundId>>,
}

/// A tile as a scenario writes it: `x` west to east, `y` north to south, from 0.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioPosition {
    /// Column, from the west edge.
    pub x: u32,
    /// Row, from the north edge.
    pub y: u32,
}

impl From<ScenarioPosition> for TilePosition {
    fn from(position: ScenarioPosition) -> Self {
        TilePosition {
            x: position.x,
            y: position.y,
        }
    }
}

impl Scenario {
    /// The sim's detail map for this scenario.
    ///
    /// # Errors
    /// [`ScenarioError::DetailMap`] for ragged rows or a tile size that isn't a length.
    pub fn detail_map(&self) -> Result<DetailMap, ScenarioError> {
        let rows = self
            .map
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|ground| space::GroundId(ground.0.clone()))
                    .collect()
            })
            .collect();
        DetailMap::from_rows(rows, Length(self.map.tile_size)).map_err(ScenarioError::DetailMap)
    }

    /// Checks, before anything else reads the scenario, that its map is one and that the
    /// character and every actor stand on it.
    ///
    /// # Errors
    /// [`ScenarioError::DetailMap`], [`ScenarioError::CharacterOffMap`], or
    /// [`ScenarioError::OffMap`] for the first actor off it.
    pub(crate) fn check_map(&self) -> Result<(), ScenarioError> {
        let map = self.detail_map()?;
        let character = self.character.position;
        if map.ground(character.into()).is_none() {
            return Err(ScenarioError::CharacterOffMap(character));
        }
        for (actor, placed) in self.actors.iter().enumerate() {
            if map.ground(placed.position.into()).is_none() {
                return Err(ScenarioError::OffMap {
                    actor,
                    creature: placed.creature.clone(),
                    position: placed.position,
                });
            }
        }
        Ok(())
    }
}

/// Checks that `content` holds every ground `map` names.
///
/// # Errors
/// [`ScenarioError::UnknownGround`] for the first it doesn't, row by row.
pub(crate) fn check_grounds(
    map: &ScenarioMap,
    content: &CheckedContent,
) -> Result<(), ScenarioError> {
    match map
        .rows
        .iter()
        .flatten()
        .find(|ground| !content.grounds.contains_key(*ground))
    {
        Some(missing) => Err(ScenarioError::UnknownGround(missing.clone())),
        None => Ok(()),
    }
}
