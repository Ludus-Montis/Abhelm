//! How fast a body walks: its authored pace, until speed derivation (Decision 0341-2).

use abhelm_quantities::Speed;
use abhelm_storage::{EntityId, NoSuchEntity};

use crate::action::WalkingPace;

use super::Sim;

impl Sim {
    /// Sets how fast `entity` walks.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold `entity`; nothing changes.
    pub fn give_walking_pace(&mut self, entity: EntityId, pace: Speed) -> Result<(), NoSuchEntity> {
        self.world.insert(entity, WalkingPace(pace))
    }

    /// How fast `entity` walks, if it can.
    pub fn walking_pace(&self, entity: EntityId) -> Option<Speed> {
        self.world.get::<WalkingPace>(entity).map(|pace| pace.0)
    }
}
