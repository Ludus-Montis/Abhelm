//! The sim entry contract (Decision 0004-5): the seed in the state, `advance` in place.
//!
//! A run is an initial state plus commands given at ticks. [`Sim::advance`] applies the
//! commands, then pops scheduler batches through gather/apply until its [`StopCondition`]
//! holds. These are the sim's own, truth-side types: the port (`abhelm-api`) has its own,
//! and the adapter in `abhelm-perception` maps between them (Decision 0039-1).

use std::fmt;

use abhelm_quantities::{Tick, Ticks};
use abhelm_storage::{EntityId, NoSuchEntity, World};

use crate::action::{Action, RepeatAction};
use crate::event_log::{EventLog, TickBeforeLast, WorldEvent};
use crate::resolution::gather;
use crate::scheduler::{Batch, Scheduler, TickOverflow};

/// A request to the sim, for the controlled character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    /// The controlled character starts `Action`; it needs a decision again when it ends.
    Act(Action),
}

/// When [`Sim::advance`] returns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopCondition {
    /// When the controlled character needs a decision: at once if it already does.
    NeedsDecision,
    /// After this many ticks from the current one, whether or not an actor is ready then.
    TicksElapsed(Ticks),
    /// On this tick; at once if the clock is already there or past it.
    UntilTick(Tick),
}

/// Why [`Sim::advance`] returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopReason {
    /// The controlled character needs a decision.
    NeedsDecision,
    /// The `TicksElapsed` span has passed.
    TicksElapsed,
    /// The `UntilTick` tick has been reached.
    TickReached,
    /// `NeedsDecision` was asked, but no controlled character is in the world to need one.
    NoControlledCharacter,
}

/// What one [`Sim::advance`] call did: why it stopped, and when.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Advance {
    pub reason: StopReason,
    /// The clock when it stopped.
    pub tick: Tick,
}

/// A refused or failed [`Sim::advance`]. Bad input never panics the sim (Decision 0009-3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvanceError {
    /// An `Act` came while the controlled character was busy, or two came at once. Nothing
    /// changed.
    NotAwaitingDecision,
    /// A tick limit or an action's end would pass the last tick (Decision 0106-1).
    TickOverflow(TickOverflow),
    /// The event log refused an entry: a batch ran at a tick before the last logged one.
    TickBeforeLast(TickBeforeLast),
}

impl From<TickOverflow> for AdvanceError {
    fn from(overflow: TickOverflow) -> Self {
        AdvanceError::TickOverflow(overflow)
    }
}

impl From<TickBeforeLast> for AdvanceError {
    fn from(refused: TickBeforeLast) -> Self {
        AdvanceError::TickBeforeLast(refused)
    }
}

impl fmt::Display for AdvanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdvanceError::NotAwaitingDecision => {
                write!(
                    formatter,
                    "the controlled character is not awaiting a decision"
                )
            }
            AdvanceError::TickOverflow(overflow) => overflow.fmt(formatter),
            AdvanceError::TickBeforeLast(refused) => write!(
                formatter,
                "event at {:?} is before the last logged at {:?}",
                refused.appended, refused.last
            ),
        }
    }
}

impl std::error::Error for AdvanceError {}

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
