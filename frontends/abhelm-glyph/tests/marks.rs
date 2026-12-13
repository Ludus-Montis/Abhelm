//! Spec 0275 step 8: the glyph view draws trust marks by colour and style, creature
//! colour and the selection marker.

mod slice_fixtures;

use abhelm_api::{Aspect, TraitId, TrustMark};
use abhelm_glyph::screen::{render_at, text};
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use slice_fixtures::{RAT, SIZE, WOLF, rendered, row_after, slice_view};

/// The cell at `(x, y)` of `buffer`.
fn cell(buffer: &Buffer, x: u16, y: u16) -> &ratatui::buffer::Cell {
    &buffer[(x, y)]
}

#[test]
fn creature_glyphs_have_their_own_colour_apart_from_ground() {
    let buffer = rendered(None);
    // Map panel: border at x 0, y 1; tile (x, y) is at cell (1 + 2x, 2 + y) with the
    // view's first tile at the panel's top-left.
    let wolf = cell(&buffer, 1 + 2 * 15, 2 + 1);
    assert_eq!(wolf.symbol(), "w");
    assert_eq!(wolf.fg, abhelm_glyph::glyphs::CREATURE_COLOUR);
    let ground = cell(&buffer, 1 + 2 * 3, 2);
    assert_eq!(ground.fg, Color::DarkGray);
}

/// The selected tile is bracketed, `[r]`, in the cells either side of its glyph, so it shows
/// in the stills as on screen.
#[test]
fn the_selected_rat_is_bracketed_on_the_map_and_its_visible_trait_is_green() {
    let mut view = slice_view();
    view.perceived.percepts[1]
        .recognised
        .facts
        .insert(Aspect::Trait(TraitId::from("furred")), TrustMark::Visible);
    let buffer = render_at(SIZE, "near-camp", &view, Some(RAT)).expect("renders");
    let screen = text(&buffer);
    let (rat_x, rat_y) = (1 + 2 * 17, 2 + 3);
    assert_eq!(cell(&buffer, rat_x, rat_y).symbol(), "r", "{screen}");
    assert_eq!(cell(&buffer, rat_x - 1, rat_y).symbol(), "[", "{screen}");
    assert_eq!(cell(&buffer, rat_x + 1, rat_y).symbol(), "]", "{screen}");
    let (wolf_x, wolf_y) = (1 + 2 * 15, 2 + 1);
    assert_ne!(cell(&buffer, wolf_x - 1, wolf_y).symbol(), "[", "{screen}");
    assert_ne!(cell(&buffer, wolf_x + 1, wolf_y).symbol(), "]", "{screen}");
    let furred = row_after(&buffer, "traits")
        .into_iter()
        .rfind(|cell| cell.symbol() == "f")
        .expect("furred, the last trait, is listed");
    assert_eq!(furred.fg, Color::Green, "{screen}");
}

/// A selected tile on the map's west edge keeps the panel's border: only `]` is drawn.
#[test]
fn a_selected_tile_on_the_west_edge_keeps_the_border() {
    let mut view = slice_view();
    view.perceived.percepts[1].at = slice_fixtures::tile(0, 3);
    let buffer = render_at(SIZE, "near-camp", &view, Some(RAT)).expect("renders");
    let screen = text(&buffer);
    assert_eq!(cell(&buffer, 0, 2 + 3).symbol(), "│", "{screen}");
    assert_eq!(cell(&buffer, 2, 2 + 3).symbol(), "]", "{screen}");
}

/// Reverse video, which the list marks its selected percept with, shows in the stills: the
/// cell is painted with its colours swapped.
#[test]
fn a_reversed_cell_is_rasterised_with_its_colours_swapped() {
    use ratatui::layout::Rect;
    use ratatui::style::Style;
    let mut plain = Buffer::empty(Rect::new(0, 0, 1, 1));
    let (ink, paper) = (Color::Rgb(1, 2, 3), Color::Rgb(4, 5, 6));
    plain[(0, 0)]
        .set_char(' ')
        .set_style(Style::new().fg(ink).bg(paper));
    let mut reversed = plain.clone();
    reversed[(0, 0)].set_style(Style::new().add_modifier(Modifier::REVERSED));

    // The cell's last pixel: a blank glyph lights none of its pixels.
    let pixel = |buffer: &Buffer| {
        let picture = abhelm_glyph::raster::ppm(buffer);
        picture[picture.len() - 3..].to_vec()
    };

    assert_eq!(
        pixel(&plain),
        vec![4, 5, 6],
        "a blank cell shows its background"
    );
    assert_eq!(
        pixel(&reversed),
        vec![1, 2, 3],
        "reversed, it shows its foreground"
    );
}

#[test]
fn the_inspect_title_is_the_legend_of_the_marks() {
    let screen = text(&rendered(None));
    assert!(
        screen.contains("Inspect  confirmed  heard  visible  ? open"),
        "{screen}"
    );
}

#[test]
fn confirmed_is_bright_and_heard_is_plain() {
    let wolf = rendered(Some(WOLF));
    let bright = row_after(&wolf, "traits")
        .into_iter()
        .find(|cell| cell.symbol() == "f")
        .expect("a trait");
    assert_eq!(bright.fg, Color::White);
    let rat = rendered(Some(RAT));
    let plain = row_after(&rat, "traits")
        .into_iter()
        .find(|cell| cell.symbol() == "c")
        .expect("a trait");
    assert!(plain.modifier.is_empty());
}
