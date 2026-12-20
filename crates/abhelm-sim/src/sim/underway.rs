//! What an actor is doing now, for sight to read its motion (Decision 0341-5).

use abhelm_storage::EntityId;

use crate::action::{Action, RepeatAction, Underway};

use super::Sim;

impl Sim {
    /// The action `entity` is partway through: the controlled character's started action,
    /// or the one another actor repeats. None for a body taking none (a dead one, or the
    /// controlled character awaiting a decision).
    pub fn action_underway(&self, entity: EntityId) -> Option<Action> {
        let started = self
            .world
            .get::<Underway>(entity)
            .map(|underway| underway.0);
        started.or_else(|| {
            self.world
                .get::<RepeatAction>(entity)
                .map(|repeat| repeat.0)
        })
    }
}
