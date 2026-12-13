//! Snapshots and the digest (Decision 0004-8): the whole run state as versioned JSON, through
//! the sim's own serde types (a *Memento*), and a pinned hash of its canonical bytes.
//!
//! [`Sim::snapshot`](crate::sim::Sim::snapshot) takes one;
//! [`Sim::from_snapshot`](crate::sim::Sim::from_snapshot) resumes the run from it. Until the
//! first public save there are no migrations: another `save_version` is refused.

mod action_record;
mod body_record;
mod mind_record;
mod record;
mod run_state;

use std::collections::BTreeMap;
use std::fmt;

use abhelm_storage::{ComponentImportError, EntityTaken};
use serde::{Deserialize, Serialize};

use crate::event_log::TickBeforeLast;
use crate::random::fnv1a;
use crate::space::{DetailMapError, PlaceError};

pub use action_record::{ActionRecord, DirectionRecord};
pub use body_record::PostureRecord;
pub use record::{
    ComponentRecord, DetailMapRecord, EntityRecord, HeldTraitsRecord, LoggedEventRecord,
    QueuedRecord, TilePositionRecord, TraitsRecord, WorldEventRecord,
};
pub(crate) use run_state::{RunState, RunStateRef};

/// The snapshot format this build writes and reads. Bump it with any change to the format.
pub const SAVE_VERSION: u32 = 7;

/// One run's whole state: what a save holds. Every set is written in a canonical order, so
/// the same state always gives the same bytes and the same [`digest`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Snapshot {
    pub save_version: u32,
    pub seed: u64,
    /// The clock.
    pub tick: u64,
    /// The controlled character.
    pub controlled: EntityRecord,
    /// Whether the controlled character awaits a decision.
    pub awaiting_decision: bool,
    /// The detail map the world is on.
    pub detail_map: DetailMapRecord,
    /// Every entity in the world, those holding no component included; ascending.
    pub entities: Vec<EntityRecord>,
    /// Every saved component, by kind; within a kind, ascending by entity.
    pub components: BTreeMap<String, Vec<ComponentRecord>>,
    /// The scheduler's queue, earliest tick first; each tick's actors in queued order.
    pub scheduler_queue: Vec<QueuedRecord>,
    /// The event log, in append order.
    pub event_log: Vec<LoggedEventRecord>,
}

impl Snapshot {
    /// The snapshot as JSON: its canonical bytes.
    ///
    /// # Errors
    /// [`SnapshotError::Json`] if a value fails to serialise.
    pub fn to_json(&self) -> Result<String, SnapshotError> {
        serde_json::to_string(self).map_err(SnapshotError::Json)
    }

    /// The snapshot `json` holds. Its `save_version` is checked when it is loaded.
    ///
    /// # Errors
    /// [`SnapshotError::Json`] if `json` isn't a snapshot.
    pub fn from_json(json: &str) -> Result<Snapshot, SnapshotError> {
        serde_json::from_str(json).map_err(SnapshotError::Json)
    }
}

/// The pinned 64-bit hash (FNV-1a, as the RNG stream keys) of `snapshot`'s canonical bytes.
/// Equal states digest equal; a run's end digest is compared to check determinism.
///
/// # Errors
/// [`SnapshotError::Json`] if a value fails to serialise.
pub fn digest(snapshot: &Snapshot) -> Result<u64, SnapshotError> {
    Ok(fnv1a(snapshot.to_json()?.as_bytes()))
}

/// A snapshot that can't be written or loaded.
#[derive(Debug)]
pub enum SnapshotError {
    /// Written by another format version; there are no migrations yet (Decision 0004-8).
    SaveVersion { expected: u32, found: u32 },
    /// A number no entity id has.
    NoSuchEntityId(EntityRecord),
    /// Two entities with the same index.
    EntityTaken(EntityTaken),
    /// A component that can't be restored.
    Component(ComponentImportError<serde_json::Error>),
    /// A queued tick before the snapshot's clock.
    QueuedBeforeTick { queued: u64, tick: u64 },
    /// An event log out of tick order.
    EventLogOutOfOrder(TickBeforeLast),
    /// The detail map can't be built.
    DetailMap(DetailMapError),
    /// A position the detail map can't hold.
    Position(PlaceError),
    /// The JSON doesn't (de)serialise.
    Json(serde_json::Error),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::SaveVersion { expected, found } => write!(
                formatter,
                "the snapshot has save version {found}; this build reads only {expected}"
            ),
            SnapshotError::NoSuchEntityId(record) => {
                write!(formatter, "{record} is not an entity id")
            }
            SnapshotError::EntityTaken(taken) => taken.fmt(formatter),
            SnapshotError::Component(refused) => refused.fmt(formatter),
            SnapshotError::QueuedBeforeTick { queued, tick } => write!(
                formatter,
                "an actor is queued at tick {queued}, before the clock's {tick}"
            ),
            SnapshotError::EventLogOutOfOrder(refused) => write!(
                formatter,
                "the event log has {:?} after {:?}",
                refused.appended, refused.last
            ),
            SnapshotError::DetailMap(error) => write!(formatter, "the detail map: {error}"),
            SnapshotError::Position(error) => write!(formatter, "a position: {error}"),
            SnapshotError::Json(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for SnapshotError {}
