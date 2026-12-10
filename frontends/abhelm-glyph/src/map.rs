//! The map of the tiles in sight: each tile's ground glyph, each percept's glyph on its
//! believed tile, and `@` where the character stands. Two cells a tile, so the map reads
//! square. A view larger than the panel is cropped around the character.

use abhelm_api::{PerceivedView, TilePosition};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Block;

use crate::glyphs::{glyph, ground_glyph};

/// Cells a tile takes across.
const CELLS_ACROSS: u16 = 2;

/// Draws `view`'s map into `area` under `title`.
pub fn draw(canvas: &mut Frame, area: Rect, title: &str, view: &PerceivedView) {
    let block = Block::bordered().title(format!(" {title} "));
    let inner = block.inner(area);
    canvas.render_widget(block, area);
    let columns = u32::from(inner.width / CELLS_ACROSS);
    let rows = u32::from(inner.height);
    let Some(origin) = origin(view, columns, rows) else {
        return;
    };
    let buffer = canvas.buffer_mut();
    let ground = Style::new().fg(Color::DarkGray);
    for tile in &view.tiles {
        put(
            buffer,
            inner,
            origin,
            tile.at,
            ground_glyph(&tile.ground),
            ground,
        );
    }
    // In reverse, so on a shared tile the first percept in the view's order shows.
    for percept in view.percepts.iter().rev() {
        let style = Style::new().add_modifier(Modifier::BOLD);
        put(
            buffer,
            inner,
            origin,
            percept.at,
            glyph(percept.subject.as_ref()),
            style,
        );
    }
    if let Some(here) = view.character_at {
        let style = Style::new().add_modifier(Modifier::BOLD).fg(Color::Yellow);
        put(buffer, inner, origin, here, '@', style);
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

/// Draws `symbol` for the tile `at`, if it falls inside `inner`.
fn put(
    buffer: &mut Buffer,
    inner: Rect,
    origin: TilePosition,
    at: TilePosition,
    symbol: char,
    style: Style,
) {
    let (Some(across), Some(down)) = (at.x.checked_sub(origin.x), at.y.checked_sub(origin.y))
    else {
        return;
    };
    let (Ok(across), Ok(down)) = (u16::try_from(across), u16::try_from(down)) else {
        return;
    };
    let Some(x) = across
        .checked_mul(CELLS_ACROSS)
        .and_then(|cells| cells.checked_add(inner.x))
    else {
        return;
    };
    let Some(y) = down.checked_add(inner.y) else {
        return;
    };
    if x < inner.right() && y < inner.bottom() {
        buffer[(x, y)].set_char(symbol).set_style(style);
    }
}
