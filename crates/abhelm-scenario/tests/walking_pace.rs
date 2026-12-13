//! Spec 0341 step 1: a scenario's character takes an optional `walking_pace`, in metres per
//! second, and steps over it (Decision 0341-2).

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use abhelm_api::{AdvanceError, Command, Direction, StopCondition, StopReason, Tick, TilePosition};
use abhelm_content::CheckedContent;
use abhelm_scenario::{Scenario, start};

fn scenario(character: &str) -> Scenario {
    let json = format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass", "grass"]] }},
             "character": {character}, "actors": [], "script": [], "last_tick": 100 }}"#
    );
    Scenario::from_json(&json).expect("parses")
}

fn content() -> CheckedContent {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    abhelm_scenario::load_content(&root).expect("the content loads")
}

#[test]
fn a_character_with_a_walking_pace_steps_over_it() {
    let scenario = scenario(r#"{ "position": { "x": 0, "y": 0 }, "walking_pace": 1.4 }"#);
    let mut port = start(&scenario, &content()).expect("starts");

    let advance = port
        .advance(
            vec![Command::Move(Direction::East)],
            StopCondition::NeedsDecision,
        )
        .expect("steps");

    assert_eq!(advance.reason, StopReason::NeedsDecision);
    assert_eq!(advance.tick, Tick(714));
    assert_eq!(
        advance.perceived.character_at,
        Some(TilePosition { x: 1, y: 0 })
    );
}

#[test]
fn a_character_without_a_walking_pace_cannot_step() {
    let scenario = scenario(r#"{ "position": { "x": 0, "y": 0 } }"#);
    let mut port = start(&scenario, &content()).expect("starts");

    let refused = port.advance(
        vec![Command::Move(Direction::East)],
        StopCondition::NeedsDecision,
    );

    assert_eq!(refused.err(), Some(AdvanceError::CannotWalk));
}

#[test]
fn a_scripted_move_names_one_of_eight_directions() {
    let directions = [
        ("north", Direction::North),
        ("north_east", Direction::NorthEast),
        ("east", Direction::East),
        ("south_east", Direction::SouthEast),
        ("south", Direction::South),
        ("south_west", Direction::SouthWest),
        ("west", Direction::West),
        ("north_west", Direction::NorthWest),
    ];
    for (name, direction) in directions {
        let json = format!(
            r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass"]] }},
                 "character": {{ "position": {{ "x": 0, "y": 0 }} }}, "actors": [],
                 "script": [{{ "tick": 0, "command": {{ "move": "{name}" }} }}],
                 "last_tick": 100 }}"#
        );

        let script = Scenario::from_json(&json)
            .expect("parses")
            .command_script()
            .expect("a script");

        assert_eq!(script.entries, vec![(Tick(0), Command::Move(direction))]);
    }
}
