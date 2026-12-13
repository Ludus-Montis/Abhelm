//! The visible elements of a sensed thing or a held kind, and how two sets of them compare
//! (Decision 0137-2, 1): traits, the count of each part kind, and the size.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::Length;
use abhelm_sim::body::PartKindId;
use abhelm_sim::mind::{Aspect, SubjectId};
use abhelm_sim::traits::{Sense, TraitId, TraitRegistry};

use super::{PerceivedElement, Subject};
use crate::sense::SensedThing;

/// What sight shows of one thing: its traits, how many of each part kind, and its size.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Visible {
    traits: BTreeSet<TraitId>,
    parts: BTreeMap<PartKindId, u32>,
    pub(super) size: Option<Length>,
}

impl Visible {
    /// The elements of a sensed thing: sensing already kept only what sight reveals.
    pub(super) fn of_sensed(thing: &SensedThing) -> Self {
        Visible {
            traits: thing.traits.clone(),
            parts: count(thing.parts.values()),
            size: thing.size,
        }
    }

    /// The traits of `traits` sight reveals, and nothing else: a ground's elements
    /// (Decision 0341-4).
    pub(super) fn of_traits(traits: &BTreeSet<TraitId>, registry: &TraitRegistry) -> Self {
        Visible {
            traits: traits
                .iter()
                .filter(|id| {
                    registry
                        .get(id)
                        .is_some_and(|t| t.revealed_by.contains(&Sense::Sight))
                })
                .cloned()
                .collect(),
            parts: BTreeMap::new(),
            size: None,
        }
    }

    /// The traits, in key order.
    pub(super) fn traits(&self) -> &BTreeSet<TraitId> {
        &self.traits
    }

    /// The elements sight would show of a kind; none for a classification or a ground.
    pub(super) fn of_kind(subject: &Subject, registry: &TraitRegistry) -> Option<Self> {
        let Subject::Kind { traits, body } = subject else {
            return None;
        };
        let seen = |senses: &BTreeSet<Sense>| senses.contains(&Sense::Sight);
        Some(Visible {
            traits: traits
                .iter()
                .filter(|id| registry.get(id).is_some_and(|t| seen(&t.revealed_by)))
                .cloned()
                .collect(),
            parts: count(
                body.parts
                    .values()
                    .filter(|part| seen(&part.revealed_by))
                    .map(|part| &part.kind),
            ),
            size: body.size,
        })
    }

    /// Every trait and part kind perceived: the aspects a percept shows as visible when no
    /// fact is held about them.
    pub(super) fn aspects(&self) -> impl Iterator<Item = Aspect> + '_ {
        let traits = self.traits.iter().cloned().map(Aspect::Trait);
        let parts = self.parts.keys().cloned().map(Aspect::Part);
        traits.chain(parts)
    }

    /// How many elements the two share: common traits, common parts by count, and the
    /// size if both have one and it is equal: two missing sizes are not evidence of a likeness.
    pub(super) fn shared(&self, other: &Visible) -> u32 {
        let traits = self.traits.intersection(&other.traits).count();
        let parts: u32 = self
            .parts
            .iter()
            .map(|(kind, n)| (*n).min(other.parts.get(kind).copied().unwrap_or(0)))
            .sum();
        let size = u32::from(self.size.is_some() && same_size(self.size, other.size));
        u32::try_from(traits).unwrap_or(u32::MAX) + parts + size
    }

    /// The elements where the two differ: a trait only one has, a part kind whose count
    /// differs, and the size.
    pub(super) fn differing(&self, other: &Visible) -> BTreeSet<PerceivedElement> {
        let traits = self
            .traits
            .symmetric_difference(&other.traits)
            .cloned()
            .map(PerceivedElement::Trait);
        let parts = self
            .parts
            .keys()
            .chain(other.parts.keys())
            .filter(|kind| self.parts.get(*kind) != other.parts.get(*kind))
            .cloned()
            .map(PerceivedElement::Part);
        let size = (!same_size(self.size, other.size)).then_some(PerceivedElement::Size);
        traits.chain(parts).chain(size).collect()
    }

    /// Whether these elements meet a classification's requirements: every required trait,
    /// and exactly the required count of each part kind.
    pub(super) fn meets(
        &self,
        traits: &BTreeSet<TraitId>,
        parts: &BTreeMap<PartKindId, u32>,
    ) -> bool {
        traits.is_subset(&self.traits)
            && parts
                .iter()
                .all(|(kind, n)| self.parts.get(kind).copied().unwrap_or(0) == *n)
    }
}

/// The kind whose typical size is nearest `size`; the first of equals, so the lower key.
pub(super) fn nearest_size(
    size: Option<Length>,
    kinds: &[(&SubjectId, Visible)],
) -> Option<SubjectId> {
    let size = size?;
    let gap = |kind: &Visible| kind.size.map(|typical| (typical.0 - size.0).abs());
    kinds
        .iter()
        .filter_map(|(id, kind)| Some((*id, gap(kind)?)))
        .fold(
            None,
            |best: Option<(&SubjectId, f64)>, (id, g)| match best {
                Some((_, nearest)) if g.total_cmp(&nearest) != Ordering::Less => best,
                _ => Some((id, g)),
            },
        )
        .map(|(id, _)| id.clone())
}

/// Sizes are equal when both are absent or both are the same length. Sizes are copied
/// from content, so equal ones are bit-equal; any tolerance waits for playtesting.
fn same_size(a: Option<Length>, b: Option<Length>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.0.total_cmp(&b.0) == Ordering::Equal,
        (a, b) => a.is_none() && b.is_none(),
    }
}

fn count<'a>(kinds: impl Iterator<Item = &'a PartKindId>) -> BTreeMap<PartKindId, u32> {
    let mut counts = BTreeMap::new();
    for kind in kinds {
        *counts.entry(kind.clone()).or_default() += 1;
    }
    counts
}
