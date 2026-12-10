//! Spec 0137 step 9: the glyph view of what the character perceives. A map of the tiles in
//! sight with a glyph per percept, a list of the percepts, and an inspect panel for the
//! selected one, whose facts show their trust marks as styles (Decision 0137-5).

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};

use abhelm_api::{
    Advance, Aspect, GroundId, IdentificationTier, Likeness, PartKindId, PerceivedElement,
    PerceivedView, Percept, PerceptId, SizeComparison, StopReason, SubjectId, Tick, TileInSight,
    TilePosition, TraitId, TrustMark,
};
use abhelm_glyph::glyphs::glyph;
use abhelm_glyph::screen::{render_at, text};
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

const SIZE: (u16, u16) = (80, 24);
const WOLF: PerceptId = PerceptId(1);
const RAT: PerceptId = PerceptId(2);
const SNAKE: PerceptId = PerceptId(3);

fn tile(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y }
}

/// The ground near camp: grass, brush in the north-west corner, a lone tree and the camp.
fn ground_at(at: TilePosition) -> &'static str {
    match (at.x, at.y) {
        (0..=1, 0) | (0..=2, 1) | (0, 2) => "brush",
        (11, 0) => "tree",
        (2, 4) => "camp",
        _ => "grass",
    }
}

fn trait_fact(key: &str, mark: TrustMark) -> (Aspect, TrustMark) {
    (Aspect::Trait(TraitId::from(key)), mark)
}

fn part_fact(key: &str, mark: TrustMark) -> (Aspect, TrustMark) {
    (Aspect::Part(PartKindId::from(key)), mark)
}

fn wolf() -> Percept {
    use TrustMark::Confirmed;
    Percept {
        id: WOLF,
        at: tile(15, 1),
        tier: IdentificationTier::Kind,
        subject: Some(SubjectId::from("grey_wolf")),
        likeness: None,
        size_comparison: None,
        facts: BTreeMap::from([
            trait_fact("fears_fire", Confirmed),
            trait_fact("furred", Confirmed),
            part_fact("head", Confirmed),
            part_fact("leg", Confirmed),
            part_fact("tail", Confirmed),
        ]),
    }
}

fn giant_rat() -> Percept {
    use TrustMark::Assumed;
    Percept {
        id: RAT,
        at: tile(17, 3),
        tier: IdentificationTier::Kind,
        subject: Some(SubjectId::from("rat")),
        likeness: Some(Likeness {
            differing: BTreeSet::from([PerceivedElement::Size]),
        }),
        size_comparison: Some(SizeComparison {
            nearest: SubjectId::from("dog"),
        }),
        facts: BTreeMap::from([
            trait_fact("carries_sickness", Assumed),
            trait_fact("flees_when_cornered", Assumed),
            trait_fact("furred", Assumed),
            part_fact("head", Assumed),
            part_fact("leg", Assumed),
            part_fact("tail", Assumed),
        ]),
    }
}

fn snake() -> Percept {
    Percept {
        id: SNAKE,
        at: tile(16, 5),
        tier: IdentificationTier::Category,
        subject: Some(SubjectId::from("reptile")),
        likeness: None,
        size_comparison: Some(SizeComparison {
            nearest: SubjectId::from("human"),
        }),
        facts: BTreeMap::from([
            trait_fact("scaled", TrustMark::Assumed),
            part_fact("head", TrustMark::Open),
        ]),
    }
}

/// The slice's view: 20 by 6 tiles in sight, the character at (7, 3), three creatures.
fn slice_view() -> Advance {
    let tiles = (0..6)
        .flat_map(|y| (0..20).map(move |x| tile(x, y)))
        .map(|at| TileInSight {
            at,
            ground: GroundId::from(ground_at(at)),
        })
        .collect();
    Advance {
        reason: StopReason::NeedsDecision,
        tick: Tick(10),
        perceived: PerceivedView {
            character_at: Some(tile(7, 3)),
            tiles,
            percepts: vec![wolf(), giant_rat(), snake()],
        },
    }
}

fn rendered(selected: Option<PerceptId>) -> Buffer {
    render_at(SIZE, "near-camp", &slice_view(), selected).expect("renders")
}

const SLICE_SCREEN: &str = include_str!("golden/slice_view.txt");

#[test]
fn the_slice_view_renders_the_golden_screen() {
    assert_eq!(text(&rendered(None)), SLICE_SCREEN.trim_end());
}

/// The cells of the row holding `label`, from the label on.
fn row_after<'buffer>(buffer: &'buffer Buffer, label: &str) -> Vec<&'buffer ratatui::buffer::Cell> {
    let width = usize::from(buffer.area.width);
    buffer
        .content()
        .chunks(width)
        .find_map(|row| {
            let line: String = row.iter().map(ratatui::buffer::Cell::symbol).collect();
            let start = line.find(label)?;
            Some(
                row.iter()
                    .skip(line[..start].chars().count() + label.len())
                    .collect(),
            )
        })
        .expect("the label is on screen")
}

/// Each entry on the row after `label` (entries are apart by two or more spaces), with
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
fn the_selected_rat_lists_its_facts_assumed_and_its_size_by_a_dog() {
    let buffer = rendered(Some(RAT));
    let screen = text(&buffer);
    assert!(screen.contains("about the size of a dog"), "{screen}");
    assert!(!screen.contains("nothing more"), "{screen}");
    let traits = marked_entries(&buffer, "traits");
    let expected_traits = ["carries sickness", "flees when cornered", "furred"];
    assert_eq!(
        traits,
        expected_traits.map(|name| (name.to_owned(), true)).to_vec(),
        "{screen}"
    );
    let parts = marked_entries(&buffer, "parts");
    assert_eq!(
        parts,
        ["head", "leg", "tail"]
            .map(|key| (key.to_owned(), true))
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
            ground: GroundId::from("grass"),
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
            percepts: vec![far_wolf],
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
