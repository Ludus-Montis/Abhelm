//! Spec 0137 step 2: body plans and size in content (Decision 0078-1, 0078-3).
//!
//! A creature names one body plan by reference; a body plan lists its parts, each with a
//! part kind, the part it is inside of, and the senses that reveal it. A creature has a
//! size, a `Length`.

use std::path::PathBuf;

use abhelm_content::{
    BodyPlanId, ContentErrorKind, ContentFile, CreatureId, JsonPath, PartId, PartKind, Sense, load,
};
use abhelm_quantities::Length;

fn file(path: &str, text: &str) -> ContentFile {
    ContentFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

fn quadruped() -> ContentFile {
    file(
        "content/body_plans/quadruped.json",
        r#"{ "body_plans": {
            "quadruped": { "parts": {
                "head": { "kind": "head", "inside": "torso", "revealed_by": ["sight"] },
                "torso": { "kind": "torso", "revealed_by": ["sight"] },
                "front_left_leg": { "kind": "leg", "revealed_by": ["sight"] },
                "front_right_leg": { "kind": "leg", "revealed_by": ["sight"] },
                "hind_left_leg": { "kind": "leg", "revealed_by": ["sight"] },
                "hind_right_leg": { "kind": "leg", "revealed_by": ["sight"] },
                "tail": { "kind": "tail", "revealed_by": ["sight"] },
                "heart": { "kind": "heart", "inside": "torso" }
            } }
        } }"#,
    )
}

fn grey_wolf(body_plan: &str) -> ContentFile {
    file(
        "content/creatures/wolves.json",
        &format!(
            r#"{{ "creatures": {{
                "grey_wolf": {{
                    "description": "A grey wolf.",
                    "wind_up": 0.4,
                    "recovery": 0.6,
                    "body_plan": "{body_plan}",
                    "size": 1.1
                }}
            }} }}"#
        ),
    )
}

#[test]
fn a_wolf_naming_the_quadruped_plan_has_four_legs_and_a_heart_inside_its_torso() {
    let content = load(&[quadruped(), grey_wolf("quadruped")]).expect("the wolf loads");

    let wolf = &content.creatures[&CreatureId::from("grey_wolf")];
    let plan_id = wolf.body_plan.as_ref().expect("the wolf names a body plan");
    assert_eq!(plan_id, &BodyPlanId::from("quadruped"));
    let parts = &content.body_plans[plan_id].parts;
    let legs = parts
        .values()
        .filter(|part| part.kind == PartKind::Leg)
        .count();
    assert_eq!(legs, 4);
    let heart = &parts[&PartId::from("heart")];
    assert_eq!(heart.kind, PartKind::Heart);
    assert_eq!(heart.inside, Some(PartId::from("torso")));
    assert!(heart.revealed_by.is_empty(), "no sense reveals a heart");
    assert_eq!(parts[&PartId::from("torso")].kind, PartKind::Torso);
    assert!(
        parts[&PartId::from("torso")]
            .revealed_by
            .contains(&Sense::Sight)
    );
}

#[test]
fn a_creature_naming_a_missing_plan_fails_naming_both() {
    let errors = load(&[grey_wolf("biped")]).expect_err("a missing plan fails the load");

    let [error] = errors.errors.as_slice() else {
        panic!("one error expected, got {errors}");
    };
    assert_eq!(
        error.json_path,
        JsonPath::from("$.creatures.grey_wolf.body_plan")
    );
    assert_eq!(
        error.kind,
        ContentErrorKind::DanglingReference {
            id: "biped".to_owned()
        }
    );
}

#[test]
fn a_part_inside_a_part_not_in_the_plan_fails() {
    let plan = file(
        "content/body_plans/serpent.json",
        r#"{ "body_plans": {
            "serpent": { "parts": {
                "body": { "kind": "torso", "revealed_by": ["sight"] },
                "heart": { "kind": "heart", "inside": "chest" }
            } }
        } }"#,
    );

    let errors = load(&[plan]).expect_err("a dangling `inside` fails the load");

    let [error] = errors.errors.as_slice() else {
        panic!("one error expected, got {errors}");
    };
    assert_eq!(
        error.json_path,
        JsonPath::from("$.body_plans.serpent.parts.heart.inside")
    );
    assert_eq!(
        error.kind,
        ContentErrorKind::DanglingReference {
            id: "chest".to_owned()
        }
    );
}

#[test]
fn a_size_of_one_point_one_is_one_point_one_metres() {
    let content = load(&[quadruped(), grey_wolf("quadruped")]).expect("the wolf loads");

    let wolf = &content.creatures[&CreatureId::from("grey_wolf")];
    assert_eq!(wolf.size, Some(Length(1.1)));
}

#[test]
fn a_size_of_zero_or_below_fails_at_the_size() {
    for size in ["0", "-1.1"] {
        let wolf = file(
            "content/creatures/wolves.json",
            &format!(
                r#"{{ "creatures": {{ "grey_wolf": {{
                    "description": "A grey wolf.", "wind_up": 0.4, "recovery": 0.6, "size": {size}
                }} }} }}"#
            ),
        );

        let errors = load(&[wolf]).expect_err("a size not above zero fails the load");

        let [error] = errors.errors.as_slice() else {
            panic!("one error expected for size {size}, got {errors}");
        };
        assert_eq!(
            error.json_path,
            JsonPath::from("$.creatures.grey_wolf.size")
        );
        assert_eq!(error.kind, ContentErrorKind::NotASize);
    }
}

#[test]
fn the_result_does_not_depend_on_the_order_files_are_given_in() {
    let forward = load(&[quadruped(), grey_wolf("quadruped")]);
    let reversed = load(&[grey_wolf("quadruped"), quadruped()]);

    assert_eq!(forward, reversed);
}
