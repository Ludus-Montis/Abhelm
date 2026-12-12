//! The scenario format (Decision 0026-1): JSON,
//! `{ seed, map, character, actors, knowledge, script, last_tick }`.
//! Each actor is a content reference on a tile, `{ "creature": <id>, "position": { x, y } }`
//! (spec 0004 step 11a, spec 0137 step 4). The controlled character stands on
//! `character.position` (spec 0137 step 6a).

use std::fmt;
use std::path::{Path, PathBuf};

use abhelm_api::{AdvanceError, Command, CommandScript, Direction};
use abhelm_content::{ContentErrors, CreatureId, GroundId};
use abhelm_quantities::{Seconds, Tick, TickConversionError, Ticks};
use abhelm_sim::sim::SpawnError;
use abhelm_sim::snapshot::SnapshotError;
use abhelm_sim::space::{DetailMapError, PlaceError};
use serde::{Deserialize, Serialize};

use crate::knowledge::{KnowledgeError, ScenarioFact};
use crate::map::{ScenarioMap, ScenarioPosition};

/// A seed, the starting actors and a command script, run headless.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// The run's seed.
    pub seed: u64,
    /// The detail map the run is on.
    pub map: ScenarioMap,
    /// The controlled character.
    pub character: ScenarioCharacter,
    /// The actors in the starting world, created in this order.
    pub actors: Vec<ScenarioActor>,
    /// The controlled character's held facts (Decision 0137-5); none if left out.
    #[serde(default)]
    pub knowledge: Vec<ScenarioFact>,
    /// The commands for the controlled character, in tick order.
    pub script: Vec<ScriptEntry>,
    /// The behaviours this scenario shows, each `NNNN/id` (spec 0275 step 2). The capture
    /// checks them; the runner ignores them.
    #[serde(default)]
    pub shows: Vec<String>,
    /// The tick the run ends on.
    pub last_tick: u64,
}

/// An actor in a scenario's starting world: a creature from content, by reference
/// (Decision 0078-1), on a tile. It spawns with its listed traits expanded.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioActor {
    /// The creature entry it is spawned from.
    pub creature: CreatureId,
    /// The tile it starts on.
    pub position: ScenarioPosition,
}

/// The controlled character as a scenario writes it.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioCharacter {
    /// The tile it starts on.
    pub position: ScenarioPosition,
    /// How far it sees, in metres (spec 0137 step 8); 0, its own tile only, if left out.
    #[serde(default)]
    pub sight_range: f64,
    /// How fast it walks, in metres per second (spec 0341 step 1); without one it cannot step.
    #[serde(default)]
    pub walking_pace: Option<f64>,
}

/// One command of a scenario's script and the tick it is given at.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScriptEntry {
    /// When the command is given.
    pub tick: u64,
    /// What the controlled character is asked to do.
    pub command: ScenarioCommand,
}

/// A command as a scenario writes it, with durations in seconds.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ScenarioCommand {
    /// Wait this many seconds.
    Wait(f64),
    /// Step one tile in this direction.
    Move(ScenarioDirection),
}

/// A direction a scenario's character steps, as the scenario writes it.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioDirection {
    /// Toward row 0.
    North,
    /// Up and to the right.
    NorthEast,
    /// To the right.
    East,
    /// Down and to the right.
    SouthEast,
    /// Down.
    South,
    /// Down and to the left.
    SouthWest,
    /// To the left.
    West,
    /// Up and to the left.
    NorthWest,
}

impl From<ScenarioDirection> for Direction {
    fn from(direction: ScenarioDirection) -> Self {
        match direction {
            ScenarioDirection::North => Direction::North,
            ScenarioDirection::NorthEast => Direction::NorthEast,
            ScenarioDirection::East => Direction::East,
            ScenarioDirection::SouthEast => Direction::SouthEast,
            ScenarioDirection::South => Direction::South,
            ScenarioDirection::SouthWest => Direction::SouthWest,
            ScenarioDirection::West => Direction::West,
            ScenarioDirection::NorthWest => Direction::NorthWest,
        }
    }
}

impl Scenario {
    /// The scenario `json` holds, its map checked and every actor on it.
    ///
    /// # Errors
    /// [`ScenarioError::Json`] if it isn't one, [`ScenarioError::DetailMap`] for a map that
    /// isn't one, [`ScenarioError::CharacterOffMap`] or [`ScenarioError::OffMap`] for the
    /// character or an actor off it.
    pub fn from_json(json: &str) -> Result<Scenario, ScenarioError> {
        let scenario: Scenario = serde_json::from_str(json).map_err(ScenarioError::Json)?;
        scenario.check_map()?;
        Ok(scenario)
    }

    /// The scenario in the file at `path`.
    ///
    /// # Errors
    /// [`ScenarioError::Io`] if it can't be read, [`ScenarioError::Json`] if it isn't one.
    pub fn load(path: &Path) -> Result<Scenario, ScenarioError> {
        let json = std::fs::read_to_string(path).map_err(ScenarioError::Io)?;
        Scenario::from_json(&json)
    }

