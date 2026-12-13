//! The map of the tiles in sight: each tile's ground glyph (by the held ground it is
//! identified as; `?` in the visible mark's style when seen but not known, Decision
//! 0341-4), each percept's glyph on its believed tile, and `@` where the character stands. Two cells a tile, so the map reads
//! square. A view larger than the panel is cropped around the character.

use abhelm_api::{PerceivedGround, PerceivedView, PerceptId, TilePosition, TrustMark};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Block;

use crate::glyphs::{CREATURE_COLOUR, glyph, ground_glyph};
use crate::inspect::mark_style;

/// Cells a tile takes across at scale 1; a tile is one cell down, so the map reads square.
const CELLS_ACROSS: u16 = 2;

/// Draws `view`'s map into `area` under `title`, the tile of the `selected` percept in
/// reverse video. The map is scaled up in whole tiles to fill the panel.
pub fn draw(
    canvas: &mut Frame,
    area: Rect,
    title: &str,
    view: &PerceivedView,
    selected: Option<PerceptId>,
) {
    let block = Block::bordered().title(format!(" {title} "));
    let inner = block.inner(area);
    canvas.render_widget(block, area);
    let scale = scale(view, inner);
    let across = CELLS_ACROSS * scale;
    let columns = u32::from(inner.width / across);
    let rows = u32::from(inner.height / scale);
    let Some(origin) = origin(view, columns, rows) else {
        return;
    };
    let buffer = canvas.buffer_mut();
    for tile in &view.tiles {
        let at = Cell::new(inner, origin, scale, tile.at);
        at.put(
            buffer,
            ground_glyph(&tile.ground),
            ground_style(&tile.ground),
        );
    }
    // In reverse, so on a shared tile the first percept in the view's order shows.
    // The character last, so `@` shows over anything sharing its tile.
    let (own, others): (Vec<_>, Vec<_>) = view.percepts.iter().partition(|percept| percept.is_self);
    for percept in others.into_iter().rev().chain(own) {
        let colour = if percept.is_self {
            Color::Yellow
        } else {
            CREATURE_COLOUR
        };
        let mut style = Style::new().add_modifier(Modifier::BOLD).fg(colour);
        if selected == Some(percept.id) {
            style = style.add_modifier(Modifier::REVERSED);
        }
        let at = Cell::new(inner, origin, scale, percept.at);
        let shown = if percept.is_self {
            '@'
        } else {
            glyph(percept.subject.as_ref())
        };
        at.put(buffer, shown, style);
    }
}

/// A held ground in grey; one seen but not known in the visible mark's style (Decision 0275-5).
fn ground_style(ground: &PerceivedGround) -> Style {
    if ground.description.identified_as.is_some() {
        Style::new().fg(Color::DarkGray)
    } else {
        mark_style(TrustMark::Visible)
    }
}

/// The tile drawn in the panel's top-left cell: the character centred, kept within the tiles
/// in sight. None when nothing is in sight.
fn origin(view: &PerceivedView, columns: u32, rows: u32) -> Option<TilePosition> {
    let least_x = view.tiles.iter().map(|tile| tile.at.x).min()?;
    let least_y = view.tiles.iter().map(|tile| tile.at.y).min()?;
    let most_x = view.tiles.iter().map(|tile| tile.at.x).max()?;
    let most_y = view.tiles.iter().map(|tile| tile.at.y).max()?;
    let centre = view.character_at.unwrap_or(TilePosition {
        x: least_x,
        y: least_y,
    });
    Some(TilePosition {
        x: centred(centre.x, columns, least_x, most_x),
        y: centred(centre.y, rows, least_y, most_y),
    })
}

/// The first of `span` lines that puts `centre` mid-span, kept within `least..=most`.
fn centred(centre: u32, span: u32, least: u32, most: u32) -> u32 {
    let last_start = (most + 1).saturating_sub(span).max(least);
    centre.saturating_sub(span / 2).clamp(least, last_start)
}

/// The largest whole-tile scale at which every tile in sight fits `inner`; 1 when the view
/// is larger than the panel.
fn scale(view: &PerceivedView, inner: Rect) -> u16 {
    let span = |axis: fn(&TilePosition) -> u32| {
        let tiles = view.tiles.iter().map(|tile| axis(&tile.at));
        let (least, most) = (tiles.clone().min()?, tiles.max()?);
        u16::try_from(most - least + 1).ok()
    };
    let (Some(columns), Some(rows)) = (span(|at| at.x), span(|at| at.y)) else {
        return 1;
    };
    (inner.width / (CELLS_ACROSS * columns))
        .min(inner.height / rows)
        .max(1)
}

/// Where a tile's glyph goes on the screen, if it falls inside the panel.
struct Cell {
    x: Option<u16>,
    y: Option<u16>,
    inner: Rect,
}

impl Cell {
    fn new(inner: Rect, origin: TilePosition, scale: u16, at: TilePosition) -> Self {
        let place = |tile: u32, from: u32, cells: u16, start: u16| {
            let tiles = u16::try_from(tile.checked_sub(from)?).ok()?;
            tiles.checked_mul(cells)?.checked_add(start)
        };
        Self {
            x: place(at.x, origin.x, CELLS_ACROSS * scale, inner.x),
            y: place(at.y, origin.y, scale, inner.y),
            inner,
        }
    }

    /// Draws `symbol` in the tile's first cell.
    fn put(&self, buffer: &mut Buffer, symbol: char, style: Style) {
        if let (Some(x), Some(y)) = (self.x, self.y)
            && x < self.inner.right()
            && y < self.inner.bottom()
        {
            buffer[(x, y)].set_char(symbol).set_style(style);
        }
    }
}
