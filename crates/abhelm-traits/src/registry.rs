//! The trait registry: every checked trait, by id.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Sense, TraitId, TraitLevel};

/// A trait as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTrait {
    /// A line describing the trait.
    pub description: String,
    /// The traits held by whatever holds this one, each at its level. Every id is
    /// registered, and no chain of conferrals leads back to this trait.
    pub confers: BTreeMap<TraitId, TraitLevel>,
    /// The senses that can reveal the trait; none means only knowledge can supply it.
    pub revealed_by: BTreeSet<Sense>,
}

/// Every checked trait, by id. Built by a content load, which checks that its conferrals
/// resolve and are acyclic; expansion terminates even if they don't.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitRegistry {
    pub(crate) traits: BTreeMap<TraitId, CheckedTrait>,
}

impl TraitRegistry {
    /// The registry of `traits`. The content loader builds it once their conferrals are
    /// checked.
    #[must_use]
    pub fn new(traits: BTreeMap<TraitId, CheckedTrait>) -> Self {
        Self { traits }
    }

    /// The trait registered as `id`, if any.
    #[must_use]
    pub fn get(&self, id: &TraitId) -> Option<&CheckedTrait> {
        self.traits.get(id)
    }
}
