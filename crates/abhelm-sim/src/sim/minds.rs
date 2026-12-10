//! What a character holds in mind (Decision 0137-5).

use abhelm_storage::{EntityId, NoSuchEntity};

use crate::mind::Knowledge;

use super::Sim;

impl Sim {
    /// Gives `entity` the held facts `knowledge`, replacing any it held. A mind holding no
    /// facts has no `Knowledge` component.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold `entity`; nothing changes.
    pub fn seed_knowledge(
        &mut self,
        entity: EntityId,
        knowledge: Knowledge,
    ) -> Result<(), NoSuchEntity> {
        if !self.world.contains(entity) {
            return Err(NoSuchEntity(entity));
        }
        if knowledge.is_empty() {
            self.world.remove::<Knowledge>(entity);
            return Ok(());
        }
        self.world.insert(entity, knowledge)
    }

    /// The facts `entity` holds, if it holds any.
    pub fn knowledge(&self, entity: EntityId) -> Option<Knowledge> {
        self.world
            .get::<Knowledge>(entity)
            .map(|knowledge| knowledge.clone())
    }
}
