//! What a command acts on and Inspect shows (Decision 0341-3).

use crate::{PerceptId, TilePosition};

/// One thing the character perceives on a tile, named so a command or Inspect can act on it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Target {
    /// A percept, while it stays perceived as the same thing.
    Percept(PerceptId),
    /// The ground of a tile in sight.
    Ground(TilePosition),
}
