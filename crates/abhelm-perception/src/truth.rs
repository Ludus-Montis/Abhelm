//! What a percept is in truth, for the truth sidecar only (spec 0275 step 4, Decision
//! 0275-3): a *debug adapter behind a feature flag*. It is built only with the cargo
//! feature `showcase-truth`, which only the scenario runner's `abhelm-truth` command
//! enables; no frontend and not the api do (`cargo xtask truth-feature`). Nothing here
//! crosses the port.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::Length;
use abhelm_sim::body::PartKindId;
use abhelm_sim::mind::Aspect;
use abhelm_sim::sim::{EntityId, Sim};
use abhelm_sim::traits::{TraitId, TraitRegistry};

use crate::sense::{seen_parts, seen_traits};

/// What one perceived thing is in truth.
#[derive(Debug, Clone, PartialEq)]
pub struct Truth {
    /// The entity it is; the launcher names its kind from the entity it spawned.
    pub entity: EntityId,
    /// How big it is, if it has a size.
    pub size: Option<Length>,
    /// Every trait it holds, expanded, seen or not.
    pub traits: BTreeSet<TraitId>,
    /// How many of each part kind its body has, seen or not.
    pub parts: BTreeMap<PartKindId, u32>,
    /// The traits and part kinds sight reveals.
    pub seen: BTreeSet<Aspect>,
}

/// What `entity` is in truth in `sim` now; `registry` says which senses reveal each trait.
/// Bounded by its traits and parts.
pub(crate) fn of(sim: &Sim, entity: EntityId, registry: &TraitRegistry) -> Truth {
    let body = sim.body(entity).unwrap_or_default();
    let traits: BTreeSet<TraitId> = sim
        .traits(entity)
        .map(|held| held.expanded.into_keys().collect())
        .unwrap_or_default();
    let seen_traits = seen_traits(traits.iter(), registry)
        .into_iter()
        .map(Aspect::Trait);
    let seen_parts = seen_parts(body.clone()).into_values().map(Aspect::Part);
    let mut parts = BTreeMap::new();
    for part in body.parts.values() {
        *parts.entry(part.kind.clone()).or_default() += 1;
    }
    Truth {
        entity,
        size: body.size,
        traits,
        parts,
        seen: seen_traits.chain(seen_parts).collect(),
    }
}
