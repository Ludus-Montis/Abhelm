//! Space (Decision 0137-4): a *Facade* over a uniform grid. This module alone knows that
//! positions are tiles. Other sim code asks it for positions, distances (as [`Length`]) and
//! what is within a range; it keeps an occupancy index from tile to entities, current on
//! spawn, despawn and move, so a range query visits only the tiles in range.

mod detail_map;
mod direction;

use std::fmt;

use abhelm_quantities::Length;
use abhelm_storage::{EntityId, World};

pub use detail_map::{DetailMap, DetailMapError, GroundId};
pub use direction::Direction;

/// A tile of the detail map, by integer coordinates: `x` west to east, `y` north to south.
/// An entity's truth position, held as its component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TilePosition {
    /// Column, from the west edge.
    pub x: u32,
    /// Row, from the north edge.
    pub y: u32,
}

/// A placement that was refused; nothing moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceError {
    /// The tile is not on the map.
    OffMap(TilePosition),
    /// The world doesn't hold the entity.
    NoSuchEntity(EntityId),
}

/// The detail map and its occupancy index. Positions live on the entities; the index is
/// derived from them and rebuilt on restore.
#[derive(Debug)]
pub(crate) struct Space {
    map: DetailMap,
    /// Per tile, row-major: the entities on it, ascending by id bits.
    occupancy: Vec<Vec<EntityId>>,
}

impl Space {
    /// An empty `map`.
    pub(crate) fn new(map: DetailMap) -> Space {
        let occupancy = vec![Vec::new(); map.tile_count()];
        Space { map, occupancy }
    }

    /// `map` with the index rebuilt from the positions `world` holds.
    pub(crate) fn restored(map: DetailMap, world: &World) -> Result<Space, PlaceError> {
        let mut space = Space::new(map);
        for entity in world.each::<TilePosition>() {
            let at = world.get::<TilePosition>(entity).map(|at| *at);
            if let Some(at) = at {
                space.occupy(entity, at)?;
            }
        }
        Ok(space)
    }

    pub(crate) fn map(&self) -> &DetailMap {
        &self.map
    }

    /// Puts `entity` on `at`, off any tile it was on: a spawn's placement or a move.
    pub(crate) fn place(
        &mut self,
        world: &mut World,
        entity: EntityId,
        at: TilePosition,
    ) -> Result<(), PlaceError> {
        if !world.contains(entity) {
            return Err(PlaceError::NoSuchEntity(entity));
        }
        self.map.tile_index(at).ok_or(PlaceError::OffMap(at))?;
        self.vacate(world, entity);
        self.occupy(entity, at)?;
        world.insert(entity, at).ok();
        Ok(())
    }

    /// Takes `entity` off its tile, if it is on one: before a despawn or a move.
    pub(crate) fn vacate(&mut self, world: &World, entity: EntityId) {
        let at = world.get::<TilePosition>(entity).map(|at| *at);
        let tile = at.and_then(|at| self.map.tile_index(at));
        if let Some(occupants) = tile.and_then(|tile| self.occupancy.get_mut(tile)) {
            occupants.retain(|occupant| *occupant != entity);
        }
    }

    /// Adds `entity` to `at`'s occupants, keeping them in id order.
    fn occupy(&mut self, entity: EntityId, at: TilePosition) -> Result<(), PlaceError> {
        let tile = self.map.tile_index(at).ok_or(PlaceError::OffMap(at))?;
        let occupants = self.occupancy.get_mut(tile).ok_or(PlaceError::OffMap(at))?;
        let slot = occupants.partition_point(|occupant| occupant.to_bits() < entity.to_bits());
        occupants.insert(slot, entity);
        Ok(())
    }

    /// How far one step in `direction` goes, centre to centre.
    pub(crate) fn step_length(&self, direction: Direction) -> Length {
        direction.length(self.map.tile_size())
    }

    /// Moves `entity` one tile in `direction` if that tile is on the map and holds nothing;
    /// otherwise it stays. Either way nothing is reported: a blocked step reveals nothing
    /// (Decision 0341-2). One tile's occupancy is read, whatever the map's size.
    pub(crate) fn step(&mut self, world: &mut World, entity: EntityId, direction: Direction) {
        let Some(from) = world.get::<TilePosition>(entity).map(|at| *at) else {
            return;
        };
        let Some(to) = direction.neighbour_of(from) else {
            return;
        };
        let free = self
            .map
            .tile_index(to)
            .and_then(|tile| self.occupancy.get(tile))
            .is_some_and(Vec::is_empty);
        if free {
            self.place(world, entity, to).ok();
        }
    }

    /// The distance between the centres of two tiles.
    pub(crate) fn distance(&self, from: TilePosition, to: TilePosition) -> Length {
        let across = f64::from(from.x.abs_diff(to.x));
        let down = f64::from(from.y.abs_diff(to.y));
        Length(across.hypot(down) * self.map.tile_size().0)
    }

    /// Every tile within `range` of `at`, row-major. Visits only the square of tiles that
    /// `range` can reach.
    pub(crate) fn tiles_within(&self, at: TilePosition, range: Length) -> Vec<TilePosition> {
        let reach = self.reach(range);
        let rows = at.y.saturating_sub(reach)..at.y.saturating_add(reach).saturating_add(1);
        let columns = at.x.saturating_sub(reach)..at.x.saturating_add(reach).saturating_add(1);
        let rows = rows.start..rows.end.min(self.map.height());
        let columns = columns.start..columns.end.min(self.map.width());
        rows.flat_map(|y| columns.clone().map(move |x| TilePosition { x, y }))
            .filter(|tile| self.distance(at, *tile) <= range)
            .collect()
    }

    /// The entities on the tiles within `range` of `at`: tiles row-major, each tile's in id
    /// order. The order only makes the result canonical: treat it as a set, and never let
    /// it decide an outcome (`docs/process/sim-rules.md`).
    pub(crate) fn within(&self, at: TilePosition, range: Length) -> Vec<EntityId> {
        self.tiles_within(at, range)
            .into_iter()
            .filter_map(|tile| self.map.tile_index(tile))
            .filter_map(|tile| self.occupancy.get(tile))
            .flatten()
            .copied()
            .collect()
    }

    /// How many whole tiles `range` reaches along an axis, at most the map's longer side.
    fn reach(&self, range: Length) -> u32 {
        let longest = self.map.width().max(self.map.height());
        let tiles = (range.0 / self.map.tile_size().0)
            .floor()
            .clamp(0.0, f64::from(longest));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=longest, a u32, above; NaN casts to 0"
        )]
        let reach = tiles as u32;
        reach
    }
}

impl fmt::Display for PlaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaceError::OffMap(at) => write!(formatter, "({}, {}) is off the map", at.x, at.y),
            PlaceError::NoSuchEntity(entity) => {
                write!(formatter, "no entity {}", entity.to_bits())
            }
        }
    }
}

impl std::error::Error for PlaceError {}