    /// The same scenario with its actors created in reverse order: the swapped-order trial.
    #[must_use]
    pub fn with_actors_reversed(&self) -> Scenario {
        let mut reversed = self.clone();
        reversed.actors.reverse();
        reversed
    }

    /// The script as the port's command script.
    ///
    /// # Errors
    /// [`ScenarioError::Duration`] for a duration that can't become ticks.
    pub fn command_script(&self) -> Result<CommandScript, ScenarioError> {
        let entries = self
            .script
            .iter()
            .map(|entry| {
                let command = match entry.command {
                    ScenarioCommand::Wait(seconds) => Command::Wait(ticks(seconds)?),
                    ScenarioCommand::Move(direction) => Command::Move(direction.into()),
                };
                Ok((Tick(entry.tick), command))
            })
            .collect::<Result<_, ScenarioError>>()?;
        Ok(CommandScript { entries })
    }
}

/// `seconds` as sim time.
pub(crate) fn ticks(seconds: f64) -> Result<Ticks, ScenarioError> {
    Ticks::try_from_seconds(Seconds(seconds)).map_err(ScenarioError::Duration)
}

/// A scenario that can't be loaded, run or recorded.
#[derive(Debug)]
pub enum ScenarioError {
    /// The file can't be read or the record can't be written.
    Io(std::io::Error),
    /// Neither the executable's folder nor the working directory holds a `content/`.
    NoContent {
        /// The folder beside the executable.
        exe_dir: PathBuf,
        /// The working directory.
        working_dir: PathBuf,
    },
    /// The JSON isn't a scenario.
    Json(serde_json::Error),
    /// A duration that can't become ticks.
    Duration(TickConversionError),
    /// The content doesn't load; every error it found.
    Content(ContentErrors),
    /// The map isn't a detail map.
    DetailMap(DetailMapError),
    /// An actor stands off the map.
    OffMap {
        /// Its place in `actors`, from 0.
        actor: usize,
        /// Its creature.
        creature: CreatureId,
        /// Where it was put.
        position: ScenarioPosition,
    },
    /// The controlled character stands off the map, here.
    CharacterOffMap(ScenarioPosition),
    /// The map names a ground the content doesn't hold.
    UnknownGround(GroundId),
    /// The sim refused a placement.
    Place(PlaceError),
    /// An actor references a creature the content doesn't hold.
    UnknownCreature(CreatureId),
    /// A creature whose wind-up plus recovery passes the last tick.
    RepeatTooLong(CreatureId),
    /// A held fact the content doesn't support, or nowhere to hold it.
    Knowledge(KnowledgeError),
    /// The sim refused a spawn.
    Spawn(SpawnError),
    /// The port refused or failed an advance.
    Advance(AdvanceError),
    /// The end state can't be snapshotted.
    Snapshot(SnapshotError),
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScenarioError::Io(error) => error.fmt(formatter),
            ScenarioError::NoContent {
                exe_dir,
                working_dir,
            } => no_content(formatter, exe_dir, working_dir),
            ScenarioError::Json(error) => write!(formatter, "not a scenario: {error}"),
            ScenarioError::Duration(error) => write!(formatter, "a duration: {error}"),
            ScenarioError::Content(errors) => write!(formatter, "the content: {errors}"),
            ScenarioError::DetailMap(error) => write!(formatter, "the map: {error}"),
            ScenarioError::OffMap {
                actor,
                creature,
                position,
            } => write!(
                formatter,
                "actor {actor} (`{}`): ({}, {}) is off the map",
                creature.0, position.x, position.y
            ),
            ScenarioError::CharacterOffMap(position) => write!(
                formatter,
                "the character: ({}, {}) is off the map",
                position.x, position.y
            ),
            ScenarioError::UnknownGround(id) => {
                write!(formatter, "the map: no ground `{}` in content", id.0)
            }
            ScenarioError::Place(refused) => write!(formatter, "an actor: {refused}"),
            ScenarioError::UnknownCreature(id) => {
                write!(formatter, "an actor: no creature `{}` in content", id.0)
            }
            ScenarioError::RepeatTooLong(id) => {
                write!(formatter, "`{}`: wind-up plus recovery is too long", id.0)
            }
            ScenarioError::Knowledge(error) => write!(formatter, "the knowledge: {error}"),
            ScenarioError::Spawn(refused) => write!(formatter, "an actor: {refused}"),
            ScenarioError::Advance(error) => write!(formatter, "the run: {error}"),
            ScenarioError::Snapshot(error) => write!(formatter, "the end snapshot: {error}"),
        }
    }
}

/// The message for a missing `content/`, naming both folders looked in.
fn no_content(
    formatter: &mut fmt::Formatter<'_>,
    exe_dir: &Path,
    working_dir: &Path,
) -> fmt::Result {
    write!(
        formatter,
        "no content/ beside the executable ({}) or in the working directory ({})",
        exe_dir.display(),
        working_dir.display()
    )
}

impl std::error::Error for ScenarioError {}
