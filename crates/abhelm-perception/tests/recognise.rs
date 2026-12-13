//! Spec 0137 step 7: recognition by best overlap (Decision 0137-2). A sensed creature is
//! matched against every subject the character holds Recognition for: exact kind, then
//! likeness, then category, then unknown, ties by subject key; facts carry trust marks
//! (Decision 0137-5).

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use abhelm_perception::recognise::{
    self, IdentificationTier, Likeness, PerceivedElement, SizeComparison, Subject, Subjects,
    TrustMark,
};
use abhelm_sim::mind::{Evidence, Knowledge, SubjectId};

#[path = "fixtures/recognise.rs"]
mod fixtures;

use fixtures::{
    FOUR_LEGS_HEAD_TAIL, SNAKE, fact, part_aspect, recognition, registry, sensed, subjects,
    trait_aspect,
};

#[test]
fn a_held_kind_seen_exactly_is_recognised_with_its_own_trust() {
    let knowledge = Knowledge::from_facts([
        recognition("grey_wolf"),
        fact("grey_wolf", trait_aspect("fears_fire"), Evidence::Seen),
        fact("grey_wolf", part_aspect("leg"), Evidence::Heard),
    ]);
    let wolf = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, 1.1);

    let recognised = recognise::recognise(&wolf, &knowledge, &subjects(), &registry());

    assert_eq!(recognised.tier, IdentificationTier::Kind);
    assert_eq!(recognised.subject, Some(SubjectId::from("grey_wolf")));
    assert_eq!(recognised.likeness, None);
    assert_eq!(
        recognised.facts,
        BTreeMap::from([
            (trait_aspect("fears_fire"), TrustMark::Confirmed),
            (part_aspect("leg"), TrustMark::Heard),
            (trait_aspect("furred"), TrustMark::Visible),
            (part_aspect("head"), TrustMark::Visible),
            (part_aspect("tail"), TrustMark::Visible),
        ])
    );
}

#[test]
fn a_kind_that_differs_only_in_size_is_a_likeness_with_held_facts() {
    let knowledge = Knowledge::from_facts([
        recognition("rat"),
        fact("rat", trait_aspect("carries_sickness"), Evidence::Heard),
        fact("rat", trait_aspect("furred"), Evidence::Seen),
    ]);
    let giant_rat = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, 0.7);

    let recognised = recognise::recognise(&giant_rat, &knowledge, &subjects(), &registry());

    assert_eq!(recognised.tier, IdentificationTier::Kind);
    assert_eq!(recognised.subject, Some(SubjectId::from("rat")));
    assert_eq!(
        recognised.likeness,
        Some(Likeness {
            differing: BTreeSet::from([PerceivedElement::Size])
        })
    );
    assert_eq!(
        recognised.facts.get(&trait_aspect("carries_sickness")),
        Some(&TrustMark::Heard)
    );
    assert_eq!(
        recognised.facts.get(&trait_aspect("furred")),
        Some(&TrustMark::Confirmed)
    );
    assert_eq!(
        recognised.facts.get(&part_aspect("leg")),
        Some(&TrustMark::Visible)
    );
    assert_eq!(
        recognised.facts.get(&part_aspect("heart")),
        None,
        "an aspect neither held nor perceived is left out"
    );
}

#[test]
fn a_held_fact_about_a_perceived_element_shows_held_not_visible() {
    let knowledge = Knowledge::from_facts([
        recognition("grey_wolf"),
        fact("grey_wolf", trait_aspect("furred"), Evidence::Seen),
    ]);
    let wolf = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, 1.1);

    let recognised = recognise::recognise(&wolf, &knowledge, &subjects(), &registry());

    assert_eq!(
        recognised.facts.get(&trait_aspect("furred")),
        Some(&TrustMark::Confirmed)
    );
}

#[test]
fn a_held_classification_alone_gives_its_category_with_visible_facts() {
    let knowledge = Knowledge::from_facts([recognition("reptile")]);
    let giant_snake = sensed(&["scaled"], SNAKE, 4.0);

    let recognised = recognise::recognise(&giant_snake, &knowledge, &subjects(), &registry());

    assert_eq!(recognised.tier, IdentificationTier::Category);
    assert_eq!(recognised.subject, Some(SubjectId::from("reptile")));
    assert_eq!(recognised.likeness, None);
    assert_eq!(
        recognised.facts,
        BTreeMap::from([
            (trait_aspect("scaled"), TrustMark::Visible),
            (part_aspect("head"), TrustMark::Visible),
            (part_aspect("tail"), TrustMark::Visible),
        ])
    );
}

