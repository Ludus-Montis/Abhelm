//! Trait expansion: the traits a holder lists, closed under conferral (Decision 0078-2).

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use crate::{TraitId, TraitLevel, TraitRegistry};

/// A listed trait the registry doesn't hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnregisteredTrait(pub TraitId);

impl fmt::Display for UnregisteredTrait {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "no trait `{}` is registered", self.0.0)
    }
}

impl std::error::Error for UnregisteredTrait {}

impl TraitRegistry {
    /// Every trait held by a holder that lists `listed`: the listed traits and,
    /// transitively, what each confers (a fixed point). A trait that arrives more than
    /// once is held at its highest level, so the order of `listed` doesn't matter.
    ///
    /// Serves spawn and runtime alike: to gain or lose any trait, a grouping one included,
    /// expand the changed listed set again. A conferred trait goes with its conferrer unless
    /// it is listed directly or conferred by another trait still held.
    ///
    /// Bounded: each trait's conferrals are queued once, when it is first held, so the
    /// work is linear in the listed traits plus the conferrals reached.
    ///
    /// # Errors
    /// A listed trait isn't registered.
    pub fn expand(
        &self,
        listed: impl IntoIterator<Item = (TraitId, TraitLevel)>,
    ) -> Result<BTreeMap<TraitId, TraitLevel>, UnregisteredTrait> {
        let mut held = BTreeMap::new();
        let mut arriving: Vec<(TraitId, TraitLevel)> = listed.into_iter().collect();
        while let Some((id, level)) = arriving.pop() {
            let Some(registered) = self.traits.get(&id) else {
                return Err(UnregisteredTrait(id));
            };
            match held.entry(id) {
                Entry::Vacant(slot) => {
                    slot.insert(level);
                    let conferred = registered.confers.iter();
                    arriving.extend(conferred.map(|(id, level)| (id.clone(), *level)));
                }
                Entry::Occupied(mut slot) => {
                    if level > *slot.get() {
                        slot.insert(level);
                    }
                }
            }
        }
        Ok(held)
    }
}
