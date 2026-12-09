//! Spec 0137 step 3: classifications in content (Decision 0078-3).
//!
//! A classification is a predicate as data: the traits a creature must hold and the part
//! kinds its body must have, each with a count. It is never held; `fits` derives it from a
//! creature's traits and parts.

use std::collections::BTreeMap;
use std::path::PathBuf;

use abhelm_content::{
    BodyPlanId, CheckedContent, ClassificationId, ContentErrorKind, ContentFile, JsonPath,
    PartKind, TraitId, TraitLevel, fits, load,
};

fn file(path: &str, text: &str) -> ContentFile {
    ContentFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

fn committed(path: &str) -> ContentFile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../content")
        .join(path);
    ContentFile::read(path).expect("the committed file reads")
}

fn classifications() -> ContentFile {
    file(
        "content/classifications/forms.json",
        r#"{ "classifications": {
            "quadruped": { "description": "Four-legged.", "parts": { "leg": 4 } },
            "reptile": { "description": "Scaled.", "traits": ["scaled"] }
        } }"#,
    )
}

fn scaled() -> ContentFile {
    file(
        "content/traits/scales.json",
        r#"{ "traits": { "scaled": { "description": "Covered in scales." } } }"#,
    )
}

fn biped() -> ContentFile {
    file(
        "content/body_plans/biped.json",
        r#"{ "body_plans": { "biped": { "parts": {
            "torso": { "kind": "torso" },
            "head": { "kind": "head" },
            "left_leg": { "kind": "leg" },
            "right_leg": { "kind": "leg" }
        } } } }"#,
    )
}

fn plan_parts(content: &CheckedContent, plan: &str) -> Vec<PartKind> {
    content.body_plans[&BodyPlanId::from(plan)]
        .parts
        .values()
        .map(|part| part.kind)
        .collect()
}

fn holding(traits: &[&str]) -> BTreeMap<TraitId, TraitLevel> {
    traits
        .iter()
        .map(|id| (TraitId::from(*id), TraitLevel(1)))
        .collect()
}

#[test]
fn the_wolfs_plan_fits_quadruped_and_a_two_legged_plan_does_not() {
    let content = load(&[
        classifications(),
        scaled(),
        committed("body_plans/quadruped.json"),
        biped(),
    ])
    .expect("the content loads");
    let quadruped = &content.classifications[&ClassificationId::from("quadruped")];

    let wolf_parts = plan_parts(&content, "quadruped");
    assert!(fits(quadruped, &holding(&[]), wolf_parts));
    let biped_parts = plan_parts(&content, "biped");
    assert!(!fits(quadruped, &holding(&[]), biped_parts));
}

#[test]
fn a_creature_holding_scaled_fits_reptile_whatever_its_parts() {
    let content = load(&[
        classifications(),
        scaled(),
        committed("body_plans/quadruped.json"),
        biped(),
    ])
    .expect("the content loads");
    let reptile = &content.classifications[&ClassificationId::from("reptile")];

    for plan in ["quadruped", "biped"] {
        let parts = plan_parts(&content, plan);
        assert!(fits(reptile, &holding(&["scaled"]), parts.clone()));
        assert!(!fits(reptile, &holding(&[]), parts));
    }
    assert!(fits(reptile, &holding(&["scaled"]), []), "no parts at all");
}

#[test]
fn a_classification_requiring_an_unknown_trait_fails_the_load() {
    let errors = load(&[classifications()])
        .expect_err("`scaled` is not registered")
        .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].file,
        PathBuf::from("content/classifications/forms.json")
    );
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.classifications.reptile.traits[0]")
    );
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::DanglingReference {
            id: "scaled".to_owned()
        }
    );
}

#[test]
fn the_committed_classifications_load_and_the_wolf_fits_quadruped() {
    let content = load(&[
        committed("classifications/forms.json"),
        committed("traits/coverings.json"),
        committed("body_plans/quadruped.json"),
    ])
    .expect("the committed classifications load");
    let quadruped = &content.classifications[&ClassificationId::from("quadruped")];
    assert!(fits(
        quadruped,
        &holding(&[]),
        plan_parts(&content, "quadruped")
    ));
    assert!(
        content
            .classifications
            .contains_key(&ClassificationId::from("reptile"))
    );
}

#[test]
fn the_load_does_not_depend_on_file_order() {
    let files = [
        classifications(),
        scaled(),
        committed("body_plans/quadruped.json"),
        biped(),
    ];
    let mut reversed = files.clone();
    reversed.reverse();

    assert_eq!(load(&files), load(&reversed));
}
