//! Spec 0137 step 8, the launcher half: a started scenario is perceived through the
//! content's subjects and traits and the character's sight range, so its view holds the
//! actors in sight as percepts.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::Path;

use abhelm_api::{Command, IdentificationTier, PerceivedView, StopCondition, SubjectId, Ticks};
use abhelm_content::{CheckedContent, ContentFile, load};
use abhelm_scenario::{Scenario, start};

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

/// A grey wolf one tile east of a character who recognises grey wolves.
fn view(character: &str) -> PerceivedView {
    let json = format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass", "grass"]] }},
             "character": {character},
             "actors": [{{ "creature": "grey_wolf", "position": {{ "x": 1, "y": 0 }} }}],
             "knowledge": [{{ "subject": "grey_wolf", "about": "recognition", "evidence": "seen" }}],
             "script": [], "last_tick": 100 }}"#
    );
    let scenario = Scenario::from_json(&json).expect("parses");
    let mut port = start(&scenario, &content()).expect("starts");
    port.advance(vec![Command::Wait(Ticks(10))], StopCondition::NeedsDecision)
        .expect("advances")
        .perceived
}

#[test]
fn a_started_scenario_perceives_the_actors_in_sight_through_content() {
    let view = view(r#"{ "position": { "x": 0, "y": 0 }, "sight_range": 2.0 }"#);

    let others: Vec<_> = view.percepts.iter().filter(|p| !p.is_self).collect();
    let [wolf] = others.as_slice() else {
        panic!("one other percept, not {:?}", view.percepts);
    };
    assert_eq!(wolf.recognised.tier, IdentificationTier::Kind);
    assert_eq!(wolf.recognised.subject, Some(SubjectId::from("grey_wolf")));
    assert_eq!(view.tiles.len(), 2);
}

#[test]
fn a_character_without_a_sight_range_sees_only_its_own_tile() {
    let view = view(r#"{ "position": { "x": 0, "y": 0 } }"#);

    assert!(view.percepts.iter().all(|percept| percept.is_self));
    assert_eq!(view.tiles.len(), 1);
}
