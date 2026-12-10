//! What creatures are made of (Decision 0078-3).

use abhelm_storage::{EntityId, NoSuchEntity};

use crate::body::Body;

use super::Sim;

impl Sim {
    /// Gives `entity` `body`, replacing any it had: a copy of its plan at spawn.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold `entity`; nothing changes.
    pub fn give_body(&mut self, entity: EntityId, body: Body) -> Result<(), NoSuchEntity> {
        self.world.insert(entity, body)
    }

    /// The body `entity` owns, if it has one.
    pub fn body(&self, entity: EntityId) -> Option<Body> {
        self.world.get::<Body>(entity).map(|body| body.clone())
    }
}
