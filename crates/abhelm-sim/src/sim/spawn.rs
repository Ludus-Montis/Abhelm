//! Spawning a creature into the world with its traits expanded (Decisions 0078-2, 0044-1).

use std::collections::BTreeMap;
use std::fmt;

use abhelm_storage::EntityId;
use abhelm_traits::{TraitId, TraitLevel, TraitRegistry, UnregisteredTrait};

use abhelm_quantities::Speed;

use crate::action::{Action, CannotWalk, RepeatAction, WalkingPace};
use crate::event_log::{TickBeforeLast, WorldEvent};
use crate::scheduler::TickOverflow;
use crate::space::Direction;
use crate::traits::Traits;

use super::Sim;

/// A spawn that was refused; nothing was added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpawnError {
    /// A listed trait the registry doesn't hold.
    UnregisteredTrait(UnregisteredTrait),
    /// A repeated step for a creature with no walking pace.
    CannotWalk(CannotWalk),
    /// The creature's first action would end past the last tick.
    TickOverflow(TickOverflow),
    /// The event log refused `Spawned`: the clock is before the last logged tick.
    TickBeforeLast(TickBeforeLast),
}

impl Sim {
    /// Adds a creature holding `listed` traits, expanded through `registry`, that takes
    /// `repeat` again each time it is ready, first ready once `repeat` has run from now.
    /// Logs `Spawned` with the expanded traits at the current tick.
    ///
    /// # Errors
    /// [`SpawnError`]; nothing is added or logged.
    pub fn spawn(
        &mut self,
        listed: BTreeMap<TraitId, TraitLevel>,
        repeat: Action,
        registry: &TraitRegistry,
    ) -> Result<EntityId, SpawnError> {
        self.spawn_with(listed, repeat, None, registry)
    }

    /// As [`Sim::spawn`], for a creature that walks at `pace` and steps `direction` again
    /// each time it is ready.
    ///
    /// # Errors
    /// [`SpawnError`]; nothing is added or logged.
    pub fn spawn_walker(
        &mut self,
        listed: BTreeMap<TraitId, TraitLevel>,
        direction: Direction,
        pace: Speed,
        registry: &TraitRegistry,
    ) -> Result<EntityId, SpawnError> {
        self.spawn_with(
            listed,
            Action::Step(direction),
            Some(WalkingPace(pace)),
            registry,
        )
    }

    fn spawn_with(
        &mut self,
        listed: BTreeMap<TraitId, TraitLevel>,
        repeat: Action,
        pace: Option<WalkingPace>,
        registry: &TraitRegistry,
    ) -> Result<EntityId, SpawnError> {
        let traits = Traits::expand(listed, registry).map_err(SpawnError::UnregisteredTrait)?;
        let now = self.now();
        self.event_log
            .accepts(now)
            .map_err(SpawnError::TickBeforeLast)?;
        let first = repeat
            .duration(pace, |direction| self.space.step_length(direction))
            .map_err(SpawnError::CannotWalk)?;
        let creature = self.world.spawn();
        if let Err(overflow) = self.scheduler.schedule(creature, first) {
            self.world.despawn(creature).ok();
            return Err(SpawnError::TickOverflow(overflow));
        }
        let spawned = WorldEvent::Spawned {
            entity: creature,
            traits: traits.expanded.clone(),
        };
        self.event_log
            .append(now, spawned)
            .map_err(SpawnError::TickBeforeLast)?;
        self.world.insert(creature, RepeatAction(repeat)).ok();
        if let Some(pace) = pace {
            self.world.insert(creature, pace).ok();
        }
        self.world.insert(creature, traits).ok();
        Ok(creature)
    }

    /// The traits `entity` holds, if it holds any.
    pub fn traits(&self, entity: EntityId) -> Option<Traits> {
        self.world
            .get::<Traits>(entity)
            .map(|traits| traits.clone())
    }
}

impl fmt::Display for SpawnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpawnError::UnregisteredTrait(missing) => missing.fmt(formatter),
            SpawnError::CannotWalk(_) => write!(formatter, "the creature has no walking pace"),
            SpawnError::TickOverflow(overflow) => overflow.fmt(formatter),
            SpawnError::TickBeforeLast(refused) => write!(
                formatter,
                "a spawn at tick {} is before the last logged tick {}",
                refused.appended.0, refused.last.0
            ),
        }
    }
}

impl std::error::Error for SpawnError {}
