//! Spec 0275 step 2: a scenario may list the behaviours it shows (`NNNN/id`); the runner
//! accepts the list and ignores it.

use abhelm_scenario::Scenario;

const BASE: &str = r#""seed": 7, "map": { "tile_size": 1.0, "rows": [["grass", "grass"]] },
    "character": { "position": { "x": 0, "y": 0 } }, "actors": [],
    "script": [], "last_tick": 10"#;

#[test]
fn a_scenario_with_shows_loads_and_keeps_the_list() {
    let json = format!(r#"{{ {BASE}, "shows": ["0137/recognised", "0137/likened"] }}"#);
    let scenario = Scenario::from_json(&json).expect("a scenario with shows loads");
    assert_eq!(scenario.shows, ["0137/recognised", "0137/likened"]);
}

#[test]
fn a_scenario_without_shows_has_none() {
    let scenario = Scenario::from_json(&format!("{{ {BASE} }}")).expect("loads");
    assert!(scenario.shows.is_empty());
}
