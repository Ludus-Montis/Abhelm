//! The sim's own serde types for a snapshot (Decision 0004-8): plain numbers and tags, so the
//! format depends on neither the storage library nor the in-memory types.

use abhelm_quantities::{Tick, Ticks};
use abhelm_storage::{ComponentRegistry, EntityId};
use serde::{Deserialize, Serialize};

use crate::action::{Action, RepeatAction};
use crate::event_log::{LoggedEvent, WorldEvent};

use super::SnapshotError;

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
}

/// A [`LoggedEvent`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct LoggedEventRecord {
    pub tick: u64,
    pub event: WorldEventRecord,
}

/// A [`WorldEvent`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum WorldEventRecord {
    Spawned { entity: EntityRecord },
    Despawned { entity: EntityRecord },
    ActionResolved { actor: EntityRecord },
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
    registry
}

/// The id a snapshot wrote as `record`.
pub(crate) fn entity(record: EntityRecord) -> Result<EntityId, SnapshotError> {
    EntityId::from_bits(record).ok_or(SnapshotError::NoSuchEntityId(record))
}

impl From<Action> for ActionRecord {
    fn from(action: Action) -> Self {
        match action {
            Action::Wait(Ticks(ticks)) => ActionRecord::Wait { ticks },
        }
    }
}

impl From<ActionRecord> for Action {
    fn from(record: ActionRecord) -> Self {
        match record {
            ActionRecord::Wait { ticks } => Action::Wait(Ticks(ticks)),
        }
    }
}

impl From<&LoggedEvent> for LoggedEventRecord {
    fn from(logged: &LoggedEvent) -> Self {
        let event = match logged.event {
            WorldEvent::Spawned { entity } => WorldEventRecord::Spawned {
                entity: entity.to_bits(),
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
            WorldEventRecord::Spawned { entity: id } => WorldEvent::Spawned {
                entity: entity(id)?,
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
