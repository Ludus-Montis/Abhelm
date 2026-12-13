//! Spec 0137 step 1: ground kinds and senses in content (Decision 0137-4).
//!
//! A ground (`grass`, `tree`) is a content entry, so new ground needs no code. A trait's
//! `revealed_by` names the senses that can reveal it; none means only knowledge can supply it.

use std::collections::BTreeSet;
use std::path::PathBuf;

use abhelm_content::{ContentErrorKind, ContentFile, GroundId, JsonPath, Sense, TraitId, load};

fn file(path: &str, text: &str) -> ContentFile {
    ContentFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

#[test]
fn grounds_load_into_the_ground_registry_by_key() {
    let grounds = file(
        "content/grounds/near_camp.json",
        r#"{ "grounds": {
            "grass": { "description": "Short grass." },
            "tree": { "description": "A tree." }
        } }"#,
    );

    let content = load(&[grounds]).expect("the grounds load");

    let keys: Vec<&GroundId> = content.grounds.keys().collect();
    assert_eq!(keys, [&GroundId::from("grass"), &GroundId::from("tree")]);
    assert_eq!(
        content.grounds[&GroundId::from("tree")].description,
        "A tree."
    );
}

#[test]
fn a_trait_is_revealed_by_the_senses_it_names_and_by_none_without_revealed_by() {
    let traits = file(
        "content/traits/wolf.json",
        r#"{ "traits": {
            "grey_fur": { "description": "Grey fur.", "revealed_by": ["sight"] },
            "fears_fire": { "description": "Shies from fire." }
        } }"#,
    );

    let content = load(&[traits]).expect("the traits load");

    let revealed_by = |id: &str| {
        content
            .traits
            .get(&TraitId::from(id))
            .expect("the trait is registered")
            .revealed_by
            .clone()
    };
    assert_eq!(revealed_by("grey_fur"), BTreeSet::from([Sense::Sight]));
    assert_eq!(revealed_by("fears_fire"), BTreeSet::new());
}

#[test]
fn a_sense_not_yet_known_fails_naming_the_entry_and_the_sense() {
    let traits = file(
        "content/traits/wolf.json",
        r#"{ "traits": {
            "musky": { "description": "Smells of musk.", "revealed_by": ["smell"] }
        } }"#,
    );

    let errors = load(&[traits]).expect_err("an unknown sense fails the load");

    let [error] = errors.errors.as_slice() else {
        panic!("one error expected, got {errors}");
    };
    assert_eq!(
        error.json_path,
        JsonPath::from("$.traits.musky.revealed_by[0]")
    );
    let ContentErrorKind::Malformed { message } = &error.kind else {
        panic!("a malformed entry expected, got {error}");
    };
    assert!(message.contains("`smell`"), "names the sense: {message}");
}

/// Spec 0341 step 5: a ground lists the traits sight perceives it by (Decision 0341-4).
#[test]
fn a_ground_lists_its_traits() {
    let traits = file(
        "content/traits/grounds.json",
        r#"{ "traits": {
            "short": { "description": "Short.", "revealed_by": ["sight"] },
            "green": { "description": "Green.", "revealed_by": ["sight"] }
        } }"#,
    );
    let grounds = file(
        "content/grounds/near_camp.json",
        r#"{ "grounds": {
            "grass": { "description": "Short grass.", "traits": ["short", "green"] }
        } }"#,
    );

    let content = load(&[traits, grounds]).expect("the grounds load");

    assert_eq!(
        content.grounds[&GroundId::from("grass")].traits,
        BTreeSet::from([TraitId::from("green"), TraitId::from("short")])
    );
}

#[test]
fn a_ground_listing_an_unknown_trait_fails_the_load() {
    let grounds = file(
        "content/grounds/near_camp.json",
        r#"{ "grounds": { "grass": { "description": "Short grass.", "traits": ["short"] } } }"#,
    );

    let errors = load(&[grounds])
        .expect_err("`short` is not registered")
        .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.grounds.grass.traits[0]")
    );
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::DanglingReference {
            id: "short".to_owned()
        }
    );
}
