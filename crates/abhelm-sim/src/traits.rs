//! The traits an entity holds (Decisions 0078-2, 0044-1): its listed set, and the set
//! expanded from it through the trait registry, cached until a trait is gained or lost.
//!
//! The trait types are re-exported, so the sim's callers need no other crate to spawn.

use std::collections::BTreeMap;

pub use abhelm_traits::{
    CheckedTrait, Sense, TraitId, TraitLevel, TraitRegistry, UnregisteredTrait,
};

/// A holder's traits: what it lists, and what that expands to. Expanded when the holder
/// spawns and again only on a gain or loss, never per query or per tick.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Traits {
    /// The traits the holder's entry lists, as authored.
    pub listed: BTreeMap<TraitId, TraitLevel>,
    /// The closure of `listed` through the registry: every trait the holder holds.
    pub expanded: BTreeMap<TraitId, TraitLevel>,
}

impl Traits {
    /// `listed`, expanded through `registry`.
    ///
    /// # Errors
    /// [`UnregisteredTrait`] for a listed trait the registry doesn't hold.
    pub fn expand(
        listed: BTreeMap<TraitId, TraitLevel>,
        registry: &TraitRegistry,
    ) -> Result<Traits, UnregisteredTrait> {
        let expanded = registry.expand(listed.clone())?;
        Ok(Traits { listed, expanded })
    }
}
