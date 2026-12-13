//! Ground recognition (Decision 0341-4): a ground is recognised by the creatures' rule
//! (Decision 0137-2) over its visible traits, against the ground subjects the character
//! holds Recognition for. Memoised per view: once per distinct ground in sight, not per tile.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_sim::mind::{Aspect, Knowledge, SubjectId};
use abhelm_sim::space::GroundId;
use abhelm_sim::traits::{TraitId, TraitRegistry};

use super::elements::Visible;
use super::{Subject, Subjects, match_kind};

/// Each ground's traits in truth, by the key a tile holds; the launcher builds it from
/// content. Perception's own, never crossing the port.
pub type Grounds = BTreeMap<GroundId, BTreeSet<TraitId>>;

/// What the character takes a ground to be.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecognisedGround {
    /// The held ground subject whose visible traits best overlap the ground's; none when
    /// none shares a trait.
    pub identified_as: Option<SubjectId>,
    /// The ground's traits sight reveals, in key order.
    pub descriptors: BTreeSet<TraitId>,
}

/// What the character, holding `knowledge`, takes a ground with `traits` to be: the held
/// ground subject that is exact, else shares the most visible traits; ties to the lower key.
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
    RecognisedGround {
        identified_as: match_kind(&perceived, &held).and_then(|matched| matched.subject),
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
