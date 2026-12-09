//! Taking a [`Snapshot`] of a run's parts, and restoring the parts from one.

use std::collections::BTreeMap;

use abhelm_quantities::{Metres, Tick};
use abhelm_storage::{EntityId, World};

use crate::event_log::{EventLog, LoggedEvent};
use crate::scheduler::Scheduler;
use crate::space::{DetailMap, GroundId, Space};

use super::record::{
    ComponentRecord, DetailMapRecord, LoggedEventRecord, QueuedRecord, component_registry, entity,
};
use super::{SAVE_VERSION, Snapshot, SnapshotError};

/// A run's parts, borrowed, to snapshot.
pub(crate) struct RunStateRef<'run> {
    pub seed: u64,
    pub world: &'run World,
    pub scheduler: &'run Scheduler,
    pub event_log: &'run EventLog,
    pub space: &'run Space,
    pub controlled: EntityId,
    pub awaiting_decision: bool,
}

/// A run's parts, restored from a snapshot.
pub(crate) struct RunState {
    pub seed: u64,
    pub world: World,
    pub scheduler: Scheduler,
    pub event_log: EventLog,
    pub space: Space,
    pub controlled: EntityId,
    pub awaiting_decision: bool,
}

impl RunStateRef<'_> {
    /// The snapshot of these parts, every set in canonical order.
    pub(crate) fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
        let mut entities: Vec<u64> = self
            .world
            .entities()
            .into_iter()
            .map(EntityId::to_bits)
            .collect();
        entities.sort_unstable();
        let scheduler_queue = self
            .scheduler
            .queue()
            .map(|(tick, actors)| QueuedRecord {
                tick: tick.0,
                actors: actors.iter().map(|actor| actor.to_bits()).collect(),
            })
            .collect();
        Ok(Snapshot {
            save_version: SAVE_VERSION,
            seed: self.seed,
            tick: self.scheduler.now().0,
            controlled: self.controlled.to_bits(),
            awaiting_decision: self.awaiting_decision,
            detail_map: map_record(self.space.map()),
            entities,
            components: self.components()?,
            scheduler_queue,
            event_log: self
                .event_log
                .read(..)
                .iter()
                .map(LoggedEventRecord::from)
                .collect(),
        })
    }

    /// Every registered component, by kind, each kind ascending by entity.
    fn components(&self) -> Result<BTreeMap<String, Vec<ComponentRecord>>, SnapshotError> {
        let exported = component_registry()
            .export(self.world)
            .map_err(SnapshotError::Json)?;
        Ok(exported
            .into_iter()
            .map(|(kind, held)| {
                let mut records: Vec<ComponentRecord> = held
                    .into_iter()
                    .map(|(entity, value)| ComponentRecord {
                        entity: entity.to_bits(),
                        value,
                    })
                    .collect();
                records.sort_unstable_by_key(|record| record.entity);
                (kind, records)
            })
            .collect())
    }
}

impl RunState {
    /// The parts `snapshot` holds, refusing another save version before reading anything else.
    pub(crate) fn restore(snapshot: Snapshot) -> Result<RunState, SnapshotError> {
        if snapshot.save_version != SAVE_VERSION {
            return Err(SnapshotError::SaveVersion {
                expected: SAVE_VERSION,
                found: snapshot.save_version,
            });
        }
        let entities = snapshot
            .entities
            .iter()
            .map(|&record| entity(record))
            .collect::<Result<Vec<_>, _>>()?;
        let mut world = World::with_entities(entities).map_err(SnapshotError::EntityTaken)?;
        let registry = component_registry();
        for (kind, records) in snapshot.components {
            for record in records {
                registry
                    .import(&mut world, &kind, entity(record.entity)?, record.value)
                    .map_err(SnapshotError::Component)?;
            }
        }
        let event_log = EventLog::from_entries(
            snapshot
                .event_log
                .into_iter()
                .map(LoggedEvent::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        )
        .map_err(SnapshotError::EventLogOutOfOrder)?;
        let space = Space::restored(detail_map(snapshot.detail_map)?, &world)
            .map_err(SnapshotError::Position)?;
        Ok(RunState {
            seed: snapshot.seed,
            world,
            scheduler: scheduler(snapshot.tick, snapshot.scheduler_queue)?,
            event_log,
            space,
            controlled: entity(snapshot.controlled)?,
            awaiting_decision: snapshot.awaiting_decision,
        })
    }
}

/// The scheduler the queue records restore, its clock at `tick`. A tick queued before the
/// clock is refused: popping it would move the clock backwards.
fn scheduler(tick: u64, queue: Vec<QueuedRecord>) -> Result<Scheduler, SnapshotError> {
    let mut ready_at = BTreeMap::new();
    for queued in queue {
        if queued.tick < tick {
            return Err(SnapshotError::QueuedBeforeTick {
                queued: queued.tick,
                tick,
            });
        }
        let actors = queued
            .actors
            .into_iter()
            .map(entity)
            .collect::<Result<Vec<_>, _>>()?;
        ready_at
            .entry(Tick(queued.tick))
            .or_insert_with(Vec::new)
            .extend(actors);
    }
    Ok(Scheduler::restored(Tick(tick), ready_at))
}

/// `map` as a snapshot writes it.
fn map_record(map: &DetailMap) -> DetailMapRecord {
    DetailMapRecord {
        tile_size: map.tile_size().0,
        rows: map
            .rows()
            .into_iter()
            .map(|row| row.into_iter().map(|ground| ground.0).collect())
            .collect(),
    }
}

/// The detail map a snapshot wrote as `record`.
fn detail_map(record: DetailMapRecord) -> Result<DetailMap, SnapshotError> {
    let rows = record
        .rows
        .into_iter()
        .map(|row| row.into_iter().map(GroundId).collect())
        .collect();
    DetailMap::from_rows(rows, Metres(record.tile_size)).map_err(SnapshotError::DetailMap)
}
