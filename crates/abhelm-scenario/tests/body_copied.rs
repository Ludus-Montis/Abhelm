//! Spec 0137 step 6a: each actor's body plan and size are copied into the creature at spawn
//! (Decision 0078-3), and the controlled character stands on the scenario's
//! `character.position` (the owner, on #150). Sensing (step 6b) reads both.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use abhelm_content::{CheckedContent, ContentFile, Sense, load};
use abhelm_quantities::Length;
use abhelm_scenario::{Scenario, ScenarioError, build};
use abhelm_sim::body::{Body, PartId, PartKindId};
use abhelm_sim::sim::Sim;
use abhelm_sim::space::TilePosition;

fn content() -> CheckedContent {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let files: Vec<ContentFile> = [
        "creatures/wolves.json",
        "traits/coverings.json",
        "traits/fire.json",
        "traits/know_your_enemy.json",
        "body_plans/quadruped.json",
        "classifications/forms.json",
        "traits/grounds.json",
        "grounds/near_camp.json",
    ]
    .iter()
    .map(|path| ContentFile::read(root.join(path)).expect("a content file"))
    .collect();
    load(&files).expect("the content loads")
}

fn scenario_json(character: &str) -> String {
    format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass", "grass", "grass"]] }},
             {character}
             "actors": [
               {{ "creature": "grey_wolf", "position": {{ "x": 1, "y": 0 }} }},
               {{ "creature": "fiendish_wolf", "position": {{ "x": 2, "y": 0 }} }}
             ],
             "script": [], "last_tick": 10 }}"#
    )
}

const AT_WEST_EDGE: &str = r#""character": { "position": { "x": 0, "y": 0 } },"#;

fn built(scenario: &Scenario) -> Sim {
    build(scenario, &content()).expect("builds")
}

/// Each placed actor's body, by its tile: the same whichever id it got.
fn bodies_by_tile(sim: &Sim, scenario: &Scenario) -> BTreeMap<TilePosition, Option<Body>> {
    scenario
        .actors
        .iter()
        .flat_map(|actor| sim.within(actor.position.into(), Length(0.0)))
        .filter(|entity| *entity != sim.controlled())
        .map(|entity| {
            let at = sim.position(entity).expect("placed");
            (at, sim.body(entity))
        })
        .collect()
}

#[test]
fn a_spawned_wolf_owns_a_copy_of_its_plan_and_its_size() {
    let scenario = Scenario::from_json(&scenario_json(AT_WEST_EDGE)).expect("parses");
    let sim = built(&scenario);
    let wolf = sim.within(TilePosition { x: 1, y: 0 }, Length(0.0));
    let body = wolf
        .first()
        .and_then(|wolf| sim.body(*wolf))
        .expect("the wolf has a body");

    let legs = body
        .parts
        .values()
        .filter(|part| part.kind == PartKindId::from("leg"))
        .count();
    let heart = body.parts.get(&PartId::from("heart")).expect("a heart");
    let head = body.parts.get(&PartId::from("head")).expect("a head");
    assert_eq!(legs, 4);
    assert_eq!(heart.kind, PartKindId::from("heart"));
    assert_eq!(heart.inside, Some(PartId::from("torso")));
    assert_eq!(heart.revealed_by, BTreeSet::new());
    assert_eq!(head.revealed_by, BTreeSet::from([Sense::Sight]));
    assert_eq!(body.size, Some(Length(1.1)));
}

#[test]
fn bodies_survive_a_snapshot_round_trip() {
    let scenario = Scenario::from_json(&scenario_json(AT_WEST_EDGE)).expect("parses");
    let sim = built(&scenario);
    let restored = Sim::from_snapshot(sim.snapshot().expect("snapshots")).expect("restores");

    assert_eq!(
        bodies_by_tile(&restored, &scenario),
        bodies_by_tile(&sim, &scenario)
    );
}

#[test]
fn bodies_are_the_same_whichever_order_actors_spawn_in() {
    let scenario = Scenario::from_json(&scenario_json(AT_WEST_EDGE)).expect("parses");
    let reversed = scenario.with_actors_reversed();

    assert_eq!(
        bodies_by_tile(&built(&reversed), &reversed),
        bodies_by_tile(&built(&scenario), &scenario)
    );
}

#[test]
fn the_controlled_character_stands_on_the_scenarios_position() {
    let character = r#""character": { "position": { "x": 2, "y": 0 } },"#;
    let scenario = Scenario::from_json(&scenario_json(character)).expect("parses");
    let sim = built(&scenario);

    assert_eq!(
        sim.position(sim.controlled()),
        Some(TilePosition { x: 2, y: 0 })
    );
}

#[test]
fn a_missing_character_position_fails_the_load_naming_it() {
    let refused =
        Scenario::from_json(&scenario_json(r#""character": {},"#)).expect_err("no position");

    assert!(matches!(refused, ScenarioError::Json(_)), "{refused:?}");
    assert!(refused.to_string().contains("position"), "{refused}");
}

#[test]
fn an_off_map_character_position_fails_the_load_naming_it() {
    let character = r#""character": { "position": { "x": 3, "y": 0 } },"#;
    let refused = Scenario::from_json(&scenario_json(character)).expect_err("off the map");

    assert!(
        matches!(refused, ScenarioError::CharacterOffMap(_)),
        "{refused:?}"
    );
    assert!(refused.to_string().contains("(3, 0)"), "{refused}");
}
