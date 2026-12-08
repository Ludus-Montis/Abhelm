//! Spec 0004 step 9: trait registry and expansion (Decisions 0004-7, 0078-1, 0078-2).
//!
//! A trait is one kind, whether it groups others or not: any trait may confer traits, and
//! any listed trait may be gained or lost by expanding the changed list again.

use std::collections::BTreeMap;
use std::path::PathBuf;

use proptest::prelude::*;

use abhelm_content::{
    CheckedContent, ContentErrorKind, ContentFile, JsonPath, TraitId, TraitLevel, load,
};

fn fire_traits() -> ContentFile {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/traits/fire.json"
    );
    ContentFile::read(PathBuf::from(path)).expect("the committed fire traits file reads")
}

fn content() -> CheckedContent {
    load(&[fire_traits()]).expect("the fire traits load")
}

fn held(listed: &[(&str, u32)]) -> BTreeMap<TraitId, TraitLevel> {
    listed
        .iter()
        .map(|&(id, level)| (TraitId::from(id), TraitLevel(level)))
        .collect()
}

fn expand(content: &CheckedContent, listed: &[(&str, u32)]) -> BTreeMap<TraitId, TraitLevel> {
    let listed = listed
        .iter()
        .map(|&(id, level)| (TraitId::from(id), TraitLevel(level)));
    content
        .traits
        .expand(listed)
        .expect("every listed trait is registered")
}

#[test]
fn fiendish_wolf_holds_fiendish_and_what_it_confers() {
    let wolf = expand(&content(), &[("fiendish", 1)]);

    assert_eq!(
        wolf,
        held(&[
            ("fiendish", 1),
            ("fire_affinity", 2),
            ("fire_natural_attacks", 1)
        ])
    );
}

#[test]
fn higher_level_wins_in_either_listing_order() {
    let content = content();
    let listed_first = expand(&content, &[("fire_affinity", 1), ("fiendish", 1)]);
    let conferred_first = expand(&content, &[("fiendish", 1), ("fire_affinity", 1)]);

    assert_eq!(listed_first[&TraitId::from("fire_affinity")], TraitLevel(2));
    assert_eq!(listed_first, conferred_first);
}

#[test]
fn conferral_cycle_fails_the_load_naming_the_cycle() {
    let errors = load(&[ContentFile {
        path: PathBuf::from("content/traits/cycle.json"),
        text: r#"{ "traits": {
            "a": { "description": "x", "confers": { "b": 1 } },
            "b": { "description": "x", "confers": { "a": 1 } }
        } }"#
            .to_owned(),
    }])
    .expect_err("the load fails")
    .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].json_path, JsonPath::from("$.traits.a.confers"));
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::TraitCycle {
            cycle: vec![TraitId::from("a"), TraitId::from("b"), TraitId::from("a")]
        }
    );
    assert!(errors[0].to_string().contains("a → b → a"), "{}", errors[0]);
}

#[test]
fn removed_trait_takes_its_conferrals_unless_listed_directly() {
    let content = content();
    let with_fiendish = expand(&content, &[("fiendish", 1), ("fire_affinity", 1)]);
    let without_fiendish = expand(&content, &[("fire_affinity", 1)]);

    assert_eq!(
        with_fiendish[&TraitId::from("fire_affinity")],
        TraitLevel(2)
    );
    assert_eq!(without_fiendish, held(&[("fire_affinity", 1)]));
}

#[test]
fn dangling_conferral_is_reported_at_its_path() {
    let errors = load(&[ContentFile {
        path: PathBuf::from("content/traits/dangling.json"),
        text: r#"{ "traits": { "a": { "description": "x", "confers": { "missing": 1 } } } }"#
            .to_owned(),
    }])
    .expect_err("the load fails")
    .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.traits.a.confers.missing")
    );
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::DanglingReference {
            id: "missing".to_owned()
        }
    );
}

#[test]
fn a_trait_conferred_twice_in_one_entry_is_a_load_error() {
    // `confers` is a set (Decision 0078-1): the same id twice would silently drop a level.
    let errors = load(&[ContentFile {
        path: PathBuf::from("content/traits/twice.json"),
        text: r#"{ "traits": {
            "a": { "description": "x", "confers": { "b": 1, "b": 2 } },
            "b": { "description": "x" }
        } }"#
            .to_owned(),
    }])
    .expect_err("the load fails")
    .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].json_path, JsonPath::from("$.traits.a.confers"));
    assert!(errors[0].to_string().contains("`b`"), "{}", errors[0]);
}

#[test]
fn a_trait_takes_no_parent() {
    // Traits compose by reference and inherit nothing (Decision 0078-1).
    let errors = load(&[ContentFile {
        path: PathBuf::from("content/traits/parent.json"),
        text: r#"{ "traits": {
            "a": { "description": "x", "parent": "b" },
            "b": { "description": "x" }
        } }"#
            .to_owned(),
    }])
    .expect_err("the load fails")
    .errors;

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        matches!(errors[0].kind, ContentErrorKind::Malformed { .. }),
        "{errors:?}"
    );
}

#[test]
fn expanding_an_unregistered_trait_is_an_error() {
    let unknown = content()
        .traits
        .expand([(TraitId::from("nonesuch"), TraitLevel(1))]);

    assert!(unknown.is_err());
}

proptest! {
    /// Expansion doesn't depend on the order traits are listed in.
    #[test]
    fn expansion_ignores_listing_order(
        listed in proptest::collection::vec(
            (prop::sample::select(vec!["fiendish", "fire_affinity", "fire_natural_attacks"]), 1..5_u32),
            0..6,
        )
    ) {
        let content = content();
        let mut reversed = listed.clone();
        reversed.reverse();
        prop_assert_eq!(expand(&content, &listed), expand(&content, &reversed));
    }
}
