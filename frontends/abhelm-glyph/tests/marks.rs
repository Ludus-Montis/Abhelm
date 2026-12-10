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

#[test]
fn the_selected_rat_is_reversed_on_the_map_and_its_visible_trait_is_green() {
    let mut view = slice_view();
    view.perceived.percepts[1]
        .facts
        .insert(Aspect::Trait(TraitId::from("furred")), TrustMark::Visible);
    let buffer = render_at(SIZE, "near-camp", &view, Some(RAT)).expect("renders");
    let screen = text(&buffer);
    let rat = cell(&buffer, 1 + 2 * 17, 2 + 3);
    assert_eq!(rat.symbol(), "r", "{screen}");
    assert!(rat.modifier.contains(Modifier::REVERSED), "{screen}");
    let wolf = cell(&buffer, 1 + 2 * 15, 2 + 1);
    assert!(!wolf.modifier.contains(Modifier::REVERSED), "{screen}");
    let furred = row_after(&buffer, "traits")
        .into_iter()
        .rfind(|cell| cell.symbol() == "f")
        .expect("furred, the last trait, is listed");
    assert_eq!(furred.fg, Color::Green, "{screen}");
}

#[test]
fn the_inspect_title_is_the_legend_of_the_marks() {
    let screen = text(&rendered(None));
    assert!(
        screen.contains("Inspect  confirmed  heard  assumed  visible  ? open"),
        "{screen}"
    );
}

#[test]
fn confirmed_is_bright_and_assumed_is_italic() {
    let wolf = rendered(Some(WOLF));
    let bright = row_after(&wolf, "traits")
        .into_iter()
        .find(|cell| cell.symbol() == "f")
        .expect("a trait");
    assert_eq!(bright.fg, Color::White);
    let rat = rendered(Some(RAT));
    let italic = row_after(&rat, "traits")
        .into_iter()
        .find(|cell| cell.symbol() == "c")
        .expect("a trait");
    assert!(italic.modifier.contains(Modifier::ITALIC));
}
