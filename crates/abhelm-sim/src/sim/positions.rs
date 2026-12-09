//! Where things are: the sim's questions to the space module (Decision 0137-4).

use abhelm_quantities::Metres;
use abhelm_storage::EntityId;

use crate::space::{DetailMap, PlaceError, TilePosition};

use super::Sim;

impl Sim {
    /// The detail map the world is on.
    pub fn detail_map(&self) -> &DetailMap {
        self.space.map()
    }

    /// Puts `entity` on `at`: its placement after a spawn, or a move.
    ///
    /// # Errors
    /// [`PlaceError`]; nothing moves.
    pub fn place(&mut self, entity: EntityId, at: TilePosition) -> Result<(), PlaceError> {
        self.space.place(&mut self.world, entity, at)
    }

    /// The tile `entity` is on, if it is on one.
    pub fn position(&self, entity: EntityId) -> Option<TilePosition> {
        self.world.get::<TilePosition>(entity).map(|at| *at)
    }

    /// The distance between two placed entities.
    pub fn distance(&self, from: EntityId, to: EntityId) -> Option<Metres> {
        Some(
            self.space
                .distance(self.position(from)?, self.position(to)?),
        )
    }

    /// Every tile within `range` of `at`, row-major; only those tiles are visited.
    pub fn tiles_within(&self, at: TilePosition, range: Metres) -> Vec<TilePosition> {
        self.space.tiles_within(at, range)
    }

    /// The entities within `range` of `at`: tiles row-major, each tile's in id order. The
    /// order only makes the result canonical: treat it as a set, and never let it decide an
    /// outcome.
    pub fn within(&self, at: TilePosition, range: Metres) -> Vec<EntityId> {
        self.space.within(at, range)
    }
}
