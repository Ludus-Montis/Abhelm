//! Ground recognition (Decision 0341-4): a ground is recognised by the creatures' rule
//! (Decision 0137-2) over its visible traits, against the ground subjects the character
//! holds Recognition for, into the same [`Recognised`] a creature gets (Decision 0364-1):
//! an exact kind or a likeness, with facts marked. Memoised per view: once per distinct
//! ground in sight, not per tile.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_sim::mind::{Aspect, Knowledge, SubjectId};
use abhelm_sim::space::GroundId;
use abhelm_sim::traits::{TraitId, TraitRegistry};

use super::elements::Visible;
use super::{Recognised, Subject, Subjects, match_kind, trust, unknown};

/// Each ground's traits in truth, by the key a tile holds; the launcher builds it from
/// content. Perception's own, never crossing the port.
pub type Grounds = BTreeMap<GroundId, BTreeSet<TraitId>>;

/// What the character takes a ground to be, and the traits it sees of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognisedGround {
    /// The held ground subject that is exact, else best overlaps (a likeness); unknown when
    /// none shares a trait.
    pub recognised: Recognised,
    /// The ground's traits sight reveals, in key order: its descriptors.
    pub descriptors: BTreeSet<TraitId>,
}

/// What the character, holding `knowledge`, takes a ground with `traits` to be: the held
/// ground subject that is exact, else shares the most visible traits (a likeness); ties to
/// the lower key.
/// Bounded by the facts held plus the grounds held times the traits seen.
pub fn recognise_ground(
    traits: &BTreeSet<TraitId>,
    knowledge: &Knowledge,
    subjects: &Subjects,
    registry: &TraitRegistry,
) -> RecognisedGround {
    let perceived = Visible::of_traits(traits, registry);
    let held: Vec<(&SubjectId, Visible)> = knowledge
        .facts()
        .filter(|fact| fact.aspect == Aspect::Recognition)
        .filter_map(|fact| match subjects.get_key_value(&fact.subject)? {
            (id, Subject::Ground { traits }) => Some((id, Visible::of_traits(traits, registry))),
            _ => None,
        })
        .collect();
    let mut recognised = match_kind(&perceived, &held).unwrap_or_else(unknown);
    if let Some(subject) = &recognised.subject {
        recognised.facts = trust::marks(subject, subjects, knowledge, &perceived);
    }
    RecognisedGround {
        recognised,
        descriptors: perceived.traits().clone(),
    }
}

/// Each distinct ground of `in_sight`, recognised once by `recognise` (*memoised per
/// view*): bounded by the tiles in sight, with one recognition per distinct ground.
pub fn grounds_in_sight<'a>(
    in_sight: impl IntoIterator<Item = &'a GroundId>,
    mut recognise: impl FnMut(&GroundId) -> RecognisedGround,
) -> BTreeMap<GroundId, RecognisedGround> {
    let mut recognised = BTreeMap::new();
    for ground in in_sight {
        if !recognised.contains_key(ground) {
            let seen = recognise(ground);
            recognised.insert(ground.clone(), seen);
        }
    }
    recognised
}
