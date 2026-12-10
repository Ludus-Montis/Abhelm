//! Spec 0137 step 4: a scenario has a detail map (rows of ground keys and a tile size) and a
//! position per actor (Decision 0137-4).

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::Path;

use abhelm_scenario::{Scenario, ScenarioError, load_content, run};
use abhelm_sim::snapshot::TilePositionRecord;

fn content() -> abhelm_content::CheckedContent {
    load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"))
        .expect("content/ loads")
}

/// A 3 × 2 map and `actors`.
fn scenario_json(rows: &str, actors: &str) -> String {
    format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": {rows} }}, "character": {{ "position": {{ "x": 0, "y": 0 }} }}, "actors": {actors}, "script": [], "last_tick": 10 }}"#
    )
}

const ROWS: &str = r#"[["grass", "tree", "grass"], ["camp", "grass", "brush"]]"#;

#[test]
fn an_actor_placed_off_the_map_fails_the_load_naming_the_actor() {
    let actors = r#"[{ "creature": "grey_wolf", "position": { "x": 0, "y": 0 } },
                     { "creature": "fiendish_wolf", "position": { "x": 3, "y": 1 } }]"#;
    let refused = Scenario::from_json(&scenario_json(ROWS, actors)).expect_err("off the map");
    assert!(
        matches!(&refused, ScenarioError::OffMap { actor: 1, .. }),
        "{refused:?}"
    );
    let message = refused.to_string();
    assert!(message.contains("fiendish_wolf"), "{message}");
    assert!(message.contains("(3, 1)"), "{message}");
}

#[test]
fn each_actor_starts_on_its_position() {
    let actors = r#"[{ "creature": "grey_wolf", "position": { "x": 2, "y": 1 } }]"#;
    let scenario = Scenario::from_json(&scenario_json(ROWS, actors)).expect("parses");
    let record = run(&scenario, &content()).expect("runs");
    let placed: Vec<TilePositionRecord> = record.snapshot.components["tile_position"]
        .iter()
        .map(|component| serde_json::from_value(component.value.clone()).expect("a position"))
        .collect();
    // The controlled character, spawned first, stands on `character.position`.
    assert_eq!(
        placed,
        vec![
            TilePositionRecord { x: 0, y: 0 },
            TilePositionRecord { x: 2, y: 1 }
        ]
    );
    assert_eq!(record.snapshot.detail_map.rows[1][2], "brush");
}

#[test]
fn a_ground_content_lacks_fails_the_run_naming_it() {
    let rows = r#"[["grass", "lava"]]"#;
    let actors = r#"[{ "creature": "grey_wolf", "position": { "x": 0, "y": 0 } }]"#;
    let scenario = Scenario::from_json(&scenario_json(rows, actors)).expect("parses");
    let refused = run(&scenario, &content()).expect_err("no lava in content");
    assert!(refused.to_string().contains("lava"), "{refused}");
}

#[test]
fn ragged_rows_fail_the_load() {
    let rows = r#"[["grass", "grass"], ["grass"]]"#;
    let refused = Scenario::from_json(&scenario_json(rows, "[]")).expect_err("ragged");
    assert!(refused.to_string().contains("row 1"), "{refused}");
}