#[test]
fn nothing_held_that_matches_is_unknown() {
    let knowledge = Knowledge::from_facts([
        recognition("reptile"),
        // Facts without Recognition make no candidate.
        fact("grey_wolf", trait_aspect("fears_fire"), Evidence::Seen),
    ]);
    let wolf = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, 1.1);

    let recognised = recognise::recognise(&wolf, &knowledge, &subjects(), &registry());

    assert_eq!(recognised.tier, IdentificationTier::Unknown);
    assert_eq!(recognised.subject, None);
    assert!(recognised.facts.is_empty());
}

#[test]
fn held_facts_on_a_category_match_keep_how_held() {
    let knowledge = Knowledge::from_facts([
        recognition("reptile"),
        fact("reptile", trait_aspect("scaled"), Evidence::Seen),
    ]);
    let giant_snake = sensed(&["scaled"], SNAKE, 4.0);

    let recognised = recognise::recognise(&giant_snake, &knowledge, &subjects(), &registry());

    assert_eq!(
        recognised.facts,
        BTreeMap::from([
            (trait_aspect("scaled"), TrustMark::Confirmed),
            (part_aspect("head"), TrustMark::Visible),
            (part_aspect("tail"), TrustMark::Visible),
        ])
    );
}

#[test]
fn two_sizeless_things_sharing_nothing_else_are_not_alike() {
    let sizeless = |subject: Subject| match subject {
        Subject::Kind { traits, mut body } => {
            body.size = None;
            Subject::Kind { traits, body }
        }
        other @ (Subject::Classification { .. } | Subject::Ground { .. }) => other,
    };
    let subjects: Subjects = subjects()
        .into_iter()
        .map(|(id, subject)| (id, sizeless(subject)))
        .collect();
    let knowledge = Knowledge::from_facts([recognition("grey_wolf")]);
    let mut creature = sensed(&["scaled"], &[], 1.0);
    creature.size = None;

    let recognised = recognise::recognise(&creature, &knowledge, &subjects, &registry());

    assert_eq!(recognised.tier, IdentificationTier::Unknown);
}

#[test]
fn two_kinds_sharing_as_many_elements_go_to_the_lower_subject_key() {
    // A furred four-legged creature of 0.9 m: grey_wolf and timber_wolf share all but size.
    let knowledge = Knowledge::from_facts([recognition("timber_wolf"), recognition("grey_wolf")]);
    let creature = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, 0.9);

    let recognised = recognise::recognise(&creature, &knowledge, &subjects(), &registry());

    assert!(recognised.likeness.is_some());
    assert_eq!(recognised.subject, Some(SubjectId::from("grey_wolf")));
}

#[test]
fn size_reads_as_the_nearest_held_kind() {
    let knowledge = Knowledge::from_facts([recognition("dog"), recognition("human")]);
    let creature = sensed(&["scaled"], SNAKE, 0.7);

    let recognised = recognise::recognise(&creature, &knowledge, &subjects(), &registry());

    assert_eq!(
        recognised.size_comparison,
        Some(SizeComparison {
            nearest: SubjectId::from("dog")
        })
    );
}

proptest! {
    /// The facts and subjects arriving in any order give the same recognition.
    #[test]
    fn recognition_is_independent_of_load_order(reversed in any::<bool>(), size in 0.1f64..3.0) {
        let mut facts = vec![
            recognition("rat"),
            recognition("grey_wolf"),
            recognition("timber_wolf"),
            recognition("dog"),
            fact("rat", trait_aspect("carries_sickness"), Evidence::Heard),
        ];
        let mut entries: Vec<_> = subjects().into_iter().collect();
        if reversed {
            facts.reverse();
            entries.reverse();
        }
        let creature = sensed(&["furred"], FOUR_LEGS_HEAD_TAIL, size);
        let forward = recognise::recognise(
            &creature,
            &Knowledge::from_facts(facts.clone()),
            &subjects(),
            &registry(),
        );
        let shuffled = recognise::recognise(
            &creature,
            &Knowledge::from_facts(facts),
            &entries.into_iter().collect(),
            &registry(),
        );
        prop_assert_eq!(forward, shuffled);
    }
}
