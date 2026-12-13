//! Recognition, stage 2 of perception (sense → recognise → present): what the controlled
//! character takes a sensed thing to be, from the subjects it holds Recognition for
//! (Decision 0137-2). One rule over every candidate: an exact kind, then the kind sharing
//! the most visible elements (a likeness), then a classification the thing fits, then
//! unknown; ties go to the lower subject key. Facts carry trust marks (Decision 0137-5).
//! Its output stays inside perception and never crosses the port (Decision 0137-3).

mod elements;
mod ground;
mod trust;

use std::collections::{BTreeMap, BTreeSet};

use abhelm_sim::body::{Body, PartKindId};
use abhelm_sim::mind::{Aspect, Knowledge, SubjectId};
use abhelm_sim::traits::{TraitId, TraitRegistry};

use crate::sense::SensedThing;
use elements::Visible;
pub use ground::{Grounds, RecognisedGround, grounds_in_sight, recognise_ground};

/// A subject as content describes it: what the character could know about it.
#[derive(Debug, Clone, PartialEq)]
pub enum Subject {
    /// A creature kind: its traits (expanded) and its body plan with its typical size.
    Kind {
        /// Every trait it has, seen or not.
        traits: BTreeSet<TraitId>,
        /// Its parts and typical size.
        body: Body,
    },
    /// A classification: the traits it requires and the exact count of each part kind.
    Classification {
        /// The traits a creature must have.
        traits: BTreeSet<TraitId>,
        /// The part kinds a creature must have, with how many.
        parts: BTreeMap<PartKindId, u32>,
    },
    /// A ground: its traits (Decision 0341-4).
    Ground {
        /// Every trait it has, seen or not.
        traits: BTreeSet<TraitId>,
    },
}

/// Every subject a character could hold, by key; the launcher builds it from content.
pub type Subjects = BTreeMap<SubjectId, Subject>;

/// How specifically a sensed thing is identified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdentificationTier {
    /// Nothing held matches: only what is sensed.
    Unknown,
    /// A held classification it fits.
    Category,
    /// A held creature kind, exact or as a likeness.
    Kind,
}

/// One perceived element: a trait, a body part kind, or the size.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PerceivedElement {
    /// A trait.
    Trait(TraitId),
    /// A body part kind (its count, where counts differ).
    Part(PartKindId),
    /// The size.
    Size,
}

/// How a fact shows: from the character's evidence, carried over, or not held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrustMark {
    /// Held from seeing.
    Confirmed,
    /// Held but untested.
    Heard,
    /// Perceived on the thing now with no fact held about it (Decision 0275-5).
    Visible,
    /// Seen but not understood well enough to describe (`?`); nothing produces it yet (#282).
    Open,
}

/// A kind-tier match that is not exact ("like a rat").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Likeness {
    /// The visible elements where the thing differs from its kind.
    pub differing: BTreeSet<PerceivedElement>,
}

/// A size shown by comparison: "about the size of a dog".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SizeComparison {
    /// The held kind whose typical size is nearest; never a kind the thing is taken to be
    /// by its size alone.
    pub nearest: SubjectId,
}

/// What the character takes a sensed thing to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recognised {
    /// How specifically it is identified.
    pub tier: IdentificationTier,
    /// The matched subject; none when unknown.
    pub subject: Option<SubjectId>,
    /// On a kind match that is not exact, how it differs from its kind.
    pub likeness: Option<Likeness>,
    /// The held kind whose typical size is nearest, if the thing has a size.
    pub size_comparison: Option<SizeComparison>,
    /// Each aspect of the matched subject with its trust mark.
    pub facts: BTreeMap<Aspect, TrustMark>,
}

/// What the character, holding `knowledge`, takes `thing` to be. `subjects` describes each
/// subject; `registry` says which senses reveal each trait. Bounded per sensed thing by
/// two passes over the facts held plus the kinds held times the elements perceived; it
/// runs when an advance returns, not each tick.
pub fn recognise(
    thing: &SensedThing,
    knowledge: &Knowledge,
    subjects: &Subjects,
    registry: &TraitRegistry,
) -> Recognised {
    let perceived = Visible::of_sensed(thing);
    let held: Vec<(&SubjectId, &Subject)> = knowledge
        .facts()
        .filter(|fact| fact.aspect == Aspect::Recognition)
        .filter_map(|fact| subjects.get_key_value(&fact.subject))
        .collect();
    let kinds: Vec<(&SubjectId, Visible)> = held
        .iter()
        .filter_map(|(id, subject)| Some((*id, Visible::of_kind(subject, registry)?)))
        .collect();
    let mut recognised = match_kind(&perceived, &kinds)
        .or_else(|| match_category(&perceived, &held))
        .unwrap_or_else(unknown);
    recognised.size_comparison =
        elements::nearest_size(perceived.size, &kinds).map(|nearest| SizeComparison { nearest });
    if let Some(subject) = &recognised.subject {
        recognised.facts = trust::marks(subject, subjects, knowledge, &perceived);
    }
    recognised
}

/// The exact kind, else the kind sharing the most visible elements (at least one); the
/// first of equals, so the lower key.
fn match_kind(perceived: &Visible, kinds: &[(&SubjectId, Visible)]) -> Option<Recognised> {
    let mut best: Option<(&SubjectId, u32, &Visible)> = None;
    for (id, kind) in kinds {
        if perceived.differing(kind).is_empty() {
            return Some(kind_match(id, None));
        }
        let shared = perceived.shared(kind);
        if shared > 0 && best.is_none_or(|(_, most, _)| shared > most) {
            best = Some((id, shared, kind));
        }
    }
    best.map(|(id, _, kind)| {
        let differing = perceived.differing(kind);
        kind_match(id, Some(Likeness { differing }))
    })
}

/// The first held classification whose requirements the perceived elements all meet.
fn match_category(perceived: &Visible, held: &[(&SubjectId, &Subject)]) -> Option<Recognised> {
    held.iter().find_map(|(id, subject)| match subject {
        Subject::Classification { traits, parts } if perceived.meets(traits, parts) => {
            Some(Recognised {
                tier: IdentificationTier::Category,
                subject: Some((*id).clone()),
                ..unknown()
            })
        }
        _ => None,
    })
}

fn kind_match(id: &SubjectId, likeness: Option<Likeness>) -> Recognised {
    Recognised {
        tier: IdentificationTier::Kind,
        subject: Some(id.clone()),
        likeness,
        ..unknown()
    }
}

fn unknown() -> Recognised {
    Recognised {
        tier: IdentificationTier::Unknown,
        subject: None,
        likeness: None,
        size_comparison: None,
        facts: BTreeMap::new(),
    }
}
