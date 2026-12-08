//! Two-phase resolution (Decision 0004-2): gather, then apply.
//!
//! **Gather** runs a pure function per actor over one read-only [`World`], in parallel, and
//! collects the intents in the actors' index order. **Apply** receives every intent at once
//! and changes the world serially, by rule. All actors read the same state, so neither the
//! thread count nor the order they were created in decides an outcome.
//!
//! Parallel reductions are forbidden in outcomes: reduce serially, in the collected order.

use abhelm_storage::{EntityId, World};
use rayon::prelude::*;

/// Every actor's intent, gathered from the same `world` in parallel. The result is in the
/// order of `actors`, whatever the thread count.
pub fn gather<Intent, Gather>(world: &World, actors: &[EntityId], gather: Gather) -> Vec<Intent>
where
    Intent: Send,
    Gather: Fn(&World, EntityId) -> Intent + Sync,
{
    actors
        .par_iter()
        .map(|&actor| gather(world, actor))
        .collect()
}

/// One batch: [`gather`] every actor's intent from the current state, then hand them all to
/// `apply`, which changes the world serially.
pub fn gather_then_apply<Intent, Gather, Apply>(
    world: &mut World,
    actors: &[EntityId],
    gather: Gather,
    apply: Apply,
) where
    Intent: Send,
    Gather: Fn(&World, EntityId) -> Intent + Sync,
    Apply: FnOnce(&mut World, Vec<Intent>),
{
    let intents = self::gather(world, actors, gather);
    apply(world, intents);
}
