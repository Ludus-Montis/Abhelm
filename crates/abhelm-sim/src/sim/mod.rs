//! The sim entry contract (Decision 0004-5): the seed in the state, `advance` in place.
//!
//! A run is an initial state plus commands given at ticks. [`Sim::advance`] applies the
//! commands, then pops scheduler batches through gather/apply until its [`StopCondition`]
//! holds. These are the sim's own, truth-side types: the port (`abhelm-api`) has its own,
//! and the adapter in `abhelm-perception` maps between them (Decision 0039-1).

use abhelm_quantities::{Tick, Ticks};
/// Names an entity; the sim's callers (perception, the launcher) name it from here, since
/// only the sim may name the storage crate.
pub use abhelm_storage::EntityId;
use abhelm_storage::{NoSuchEntity, World};

use crate::action::{Action, CannotWalk, RepeatAction, Underway, WalkingPace};
use crate::event_log::{EventLog, WorldEvent};
use crate::random::{RngStream, draw};
use crate::resolution::gather;
use crate::scheduler::{Batch, Scheduler, TickOverflow};
use crate::snapshot::{RunState, RunStateRef, Snapshot, SnapshotError};
use crate::space::{DetailMap, Space};

mod bodies;
mod contract;
mod minds;
mod pace;
mod positions;
mod spawn;

pub use contract::{Advance, AdvanceError, Command, StopCondition, StopReason};
pub use spawn::SpawnError;

/// The world as it is, its clock and its history: one run's whole state, seed included.
pub struct Sim {
    seed: u64,
    world: World,
    scheduler: Scheduler,
    event_log: EventLog,
    space: Space,
    controlled: EntityId,
    awaiting_decision: bool,
}

impl Sim {
    /// A world at tick 0 holding only the controlled character, awaiting its first decision,
    /// on a map with no tiles. The seed is kept in the state, so a snapshot alone can resume
    /// the run.
    pub fn new(seed: u64) -> Self {
        Sim::on_map(seed, DetailMap::empty())
    }

    /// As [`Sim::new`], on `map`; nothing is placed on it yet.
    pub fn on_map(seed: u64, map: DetailMap) -> Self {
        let mut world = World::new();
        let controlled = world.spawn();
        Self {
            seed,
            world,
            scheduler: Scheduler::new(),
            event_log: EventLog::new(),
            space: Space::new(map),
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

    /// What has happened in the run so far, each setup spawn included (at tick 0).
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
            space: &self.space,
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
            space: state.space,
            controlled: state.controlled,
            awaiting_decision: state.awaiting_decision,
        })
    }

    /// Removes `entity`, off its tile; the scheduler skips it from then on.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold it.
    pub fn despawn(&mut self, entity: EntityId) -> Result<(), NoSuchEntity> {
        self.space.vacate(&self.world, entity);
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
            let duration = self.duration_of(self.controlled, action)?;
            self.scheduler.schedule(self.controlled, duration)?;
            if matches!(action, Action::Step(_)) {
                self.world.insert(self.controlled, Underway(action)).ok();
            }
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

    /// One batch: gather what each actor finished and does next from the same state, apply
    /// the finished steps in the keyed order, then log and re-queue in the gathered order.
    fn resolve(&mut self, batch: &Batch) -> Result<(), AdvanceError> {
        let gathered = gather(&self.world, &batch.actors, |world, actor| {
            let repeat = world.get::<RepeatAction>(actor).map(|repeat| repeat.0);
            let underway = world.get::<Underway>(actor).map(|underway| underway.0);
            (actor, underway.or(repeat), repeat)
        });
        self.apply_steps(batch.tick, &gathered);
        for (actor, _, repeat) in gathered {
            self.world.remove::<Underway>(actor);
            self.event_log
                .append(batch.tick, WorldEvent::ActionResolved { actor })?;
            match repeat {
                Some(action) => {
                    let duration = self.duration_of(actor, action)?;
                    self.scheduler.schedule(actor, duration)?;
                }
                None if actor == self.controlled => self.awaiting_decision = true,
                None => {}
            }
        }
        Ok(())
    }

    /// Applies the steps that finished this batch, one at a time in an order drawn from the
    /// seed, the tick and the mover: neither creation order nor the batch's order decides who
    /// enters a tile two movers share (Decisions 0004-2, 0004-6). A tie in the draw, one in
    /// 2^64, breaks by id.
    fn apply_steps(&mut self, tick: Tick, gathered: &[(EntityId, Option<Action>, Option<Action>)]) {
        let mut steps: Vec<_> = gathered
            .iter()
            .filter_map(|&(actor, finished, _)| match finished {
                Some(Action::Step(direction)) => Some((
                    draw(self.seed, STEP_ORDER, tick.0, actor.to_bits()),
                    actor.to_bits(),
                    actor,
                    direction,
                )),
                _ => None,
            })
            .collect();
        steps.sort_by_key(|&(drawn, bits, ..)| (drawn, bits));
        for (.., actor, direction) in steps {
            self.space.step(&mut self.world, actor, direction);
        }
    }

    /// How long `action` takes `actor`: a step is its length over the actor's walking pace.
    fn duration_of(&self, actor: EntityId, action: Action) -> Result<Ticks, CannotWalk> {
        let pace = self.world.get::<WalkingPace>(actor).map(|pace| *pace);
        action.duration(pace, |direction| self.space.step_length(direction))
    }
}

/// The stream that orders the steps applied in one batch.
const STEP_ORDER: RngStream = RngStream::new("step_order");

/// Why a tick-limited advance stopped once no batch was left before its limit.
fn reason_at_limit(until: StopCondition) -> StopReason {
    match until {
        StopCondition::TicksElapsed(_) => StopReason::TicksElapsed,
        StopCondition::UntilTick(_) | StopCondition::NeedsDecision => StopReason::TickReached,
    }
}
