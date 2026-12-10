//! Spec 0078 step 1: creatures list traits (Decisions 0078-1, 0078-2).
//!
//! A creature keeps exactly the traits it lists; the registry expands them on demand, at
//! spawn and again whenever a trait is gained or lost.

use std::collections::BTreeMap;
use std::path::PathBuf;

use abhelm_content::{
    CheckedContent, ContentErrorKind, ContentFile, CreatureId, JsonPath, TraitId, TraitLevel, load,
};

fn committed(relative: &str) -> ContentFile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../content")
        .join(relative);
    ContentFile::read(path).expect("the committed content file reads")
}

fn file(path: &str, text: &str) -> ContentFile {
    ContentFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

fn levels(listed: &[(&str, u32)]) -> BTreeMap<TraitId, TraitLevel> {
    listed
        .iter()
        .map(|&(id, level)| (TraitId::from(id), TraitLevel(level)))
        .collect()
}

fn expanded(
    content: &CheckedContent,
    listed: &BTreeMap<TraitId, TraitLevel>,
) -> BTreeMap<TraitId, TraitLevel> {
    content
        .traits
        .expand(listed.clone())
        .expect("every listed trait is registered")
}

fn listed(content: &CheckedContent, creature: &str) -> BTreeMap<TraitId, TraitLevel> {
    content.creatures[&CreatureId::from(creature)]
        .traits
        .clone()
}

#[test]
fn fiendish_wolf_keeps_only_its_listed_trait_and_expands_to_three() {
    let content = load(&[
        committed("creatures/wolves.json"),
        committed("body_plans/quadruped.json"),
        committed("traits/fire.json"),
        committed("traits/know_your_enemy.json"),
    ])
    .expect("the committed content loads");

    let wolf = listed(&content, "fiendish_wolf");

    assert_eq!(wolf, levels(&[("fiendish", 1)]));
    assert_eq!(
        expanded(&content, &wolf),
        levels(&[
            ("fiendish", 1),
            ("fire_affinity", 2),
            ("fire_natural_attacks", 1)
        ])
    );
}

const CREATURE_KEYS_ONE_WAY: &str = r#"{ "creatures": { "ember_hound": {
    "description": "x", "wind_up": 0.5, "recovery": 0.5,
    "traits": { "fire_affinity": 1, "fiendish": 1 } } } }"#;

const CREATURE_KEYS_OTHER_WAY: &str = r#"{ "creatures": { "ember_hound": {
    "traits": { "fiendish": 1, "fire_affinity": 1 },
    "description": "x", "wind_up": 0.5, "recovery": 0.5 } } }"#;

#[test]
fn listed_and_conferred_trait_holds_the_higher_level_in_any_order() {
    for creature_text in [CREATURE_KEYS_ONE_WAY, CREATURE_KEYS_OTHER_WAY] {
        let mut files = vec![
            file("content/creatures/hounds.json", creature_text),
            committed("traits/fire.json"),
        ];
        for _ in 0..2 {
            let content = load(&files).expect("the hound loads");
            let hound = expanded(&content, &listed(&content, "ember_hound"));

            assert_eq!(hound[&TraitId::from("fire_affinity")], TraitLevel(2));
            files.reverse();
        }
    }
}

#[test]
fn unknown_listed_trait_is_a_dangling_reference_at_its_path() {
    let files = [
        file(
            "content/creatures/typo.json",
            r#"{ "creatures": { "typo_wolf": { "description": "x", "wind_up": 0.5, "recovery": 0.5, "traits": { "fendish": 1 } } } }"#,
        ),
        committed("traits/fire.json"),
        committed("traits/know_your_enemy.json"),
    ];

    let errors = load(&files).expect_err("the load fails").errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, PathBuf::from("content/creatures/typo.json"));
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.creatures.typo_wolf.traits.fendish")
    );
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::DanglingReference {
            id: "fendish".to_owned()
        }
    );
}

#[test]
fn removing_fiendish_keeps_fire_affinity_only_where_listed_directly() {
    let files = [
        committed("creatures/wolves.json"),
        committed("body_plans/quadruped.json"),
        committed("traits/fire.json"),
        committed("traits/know_your_enemy.json"),
        file("content/creatures/hounds.json", CREATURE_KEYS_ONE_WAY),
    ];
    let content = load(&files).expect("the content loads");
    let fiendish = TraitId::from("fiendish");

    let mut wolf = listed(&content, "fiendish_wolf");
    wolf.remove(&fiendish);
    let mut hound = listed(&content, "ember_hound");
    hound.remove(&fiendish);

    assert_eq!(expanded(&content, &wolf), levels(&[]));
    assert_eq!(expanded(&content, &hound), levels(&[("fire_affinity", 1)]));
}
