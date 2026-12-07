//! The trait registry: every checked trait, by id.

use std::collections::BTreeMap;

use super::{TraitId, TraitLevel};

/// A trait as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedTrait {
    /// A line describing the trait.
    pub description: String,
    /// The traits held by whatever holds this one, each at its level. Every id is
    /// registered, and no chain of conferrals leads back to this trait.
    pub confers: BTreeMap<TraitId, TraitLevel>,
}

/// Every checked trait, by id. Built only by a load, so its conferrals are acyclic and
/// resolve.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitRegistry {
    pub(crate) traits: BTreeMap<TraitId, CheckedTrait>,
}

impl TraitRegistry {
    /// The trait registered as `id`, if any.
    #[must_use]
    pub fn get(&self, id: &TraitId) -> Option<&CheckedTrait> {
        self.traits.get(id)
    }
}
