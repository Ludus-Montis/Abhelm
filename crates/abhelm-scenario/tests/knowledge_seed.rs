//! Spec 0137 step 5: a scenario seeds the controlled character's held facts (Decision
//! 0137-5): subject key, what the fact is about, and its evidence.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::Path;

use abhelm_content::{CheckedContent, ContentFile, TraitId, load};
use abhelm_scenario::{KnowledgeError, Scenario, ScenarioError, build};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, SubjectId};

/// `content/` plus a `rat` and the trait `carries_sickness`, which no shipped entry has yet.
fn content() -> CheckedContent {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut files: Vec<ContentFile> = [
        "creatures/wolves.json",
        "traits/coverings.json",
        "traits/fire.json",
        "body_plans/quadruped.json",
        "classifications/forms.json",
        "grounds/near_camp.json",
    ]
    .iter()
    .map(|path| ContentFile::read(root.join(path)).expect("a content file"))
    .collect();
    files.push(ContentFile {
        path: "fixture/rats.json".into(),
        text: r#"{
          "traits": { "carries_sickness": { "description": "Spreads sickness." } },
          "creatures": { "rat": { "description": "A rat.", "wind_up": 0.2, "recovery": 0.3 } }
        }"#
        .to_owned(),
    });
    load(&files).expect("the fixture content loads")
}

fn scenario_json(knowledge: &str) -> String {
    format!(
        r#"{{ "seed": 7, "map": {{ "tile_size": 1.0, "rows": [["grass", "grass"]] }},
             "character": {{ "position": {{ "x": 0, "y": 0 }} }},
             "actors": [{{ "creature": "grey_wolf", "position": {{ "x": 1, "y": 0 }} }}],
             "knowledge": {knowledge}, "script": [], "last_tick": 10 }}"#
    )
}

#[test]
fn a_scenario_seeds_the_controlled_characters_knowledge_with_its_evidence() {
    let knowledge = r#"[
        { "subject": "grey_wolf", "about": "recognition", "evidence": "seen" },
        { "subject": "rat", "about": { "trait": "carries_sickness" }, "evidence": "heard" }
    ]"#;
    let scenario = Scenario::from_json(&scenario_json(knowledge)).expect("parses");
    let sim = build(&scenario, &content()).expect("builds");

    let expected = Knowledge::from_facts([
        HeldFact {
            subject: SubjectId::from("grey_wolf"),
            aspect: Aspect::Recognition,
            evidence: Evidence::Seen,
        },
        HeldFact {
            subject: SubjectId::from("rat"),
            aspect: Aspect::Trait(TraitId::from("carries_sickness")),
            evidence: Evidence::Heard,
        },
    ]);
    assert_eq!(sim.knowledge(sim.controlled()), Some(expected));
}

#[test]
fn a_fact_naming_an_unknown_subject_fails_the_load_naming_it() {
    let knowledge = r#"[{ "subject": "manticore", "about": "recognition", "evidence": "heard" }]"#;
    let scenario = Scenario::from_json(&scenario_json(knowledge)).expect("parses");
    let refused = build(&scenario, &content())
        .err()
        .expect("no manticore in content");

    assert!(
        matches!(&refused, ScenarioError::Knowledge(KnowledgeError::UnknownSubject(subject)) if subject == "manticore"),
        "{refused:?}"
    );
    assert!(refused.to_string().contains("manticore"), "{refused}");
}

#[test]
fn a_classification_is_a_subject_and_a_part_kind_an_aspect() {
    let knowledge = r#"[
        { "subject": "reptile", "about": "recognition", "evidence": "heard" },
        { "subject": "rat", "about": { "part": "leg" }, "evidence": "seen" }
    ]"#;
    let scenario = Scenario::from_json(&scenario_json(knowledge)).expect("parses");
    let sim = build(&scenario, &content()).expect("builds");

    let held = sim.knowledge(sim.controlled()).expect("holds facts");
    assert_eq!(held.facts().count(), 2);
}

#[test]
fn a_fact_naming_an_unknown_trait_fails_the_load_naming_it() {
    let knowledge =
        r#"[{ "subject": "rat", "about": { "trait": "breathes_fire" }, "evidence": "heard" }]"#;
    let scenario = Scenario::from_json(&scenario_json(knowledge)).expect("parses");
    let refused = build(&scenario, &content()).err().expect("no such trait");

    assert!(refused.to_string().contains("breathes_fire"), "{refused}");
}

#[test]
fn a_fact_naming_an_unknown_part_kind_fails_the_load_naming_it() {
    let knowledge = r#"[{ "subject": "rat", "about": { "part": "wing" }, "evidence": "seen" }]"#;
    let scenario = Scenario::from_json(&scenario_json(knowledge)).expect("parses");
    let refused = build(&scenario, &content())
        .err()
        .expect("no such part kind");

    assert!(
        matches!(&refused, ScenarioError::Knowledge(KnowledgeError::UnknownPartKind(kind)) if kind == "wing"),
        "{refused:?}"
    );
}
