//! What an actor is doing, as a snapshot writes it (Decision 0004-8): its repeated action,
//! the action it is partway through and its walking pace.

use abhelm_quantities::{Speed, Ticks};
use abhelm_storage::{ComponentRegistry, EntityId};
use serde::de::Error as _;
use serde::{Deserialize, Serialize};

use crate::action::{Action, RepeatAction, Underway, WalkingPace};
use crate::space::Direction;

use super::record::{EntityRecord, entity};

/// An [`Action`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ActionRecord {
    Wait { ticks: u64 },
    Step { direction: DirectionRecord },
    Slay { target: Option<EntityRecord> },
}

/// A [`Direction`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum DirectionRecord {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

/// Registers the components of an actor: the action it repeats, the one it is partway
/// through, and its pace.
pub(super) fn register_acting(
    registry: &mut ComponentRegistry<serde_json::Value, serde_json::Error>,
) {
    registry.register::<RepeatAction>(
        "repeat_action",
        |repeat| serde_json::to_value(ActionRecord::from(repeat.0)),
        |value| action(value).map(RepeatAction),
    );
    registry.register::<Underway>(
        "underway",
        |underway| serde_json::to_value(ActionRecord::from(underway.0)),
        |value| action(value).map(Underway),
    );
    registry.register::<WalkingPace>(
        "walking_pace",
        |pace| serde_json::to_value(pace.0.0),
        |value| serde_json::from_value::<f64>(value).map(|pace| WalkingPace(Speed(pace))),
    );
}

/// The action a snapshot wrote as `value`; an error for a slay naming an id no entity can
/// have.
fn action(value: serde_json::Value) -> Result<Action, serde_json::Error> {
    Ok(match serde_json::from_value::<ActionRecord>(value)? {
        ActionRecord::Wait { ticks } => Action::Wait(Ticks(ticks)),
        ActionRecord::Step { direction } => Action::Step(direction.into()),
        ActionRecord::Slay { target } => Action::Slay(
            target
                .map(entity)
                .transpose()
                .map_err(serde_json::Error::custom)?,
        ),
    })
}

impl From<Action> for ActionRecord {
    fn from(action: Action) -> Self {
        match action {
            Action::Wait(Ticks(ticks)) => ActionRecord::Wait { ticks },
            Action::Step(direction) => ActionRecord::Step {
                direction: direction.into(),
            },
            Action::Slay(target) => ActionRecord::Slay {
                target: target.map(EntityId::to_bits),
            },
        }
    }
}

impl From<Direction> for DirectionRecord {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::North => DirectionRecord::North,
            Direction::NorthEast => DirectionRecord::NorthEast,
            Direction::East => DirectionRecord::East,
            Direction::SouthEast => DirectionRecord::SouthEast,
            Direction::South => DirectionRecord::South,
            Direction::SouthWest => DirectionRecord::SouthWest,
            Direction::West => DirectionRecord::West,
            Direction::NorthWest => DirectionRecord::NorthWest,
        }
    }
}

impl From<DirectionRecord> for Direction {
    fn from(record: DirectionRecord) -> Self {
        match record {
            DirectionRecord::North => Direction::North,
            DirectionRecord::NorthEast => Direction::NorthEast,
            DirectionRecord::East => Direction::East,
            DirectionRecord::SouthEast => Direction::SouthEast,
            DirectionRecord::South => Direction::South,
            DirectionRecord::SouthWest => Direction::SouthWest,
            DirectionRecord::West => Direction::West,
            DirectionRecord::NorthWest => Direction::NorthWest,
        }
    }
}
