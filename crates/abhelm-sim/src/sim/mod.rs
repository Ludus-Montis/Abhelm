//! The sim entry contract (Decision 0004-5): the seed in the state, `advance` in place.
//!
//! A run is an initial state plus commands given at ticks. [`Sim::advance`] applies the
//! commands, then pops scheduler batches through gather/apply until its [`StopCondition`]
//! holds. These are the sim's own, truth-side types: the port (`abhelm-api`) has its own,
//! and the adapter in `abhelm-perception` maps between them (Decision 0039-1).

use abhelm_quantities::Tick;
use abhelm_storage::{EntityId, NoSuchEntity, World};

use crate::action::{Action, RepeatAction};
use crate::event_log::{EventLog, WorldEvent};
use crate::resolution::gather;
use crate::scheduler::{Batch, Scheduler, TickOverflow};
use crate::snapshot::{RunState, RunStateRef, Snapshot, SnapshotError};

mod contract;

pub use contract::{Advance, AdvanceError, Command, StopCondition, StopReason};

/// The world as it is, its clock and its history: one run's whole state, seed included.
pub struct Sim {
    seed: u64,
    world: World,
    scheduler: Scheduler,
    event_log: EventLog,
    controlled: EntityId,
    awaiting_decision: bool,
}

impl Sim {
    /// A world at tick 0 holding only the controlled character, awaiting its first decision.
    /// The seed is kept in the state, so a snapshot alone can resume the run.
    pub fn new(seed: u64) -> Self {
        let mut world = World::new();
        let controlled = world.spawn();
        Self {
            seed,
            world,
            scheduler: Scheduler::new(),
            event_log: EventLog::new(),
            controlled,
            awaiting_decision: true,
        }
    }

    /// The seed every keyed draw of this run derives from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The current tick.
    pub fn now(&self) -> Tick {
        self.scheduler.now()
    }

    /// The character the commands are for.
    pub fn controlled(&self) -> EntityId {
        self.controlled
    }

    /// What has happened in the run so far. Setting up the initial state logs nothing.
    pub fn event_log(&self) -> &EventLog {
        &self.event_log
    }

    /// The whole run state, to save or digest (Decision 0004-8).
    ///
    /// # Errors
    /// [`SnapshotError::Json`] if a component fails to serialise.
    pub fn snapshot(&self) -> Result<Snapshot, SnapshotError> {
        RunStateRef {
            seed: self.seed,
            world: &self.world,
            scheduler: &self.scheduler,
            event_log: &self.event_log,
            controlled: self.controlled,
            awaiting_decision: self.awaiting_decision,
        }
        .snapshot()
    }

    /// Resumes the run `snapshot` holds: advancing it then gives what the run it was taken
    /// from would have.
    ///
    /// # Errors
    /// [`SnapshotError::SaveVersion`] for another format version, before anything else is
    /// read; otherwise the first part that can't be restored.
    pub fn from_snapshot(snapshot: Snapshot) -> Result<Sim, SnapshotError> {
        let state = RunState::restore(snapshot)?;
        Ok(Sim {
            seed: state.seed,
            world: state.world,
            scheduler: state.scheduler,
            event_log: state.event_log,
            controlled: state.controlled,
            awaiting_decision: state.awaiting_decision,
        })
    }

    /// Adds an actor that takes `repeat` again each time it is ready, first ready once
    /// `repeat` has run from now. Initial-state setup, until content loading spawns actors.
    ///
    /// # Errors
    /// [`TickOverflow`] if `repeat` would end past the last tick; nothing is added.
    pub fn spawn_actor(&mut self, repeat: Action) -> Result<EntityId, TickOverflow> {
        let actor = self.world.spawn();
        if let Err(overflow) = self.scheduler.schedule(actor, repeat.duration()) {
            self.world.despawn(actor).ok();
            return Err(overflow);
        }
        self.world.insert(actor, RepeatAction(repeat)).ok();
        Ok(actor)
    }

    /// Removes `entity`; the scheduler skips it from then on.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold it.
    pub fn despawn(&mut self, entity: EntityId) -> Result<(), NoSuchEntity> {
        self.world.despawn(entity)
    }

    /// Applies `commands` at the current tick, then resolves scheduler batches until `until`
    /// holds. Work is one pop and one gather/apply per batch, never one per tick.
    ///
    /// # Errors
    /// [`AdvanceError`]; a refused command or tick limit changes nothing.
    pub fn advance(
        &mut self,
        commands: Vec<Command>,
        until: StopCondition,
    ) -> Result<Advance, AdvanceError> {
        let last = self.last_tick(until)?;
        self.check(&commands)?;
        for Command::Act(action) in commands {
            self.scheduler
                .schedule(self.controlled, action.duration())?;
            self.awaiting_decision = false;
        }
        loop {
            if let Some(reason) = self.reason_to_stop_now(until) {
                return Ok(self.stop(reason));
            }
            let batch = match last {
                Some(last) => self.scheduler.next_batch_until(&self.world, last),
                None => self.scheduler.next_batch(&self.world),
            };
            match batch {
                Some(batch) => self.resolve(&batch)?,
                None => return Ok(self.stop(reason_at_limit(until))),
            }
        }
    }

    /// The tick a tick-limited condition stops on; `None` for `NeedsDecision`.
    fn last_tick(&self, until: StopCondition) -> Result<Option<Tick>, TickOverflow> {
        let now = self.now();
        match until {
            StopCondition::NeedsDecision => Ok(None),
            StopCondition::UntilTick(tick) => Ok(Some(tick)),
            StopCondition::TicksElapsed(span) => {
                now.checked_add(span).map(Some).ok_or(TickOverflow {
                    now,
                    ready_in: span,
                })
            }
        }
    }

    /// Refuses commands the controlled character can't take now, before any is applied.
    fn check(&self, commands: &[Command]) -> Result<(), AdvanceError> {
        match commands.len() {
            0 => Ok(()),
            1 if self.awaiting_decision => Ok(()),
            _ => Err(AdvanceError::NotAwaitingDecision),
        }
    }

    /// The reason `NeedsDecision` holds before the next batch, if it does.
    fn reason_to_stop_now(&self, until: StopCondition) -> Option<StopReason> {
        if until != StopCondition::NeedsDecision {
            return None;
        }
        if !self.world.contains(self.controlled) {
            return Some(StopReason::NoControlledCharacter);
        }
        self.awaiting_decision.then_some(StopReason::NeedsDecision)
    }

    fn stop(&self, reason: StopReason) -> Advance {
        Advance {
            reason,
            tick: self.now(),
        }
    }

    /// One batch: gather what each actor does next from the same state, then apply in the
    /// gathered order, logging each resolved action at the batch's tick.
    fn resolve(&mut self, batch: &Batch) -> Result<(), AdvanceError> {
        let next_actions = gather(&self.world, &batch.actors, |world, actor| {
            (
                actor,
                world.get::<RepeatAction>(actor).map(|repeat| repeat.0),
            )
        });
        for (actor, repeat) in next_actions {
            self.event_log
                .append(batch.tick, WorldEvent::ActionResolved { actor })?;
            match repeat {
                Some(action) => self.scheduler.schedule(actor, action.duration())?,
                None if actor == self.controlled => self.awaiting_decision = true,
                None => {}
            }
        }
        Ok(())
    }
}

/// Why a tick-limited advance stopped once no batch was left before its limit.
fn reason_at_limit(until: StopCondition) -> StopReason {
    match until {
        StopCondition::TicksElapsed(_) => StopReason::TicksElapsed,
        StopCondition::UntilTick(_) | StopCondition::NeedsDecision => StopReason::TickReached,
    }
}
