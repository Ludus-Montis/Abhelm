//! Death as a state (Decision 0341-5, design 09: state kinds are components): a slain body
//! gains [`Dead`] on the same entity, lies down and stops acting.

use abhelm_storage::EntityId;

use crate::action::{RepeatAction, Underway};
use crate::body::{Dead, Posture};

use super::Sim;

impl Sim {
    /// Whether `entity` has died.
    pub fn is_dead(&self, entity: EntityId) -> bool {
        self.world.get::<Dead>(entity).is_some()
    }

    /// How `entity`'s body is held: standing unless something laid it down.
    pub fn posture(&self, entity: EntityId) -> Posture {
        self.world
            .get::<Posture>(entity)
            .map(|posture| *posture)
            .unwrap_or_default()
    }

    /// `actor`'s slay resolves: `target` dies if it is alive and in reach, on `actor`'s tile
    /// or an adjacent one; otherwise nothing changes. Reads two tiles, whatever the world
    /// holds.
    pub(super) fn slay(&mut self, actor: EntityId, target: EntityId) {
        let in_reach = match (self.position(actor), self.position(target)) {
            (Some(from), Some(to)) => from.x.abs_diff(to.x) <= 1 && from.y.abs_diff(to.y) <= 1,
            _ => false,
        };
        if !in_reach || self.is_dead(target) {
            return;
        }
        // In reach means placed, so the world holds it and neither insert can fail.
        self.world.insert(target, Dead).ok();
        self.world.insert(target, Posture::Lying).ok();
        self.world.remove::<RepeatAction>(target);
        self.world.remove::<Underway>(target);
    }
}
