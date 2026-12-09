//! The detail map (Decision 0137-4): a rectangle of tiles, one ground per tile, and a tile
//! size that is a length.

use std::fmt;

use abhelm_quantities::Length;

use super::TilePosition;

/// A ground's key as the sim holds it: the content entry a tile is made of
/// (`abhelm_content::GroundId`, checked against content when the scenario loads).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GroundId(pub String);

impl From<&str> for GroundId {
    fn from(id: &str) -> Self {
        GroundId(id.to_owned())
    }
}

/// A local map: `width` × `height` tiles of `tile_size`, each with one ground.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailMap {
    width: u32,
    height: u32,
    tile_size: Length,
    /// Row-major: the tile at (x, y) is at `y * width + x`.
    grounds: Vec<GroundId>,
}

/// A detail map that can't be built.
#[derive(Debug, Clone, PartialEq)]
pub enum DetailMapError {
    /// The rows are not all as long as the first.
    RaggedRow {
        /// The first row of another length, from 0.
        row: usize,
    },
    /// More rows or columns than a tile coordinate holds.
    TooLarge,
    /// A tile size that is not a positive, finite length.
    TileSize(Length),
}

impl DetailMap {
    /// The map `rows` describe, north row first, each row west to east.
    ///
    /// # Errors
    /// [`DetailMapError`] for ragged rows, too many tiles or a tile size that isn't one.
    pub fn from_rows(rows: Vec<Vec<GroundId>>, tile_size: Length) -> Result<Self, DetailMapError> {
        if !(tile_size.0.is_finite() && tile_size.0 > 0.0) {
            return Err(DetailMapError::TileSize(tile_size));
        }
        let columns = rows.first().map_or(0, Vec::len);
        if let Some(row) = rows.iter().position(|row| row.len() != columns) {
            return Err(DetailMapError::RaggedRow { row });
        }
        let width = u32::try_from(columns).map_err(|_| DetailMapError::TooLarge)?;
        let height = u32::try_from(rows.len()).map_err(|_| DetailMapError::TooLarge)?;
        Ok(DetailMap {
            width,
            height,
            tile_size,
            grounds: rows.into_iter().flatten().collect(),
        })
    }

    /// A map with no tiles: nothing can be placed on it.
    pub(crate) fn empty() -> Self {
        DetailMap {
            width: 0,
            height: 0,
            tile_size: Length(1.0),
            grounds: Vec::new(),
        }
    }

    /// Tiles west to east.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Tiles north to south.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The length of a tile's side.
    pub fn tile_size(&self) -> Length {
        self.tile_size
    }

    /// The ground of the tile at `at`, if the map holds it.
    pub fn ground(&self, at: TilePosition) -> Option<&GroundId> {
        self.tile_index(at)
            .and_then(|index| self.grounds.get(index))
    }

    /// The rows of ground keys, north first: what [`DetailMap::from_rows`] takes.
    pub fn rows(&self) -> Vec<Vec<GroundId>> {
        self.grounds
            .chunks(self.width.max(1) as usize)
            .map(<[GroundId]>::to_vec)
            .collect()
    }

    /// Where `at` sits in a row-major per-tile list, if the map holds it.
    pub(crate) fn tile_index(&self, at: TilePosition) -> Option<usize> {
        (at.x < self.width && at.y < self.height)
            .then(|| at.y as usize * self.width as usize + at.x as usize)
    }

    /// How many tiles the map holds.
    pub(crate) fn tile_count(&self) -> usize {
        self.grounds.len()
    }
}

impl fmt::Display for DetailMapError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DetailMapError::RaggedRow { row } => {
                write!(formatter, "row {row} is not as long as the first")
            }
            DetailMapError::TooLarge => write!(formatter, "too many tiles in a row or column"),
            DetailMapError::TileSize(size) => {
                write!(formatter, "a tile size of {} m is not a length", size.0)
            }
        }
    }
}

impl std::error::Error for DetailMapError {}
