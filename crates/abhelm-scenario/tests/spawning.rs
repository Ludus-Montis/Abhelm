//! Spec 0004 step 11a: scenario actors are content references, and the launcher spawns
//! each creature with its traits expanded (Decisions 0026-1, 0078-2, 0044-1).

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::Path;

use abhelm_scenario::{Scenario, ScenarioError, load_content, run};
use abhelm_sim::snapshot::WorldEventRecord;

fn content() -> abhelm_content::CheckedContent {
    load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"))
        .expect("content/ loads")
}

fn scenario(actors: &str) -> Scenario {
    let json = format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass", "grass"]] }}, "character": {{ "position": {{ "x": 0, "y": 0 }} }}, "actors": {actors}, "script": [{{ "tick": 0, "command": {{ "wait": 6.0 }} }}], "last_tick": 6000 }}"#
    );
    Scenario::from_json(&json).expect("the scenario parses")
}

#[test]
fn a_spawned_fiendish_wolf_logs_its_expanded_traits() {
    let record = run(
        &scenario(r#"[{ "creature": "fiendish_wolf", "position": { "x": 0, "y": 0 } }]"#),
        &content(),
    )
    .expect("the scenario runs");
    let spawned: Vec<_> = record
        .snapshot
        .event_log
        .iter()
        .filter_map(|logged| match &logged.event {
            WorldEventRecord::Spawned { traits, .. } => Some((logged.tick, traits.clone())),
            _ => None,
        })
        .collect();
    let expected = [
        ("fiendish".to_owned(), 1),
        ("fire_affinity".to_owned(), 2),
        ("fire_natural_attacks".to_owned(), 1),
    ];
    assert_eq!(spawned, vec![(0, expected.into_iter().collect())]);
}

#[test]
fn a_creature_repeats_its_wind_up_plus_recovery() {
    let record = run(
        &scenario(r#"[{ "creature": "fiendish_wolf", "position": { "x": 0, "y": 0 } }]"#),
        &content(),
    )
    .expect("the scenario runs");
    let first = record.resolutions_by_actor[0].first().expect("it acted");
    assert_eq!(first.0, 800);
}

#[test]
fn an_unknown_creature_fails_the_run_naming_it() {
    let refused = run(
        &scenario(
            r#"[{ "creature": "grey_wolf", "position": { "x": 0, "y": 0 } },
            { "creature": "grey_wolff", "position": { "x": 1, "y": 0 } }]"#,
        ),
        &content(),
    );
    match refused {
        Err(error @ ScenarioError::UnknownCreature(_)) => {
            assert!(error.to_string().contains("grey_wolff"), "{error}");
        }
        other => panic!("expected an unknown creature, got {other:?}"),
    }
}

#[test]
fn the_interim_wait_actor_format_is_rejected() {
    let json = r#"{ "seed": 7, "actors": [{ "wait": 1.2 }], "script": [], "last_tick": 10 }"#;
    let refused = Scenario::from_json(json).expect_err("the interim format is refused");
    assert!(
        refused.to_string().contains("unknown field `wait`"),
        "{refused}"
    );
}
