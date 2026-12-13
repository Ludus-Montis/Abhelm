//! Spec 0137 step 9: the glyph view of what the character perceives. A map of the tiles in
//! sight with a glyph per percept, a list of the percepts, and an inspect panel for the
//! selected one, whose facts show their trust marks as styles (Decision 0137-5).

mod slice_fixtures;

use slice_fixtures::{RAT, SIZE, SNAKE, WOLF, character, rendered, row_after, tile, wolf};

use abhelm_api::{Advance, PerceivedView, Percept, StopReason, SubjectId, Tick, TileInSight};
use abhelm_glyph::glyphs::glyph;
use abhelm_glyph::screen::{render_at, text};
use ratatui::buffer::Buffer;
use ratatui::style::Modifier;

const SLICE_SCREEN: &str = include_str!("golden/slice_view.txt");

#[test]
fn the_slice_view_renders_the_golden_screen() {
    assert_eq!(text(&rendered(None)), SLICE_SCREEN.trim_end());
}

/// whether every cell of it is drawn dim.
fn marked_entries(buffer: &Buffer, label: &str) -> Vec<(String, bool)> {
    let cells: Vec<(String, bool)> = row_after(buffer, label)
        .into_iter()
        .take_while(|cell| cell.symbol() != "│")
        .map(|cell| {
            (
                cell.symbol().to_owned(),
                cell.modifier.contains(Modifier::DIM),
            )
        })
        .collect();
    let mut entries: Vec<(String, bool)> = Vec::new();
    let mut gap = 2;
    for (symbol, dim) in cells {
        if symbol == " " {
            gap += 1;
            continue;
        }
        match entries.last_mut() {
            Some((entry, entry_dim)) if gap < 2 => {
                entry.push_str(&" ".repeat(gap));
                entry.push_str(&symbol);
                *entry_dim &= dim;
            }
            _ => entries.push((symbol, dim)),
        }
        gap = 0;
    }
    entries
}

#[test]
fn the_selected_rat_lists_its_held_facts_and_its_size_by_a_dog() {
    let buffer = rendered(Some(RAT));
    let screen = text(&buffer);
    assert!(screen.contains("A rat the size of a dog"), "{screen}");
    assert!(
        !screen.contains("giant_rat") && !screen.contains("giant rat"),
        "{screen}"
    );
    assert!(!screen.contains("nothing more"), "{screen}");
    let traits = marked_entries(&buffer, "traits");
    let expected_traits = ["carries sickness", "flees when cornered", "furred"];
    assert_eq!(
        traits,
        expected_traits
            .map(|name| (name.to_owned(), false))
            .to_vec(),
        "{screen}"
    );
    let parts = marked_entries(&buffer, "parts");
    assert_eq!(
        parts,
        ["head", "leg", "tail"]
            .map(|key| (key.to_owned(), false))
            .to_vec(),
        "{screen}"
    );
}

#[test]
fn an_unknown_subject_key_has_the_glyph_question_mark() {
    assert_eq!(glyph(Some(&SubjectId::from("barn_owl"))), '?');
    assert_eq!(glyph(None), '?');
    assert_eq!(glyph(Some(&SubjectId::from("rat"))), 'r');
}

#[test]
fn confirmed_facts_are_bold_and_open_facts_are_a_question_mark() {
    let wolf = rendered(Some(WOLF));
    let bold = row_after(&wolf, "traits")
        .into_iter()
        .filter(|cell| cell.symbol().trim().len() == 1 && cell.symbol() != "│")
        .all(|cell| cell.modifier.contains(Modifier::BOLD));
    assert!(bold, "{}", text(&wolf));
    let snake = rendered(Some(SNAKE));
    assert_eq!(
        marked_entries(&snake, "parts"),
        vec![("?".to_owned(), false)],
        "{}",
        text(&snake)
    );
}

#[test]
fn a_view_wider_than_the_map_is_cropped_around_the_character() {
    // 40 tiles across; the map panel holds 20, so the character at x 30 is drawn in the
    // middle of the panel's last 20 tiles, and the wolf at x 5 falls outside it.
    let tiles = (0..40)
        .map(|x| TileInSight {
            at: tile(x, 0),
            ground: slice_fixtures::held_ground("grass"),
        })
        .collect();
    let far_wolf = Percept {
        at: tile(5, 0),
        ..wolf()
    };
    let advance = Advance {
        reason: StopReason::NeedsDecision,
        tick: Tick(10),
        perceived: PerceivedView {
            character_at: Some(tile(30, 0)),
            tiles,
            percepts: vec![far_wolf, character(tile(30, 0))],
        },
    };
    let screen = text(&render_at(SIZE, "wide", &advance, None).expect("renders"));
    let map_row = screen.lines().nth(2).expect("the map's first row");
    let map: String = map_row.chars().skip(1).take(40).collect();
    assert_eq!(
        map.chars().position(|cell| cell == '@'),
        Some(20),
        "{screen}"
    );
    assert!(!map.contains('w'), "{screen}");
}

#[test]
fn the_selected_snake_is_headed_a_reptile_the_size_of_a_human() {
    let screen = text(&rendered(Some(SNAKE)));
    assert!(screen.contains("A reptile the size of a human"), "{screen}");
}

/// Spec 0341 step 5: a held ground is drawn by its identification, one seen but not known
/// as `?` in the visible mark's style (Decisions 0341-4, 0275-5).
#[test]
fn an_unheld_ground_is_drawn_with_the_seen_not_known_mark() {
    let tiles = (0..40)
        .map(|x| TileInSight {
            at: tile(x, 0),
            ground: if x == 31 {
                abhelm_api::PerceivedGround::default()
            } else {
                slice_fixtures::held_ground("grass")
            },
        })
        .collect();
    let advance = Advance {
        reason: StopReason::NeedsDecision,
        tick: Tick(10),
        perceived: PerceivedView {
            character_at: Some(tile(30, 0)),
            tiles,
            percepts: vec![character(tile(30, 0))],
        },
    };

    let buffer = render_at(SIZE, "grounds", &advance, None).expect("renders");

    // The map starts one cell in and two rows down; the character's tile is at cell 20.
    let held = &buffer[(1 + 18, 2)];
    let unheld = &buffer[(1 + 22, 2)];
    assert_eq!(held.symbol(), ".", "{}", text(&buffer));
    assert_eq!(unheld.symbol(), "?", "{}", text(&buffer));
    assert_eq!(unheld.fg, ratatui::style::Color::Green);
    assert_ne!(held.fg, ratatui::style::Color::Green);
}
