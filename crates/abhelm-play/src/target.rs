//! The look cursor and the tile stack under it (Decision 0341-3).

use abhelm_api::{Direction, PerceivedView, Target, TilePosition};

/// The tile in sight the player is looking at; its [`TileStack`] holds the target.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LookCursor {
    /// The tile looked at.
    pub at: TilePosition,
}

/// Everything perceived on one tile: its percepts in percept id order, then its ground.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileStack {
    /// The targets, in stack order; never empty for a tile in sight.
    pub entries: Vec<Target>,
}

impl TileStack {
    /// The stack of `at` in `view`; empty when `at` is not in sight.
    pub fn of(view: &PerceivedView, at: TilePosition) -> Self {
        let mut entries = Vec::new();
        if view.tiles.iter().any(|tile| tile.at == at) {
            let mut ids: Vec<_> = view
                .percepts
                .iter()
                .filter(|percept| percept.at == at)
                .map(|percept| percept.id)
                .collect();
            ids.sort();
            entries.extend(ids.into_iter().map(Target::Percept));
            entries.push(Target::Ground(at));
        }
        Self { entries }
    }
}

impl LookCursor {
    /// The cursor on the self percept's tile; none when the character is on no tile.
    pub fn on_self(view: &PerceivedView) -> Option<Self> {
        let at = view
            .percepts
            .iter()
            .find(|percept| percept.is_self)
            .map(|percept| percept.at)
            .or(view.character_at)?;
        Some(Self { at })
    }

    /// The cursor one tile toward `direction`, or `self` when that tile is not in sight.
    #[must_use]
    pub fn moved(self, direction: Direction, view: &PerceivedView) -> Self {
        let (dx, dy) = match direction {
            Direction::North => (0, -1),
            Direction::NorthEast => (1, -1),
            Direction::East => (1, 0),
            Direction::SouthEast => (1, 1),
            Direction::South => (0, 1),
            Direction::SouthWest => (-1, 1),
            Direction::West => (-1, 0),
            Direction::NorthWest => (-1, -1),
        };
        let (Some(x), Some(y)) = (
            self.at.x.checked_add_signed(dx),
            self.at.y.checked_add_signed(dy),
        ) else {
            return self;
        };
        let at = TilePosition { x, y };
        if view.tiles.iter().any(|tile| tile.at == at) {
            Self { at }
        } else {
            self
        }
    }
}
