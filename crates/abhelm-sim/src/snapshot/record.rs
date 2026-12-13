//! The sim's own serde types for a snapshot (Decision 0004-8): plain numbers and tags, so the
//! format depends on neither the storage library nor the in-memory types.

use std::collections::BTreeMap;

use abhelm_quantities::{Speed, Tick, Ticks};
use abhelm_storage::{ComponentRegistry, EntityId};
use abhelm_traits::{TraitId, TraitLevel};
use serde::{Deserialize, Serialize};

use crate::action::{Action, RepeatAction, Underway, WalkingPace};
use crate::body::Body;
use crate::event_log::{LoggedEvent, WorldEvent};
use crate::mind::Knowledge;
use crate::space::{Direction, TilePosition};
use crate::traits::Traits;

use super::SnapshotError;
use super::body_record::{BodyRecord, body, body_record};
use super::mind_record::{KnowledgeRecord, knowledge, knowledge_record};

/// An entity id as a snapshot writes it ([`EntityId::to_bits`]).
pub type EntityRecord = u64;

/// One component in a snapshot: whose it is, and its value.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ComponentRecord {
    pub entity: EntityRecord,
    pub value: serde_json::Value,
}

/// One queued scheduler tick: the actors ready then, in queued order.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct QueuedRecord {
    pub tick: u64,
    pub actors: Vec<EntityRecord>,
}

/// An [`Action`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ActionRecord {
    Wait { ticks: u64 },
    Step { direction: DirectionRecord },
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

/// Traits with their levels, by id: [`Traits`]'s sets and `Spawned`'s.
pub type TraitsRecord = BTreeMap<String, u32>;

/// A holder's [`Traits`]: the listed set and its cached expansion.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HeldTraitsRecord {
    pub listed: TraitsRecord,
    pub expanded: TraitsRecord,
}

/// A [`TilePosition`]: an entity's tile.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TilePositionRecord {
    pub x: u32,
    pub y: u32,
}

/// The detail map: its tile size in metres and its rows of ground keys, north first.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct DetailMapRecord {
    pub tile_size: f64,
    pub rows: Vec<Vec<String>>,
}

/// A [`LoggedEvent`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct LoggedEventRecord {
    pub tick: u64,
    pub event: WorldEventRecord,
}

/// A [`WorldEvent`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum WorldEventRecord {
    Spawned {
        entity: EntityRecord,
        traits: TraitsRecord,
    },
    Despawned {
        entity: EntityRecord,
    },
    ActionResolved {
        actor: EntityRecord,
    },
}

/// Every component kind a snapshot covers. A new kind is registered here, once.
pub(crate) fn component_registry() -> ComponentRegistry<serde_json::Value, serde_json::Error> {
    let mut registry = ComponentRegistry::new();
    registry.register::<RepeatAction>(
        "repeat_action",
        |repeat| serde_json::to_value(ActionRecord::from(repeat.0)),
        |value| {
            serde_json::from_value::<ActionRecord>(value).map(|record| RepeatAction(record.into()))
        },
    );
    register_walking(&mut registry);
    registry.register::<Traits>(
        "traits",
        |traits| serde_json::to_value(HeldTraitsRecord::from(traits)),
        |value| serde_json::from_value::<HeldTraitsRecord>(value).map(Traits::from),
    );
    registry.register::<TilePosition>(
        "tile_position",
        |at| serde_json::to_value(TilePositionRecord { x: at.x, y: at.y }),
        |value| {
            serde_json::from_value::<TilePositionRecord>(value).map(|record| TilePosition {
                x: record.x,
                y: record.y,
            })
        },
    );
    registry.register::<Body>(
        "body",
        |owned| serde_json::to_value(body_record(owned)),
        |value| serde_json::from_value::<BodyRecord>(value).map(body),
    );
    registry.register::<Knowledge>(
        "knowledge",
        |held| serde_json::to_value(knowledge_record(held)),
        |value| serde_json::from_value::<KnowledgeRecord>(value).map(knowledge),
    );
    registry
}

