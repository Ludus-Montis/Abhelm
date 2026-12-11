//! A step on the tile grid (Decision 0341-2): one of eight directions. As `TilePosition` is a
//! place on the grid, `Direction` is a move on it; both stay inside the space module.

use abhelm_quantities::Length;

use super::TilePosition;

/// One of the eight ways to step to a neighbouring tile. North is toward row 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    /// Toward row 0.
    North,
    /// Up and to the right.
    NorthEast,
    /// To the right.
    East,
    /// Down and to the right.
    SouthEast,
    /// Down.
    South,
    /// Down and to the left.
    SouthWest,
    /// To the left.
    West,
    /// Up and to the left.
    NorthWest,
}

impl Direction {
    /// The change in column and row one step makes.
    const fn offset(self) -> (i64, i64) {
        match self {
            Direction::North => (0, -1),
            Direction::NorthEast => (1, -1),
            Direction::East => (1, 0),
            Direction::SouthEast => (1, 1),
            Direction::South => (0, 1),
            Direction::SouthWest => (-1, 1),
            Direction::West => (-1, 0),
            Direction::NorthWest => (-1, -1),
        }
    }

    /// Whether the step crosses a corner: it is longer than the tile's side.
    pub(super) const fn is_diagonal(self) -> bool {
        let (across, down) = self.offset();
        across != 0 && down != 0
    }

    /// The tile one step from `from`, if its coordinates exist (the map may still lack it).
    pub(super) fn neighbour_of(self, from: TilePosition) -> Option<TilePosition> {
        let (across, down) = self.offset();
        Some(TilePosition {
            x: u32::try_from(i64::from(from.x) + across).ok()?,
            y: u32::try_from(i64::from(from.y) + down).ok()?,
        })
    }

    /// The length of one step across tiles of `tile_size`: the side, or the side × √2.
    pub(super) fn length(self, tile_size: Length) -> Length {
        if self.is_diagonal() {
            Length(tile_size.0 * std::f64::consts::SQRT_2)
        } else {
            tile_size
        }
    }
}
