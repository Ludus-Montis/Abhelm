//! Fixtures for the recognition tests (spec 0137 step 7): a trait registry, subjects as
//! content describes them, sensed things and held facts.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_perception::recognise::{Subject, Subjects};
use abhelm_perception::sense::{Motion, SensedThing};
use abhelm_quantities::Length;
use abhelm_sim::body::{Body, Part, PartId, PartKindId, Posture};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, SubjectId};
use abhelm_sim::space::TilePosition;
use abhelm_sim::traits::{CheckedTrait, Sense, TraitId, TraitRegistry};

/// `furred` and `scaled` show to sight; `fears_fire` and `carries_sickness` to no sense.
pub fn registry() -> TraitRegistry {
    let checked = |revealed_by: &[Sense]| CheckedTrait {
        description: String::new(),
        confers: BTreeMap::new(),
        revealed_by: revealed_by.iter().copied().collect(),
    };
    TraitRegistry::new(BTreeMap::from([
        (TraitId::from("furred"), checked(&[Sense::Sight])),
        (TraitId::from("scaled"), checked(&[Sense::Sight])),
        (TraitId::from("fears_fire"), checked(&[])),
        (TraitId::from("carries_sickness"), checked(&[])),
    ]))
}

/// A body of `seen` parts sight reveals, plus a heart nothing reveals.
pub fn body(seen: &[(&str, &str)], size: f64) -> Body {
    let part = |kind: &str, revealed_by: &[Sense]| Part {
        kind: PartKindId::from(kind),
        inside: None,
        revealed_by: revealed_by.iter().copied().collect(),
    };
    let mut parts: BTreeMap<PartId, Part> = seen
        .iter()
        .map(|(id, kind)| (PartId::from(*id), part(kind, &[Sense::Sight])))
        .collect();
    parts.insert(PartId::from("heart"), part("heart", &[]));
    Body {
        parts,
        size: Some(Length(size)),
    }
}

pub const FOUR_LEGS_HEAD_TAIL: &[(&str, &str)] = &[
    ("front_left_leg", "leg"),
    ("front_right_leg", "leg"),
    ("hind_left_leg", "leg"),
    ("hind_right_leg", "leg"),
    ("head", "head"),
    ("tail", "tail"),
];

pub const SNAKE: &[(&str, &str)] = &[("head", "head"), ("tail", "tail")];

pub fn kind(traits: &[&str], body: Body) -> Subject {
    Subject::Kind {
        traits: traits.iter().copied().map(TraitId::from).collect(),
        body,
    }
}

/// The subjects as content describes them.
pub fn subjects() -> Subjects {
    Subjects::from([
        (
            SubjectId::from("grey_wolf"),
            kind(&["furred", "fears_fire"], body(FOUR_LEGS_HEAD_TAIL, 1.1)),
        ),
        (
            SubjectId::from("timber_wolf"),
            kind(&["furred", "fears_fire"], body(FOUR_LEGS_HEAD_TAIL, 1.2)),
        ),
        (
            SubjectId::from("rat"),
            kind(
                &["furred", "carries_sickness"],
                body(FOUR_LEGS_HEAD_TAIL, 0.25),
            ),
        ),
        (
            SubjectId::from("dog"),
            kind(&["furred"], body(FOUR_LEGS_HEAD_TAIL, 0.6)),
        ),
        (
            SubjectId::from("human"),
            kind(&[], body(&[("head", "head")], 1.7)),
        ),
        (
            SubjectId::from("reptile"),
            Subject::Classification {
                traits: BTreeSet::from([TraitId::from("scaled")]),
                parts: BTreeMap::new(),
            },
        ),
    ])
}

/// What sight reveals of a creature with `traits` (already the visible ones) and `parts`.
pub fn sensed(traits: &[&str], parts: &[(&str, &str)], size: f64) -> SensedThing {
    SensedThing {
        at: TilePosition { x: 4, y: 0 },
        size: Some(Length(size)),
        traits: traits.iter().copied().map(TraitId::from).collect(),
        parts: parts
            .iter()
            .map(|(id, kind)| (PartId::from(*id), PartKindId::from(*kind)))
            .collect(),
        posture: Posture::Standing,
        motion: Motion::Still,
    }
}

pub fn fact(subject: &str, aspect: Aspect, evidence: Evidence) -> HeldFact {
    HeldFact {
        subject: SubjectId::from(subject),
        aspect,
        evidence,
    }
}

pub fn recognition(subject: &str) -> HeldFact {
    fact(subject, Aspect::Recognition, Evidence::Seen)
}

pub fn trait_aspect(id: &str) -> Aspect {
    Aspect::Trait(TraitId::from(id))
}

pub fn part_aspect(kind: &str) -> Aspect {
    Aspect::Part(PartKindId::from(kind))
}