/// The components of an actor on the move: its pace and the action it is partway through.
fn register_walking(registry: &mut ComponentRegistry<serde_json::Value, serde_json::Error>) {
    registry.register::<Underway>(
        "underway",
        |underway| serde_json::to_value(ActionRecord::from(underway.0)),
        |value| serde_json::from_value::<ActionRecord>(value).map(|record| Underway(record.into())),
    );
    registry.register::<WalkingPace>(
        "walking_pace",
        |pace| serde_json::to_value(pace.0.0),
        |value| serde_json::from_value::<f64>(value).map(|pace| WalkingPace(Speed(pace))),
    );
}

/// `traits` as a snapshot writes them.
fn traits_record(traits: &BTreeMap<TraitId, TraitLevel>) -> TraitsRecord {
    traits
        .iter()
        .map(|(id, level)| (id.0.clone(), level.0))
        .collect()
}

/// The traits a snapshot wrote as `record`.
fn traits(record: TraitsRecord) -> BTreeMap<TraitId, TraitLevel> {
    record
        .into_iter()
        .map(|(id, level)| (TraitId(id), TraitLevel(level)))
        .collect()
}

impl From<&Traits> for HeldTraitsRecord {
    fn from(held: &Traits) -> Self {
        HeldTraitsRecord {
            listed: traits_record(&held.listed),
            expanded: traits_record(&held.expanded),
        }
    }
}

impl From<HeldTraitsRecord> for Traits {
    fn from(record: HeldTraitsRecord) -> Self {
        Traits {
            listed: traits(record.listed),
            expanded: traits(record.expanded),
        }
    }
}

/// The id a snapshot wrote as `record`.
pub(crate) fn entity(record: EntityRecord) -> Result<EntityId, SnapshotError> {
    EntityId::from_bits(record).ok_or(SnapshotError::NoSuchEntityId(record))
}

impl From<Action> for ActionRecord {
    fn from(action: Action) -> Self {
        match action {
            Action::Wait(Ticks(ticks)) => ActionRecord::Wait { ticks },
            Action::Step(direction) => ActionRecord::Step {
                direction: direction.into(),
            },
        }
    }
}

impl From<ActionRecord> for Action {
    fn from(record: ActionRecord) -> Self {
        match record {
            ActionRecord::Wait { ticks } => Action::Wait(Ticks(ticks)),
            ActionRecord::Step { direction } => Action::Step(direction.into()),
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

impl From<&LoggedEvent> for LoggedEventRecord {
    fn from(logged: &LoggedEvent) -> Self {
        let event = match &logged.event {
            WorldEvent::Spawned { entity, traits } => WorldEventRecord::Spawned {
                entity: entity.to_bits(),
                traits: traits_record(traits),
            },
            WorldEvent::Despawned { entity } => WorldEventRecord::Despawned {
                entity: entity.to_bits(),
            },
            WorldEvent::ActionResolved { actor } => WorldEventRecord::ActionResolved {
                actor: actor.to_bits(),
            },
        };
        LoggedEventRecord {
            tick: logged.tick.0,
            event,
        }
    }
}

impl TryFrom<LoggedEventRecord> for LoggedEvent {
    type Error = SnapshotError;

    fn try_from(record: LoggedEventRecord) -> Result<Self, SnapshotError> {
        let event = match record.event {
            WorldEventRecord::Spawned {
                entity: id,
                traits: record,
            } => WorldEvent::Spawned {
                entity: entity(id)?,
                traits: traits(record),
            },
            WorldEventRecord::Despawned { entity: id } => WorldEvent::Despawned {
                entity: entity(id)?,
            },
            WorldEventRecord::ActionResolved { actor } => WorldEvent::ActionResolved {
                actor: entity(actor)?,
            },
        };
        Ok(LoggedEvent {
            tick: Tick(record.tick),
            event,
        })
    }
}
