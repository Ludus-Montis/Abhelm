//! The scenario format (Decision 0026-1): interim JSON, `{ seed, actors, script, last_tick }`.
//! `actors` become content references once spawning from content lands.

use std::fmt;
use std::path::Path;

use abhelm_api::{AdvanceError, Command, CommandScript};
use abhelm_quantities::{Seconds, Tick, TickConversionError, Ticks};
use abhelm_sim::scheduler::TickOverflow;
use abhelm_sim::snapshot::SnapshotError;
use serde::{Deserialize, Serialize};

/// A seed, the starting actors and a command script, run headless.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// The run's seed.
    pub seed: u64,
    /// The actors in the starting world, created in this order.
    pub actors: Vec<ScenarioActor>,
    /// The commands for the controlled character, in tick order.
    pub script: Vec<ScriptEntry>,
    /// The tick the run ends on.
    pub last_tick: u64,
}

/// An actor in a scenario's starting world. Interim: it waits `wait` seconds, again and
/// again, until content spawns actors.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioActor {
    /// How long each of its waits lasts, in seconds.
    pub wait: f64,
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
}

impl Scenario {
    /// The scenario `json` holds.
    ///
    /// # Errors
    /// [`ScenarioError::Json`] if it isn't one.
    pub fn from_json(json: &str) -> Result<Scenario, ScenarioError> {
        serde_json::from_str(json).map_err(ScenarioError::Json)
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
    /// The JSON isn't a scenario.
    Json(serde_json::Error),
    /// A duration that can't become ticks.
    Duration(TickConversionError),
    /// An actor whose first action would end past the last tick.
    Spawn(TickOverflow),
    /// The port refused or failed an advance.
    Advance(AdvanceError),
    /// The end state can't be snapshotted.
    Snapshot(SnapshotError),
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScenarioError::Io(error) => error.fmt(formatter),
            ScenarioError::Json(error) => write!(formatter, "not a scenario: {error}"),
            ScenarioError::Duration(error) => write!(formatter, "a duration: {error}"),
            ScenarioError::Spawn(overflow) => write!(formatter, "an actor: {overflow}"),
            ScenarioError::Advance(error) => write!(formatter, "the run: {error}"),
            ScenarioError::Snapshot(error) => write!(formatter, "the end snapshot: {error}"),
        }
    }
}

impl std::error::Error for ScenarioError {}
