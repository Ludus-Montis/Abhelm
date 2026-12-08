//! The scheduler (spec 0004 step 4): a discrete-event priority queue keyed by the tick each
//! actor is next ready (`docs/design/03-time-and-turns.md`, Decision 0004-2).
//!
//! Every actor ready at the earliest tick pops as one [`Batch`] for gather/apply, and the
//! clock jumps to that tick. Empty ticks are never visited, so a gap costs one pop whatever
//! its length. Entries are keyed by tick only: ties are never ordered by [`EntityId`] (which
//! has no `Ord`), so a batch is a set and its order means nothing.

use std::collections::BTreeMap;
use std::fmt;

use abhelm_quantities::{Tick, Ticks};
use abhelm_storage::{EntityId, World};

/// Every actor ready at one tick, resolved together by gather/apply.
#[derive(Debug, PartialEq)]
pub struct Batch {
    /// The tick the actors are ready at; the clock reads it once the batch pops.
    pub tick: Tick,
    /// The ready actors, a set: their order means nothing and no outcome may depend on it
    /// (Decision 0004-2).
    pub actors: Vec<EntityId>,
}

/// A span would make an actor ready past the last tick, so [`Scheduler::schedule`] refused
/// it and queued nothing. Bad input, such as an absurd content duration, never panics the
/// sim (Decision 0009-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickOverflow {
    /// The clock when the span was refused.
    pub now: Tick,
    /// The refused span.
    pub ready_in: Ticks,
}

impl fmt::Display for TickOverflow {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?} after {:?} passes the last tick",
            self.ready_in, self.now
        )
    }
}

impl std::error::Error for TickOverflow {}

/// The tick-keyed queue of when each actor is next ready, and the clock it drives.
///
/// Schedule an actor once per readiness: after its batch resolves, re-queue it with
/// [`Scheduler::schedule`]. A despawned actor is not removed when it despawns; it is
/// skipped when its tick pops (lazy removal), so despawning costs the scheduler nothing.
#[derive(Debug, Default)]
pub struct Scheduler {
    now: Tick,
    ready_at: BTreeMap<Tick, Vec<EntityId>>,
}

impl Scheduler {
    /// An empty scheduler whose clock reads tick 0.
    pub fn new() -> Self {
        Self::default()
    }

    /// The current tick: the tick of the last batch popped, or 0 before the first.
    pub fn now(&self) -> Tick {
        self.now
    }

    /// Queues `actor` to be ready `ready_in` ticks from now. O(log n) in the queued ticks.
    ///
    /// # Errors
    /// [`TickOverflow`] if that would pass the last tick; nothing is queued.
    pub fn schedule(&mut self, actor: EntityId, ready_in: Ticks) -> Result<(), TickOverflow> {
        let ready = self.now.checked_add(ready_in).ok_or(TickOverflow {
            now: self.now,
            ready_in,
        })?;
        self.ready_at.entry(ready).or_default().push(actor);
        Ok(())
    }

    /// Pops every actor `world` still holds that is ready at the earliest queued tick, and
    /// moves the clock there. Ticks whose actors have all despawned are dropped on the way;
    /// `None` once nothing live is queued.
    ///
    /// Each queued entry is popped at most once, so the work is O(log n) per tick popped
    /// plus one liveness check per entry, never per tick of the gap.
    pub fn next_batch(&mut self, world: &World) -> Option<Batch> {
        self.pop_live(world, None)
    }

    /// As [`Scheduler::next_batch`], but pops only a tick at or before `last`. When none
    /// is queued, the clock moves to `last` (never backwards) and the result is `None`, so
    /// a tick limit is reached even when no actor is ready on it.
    pub fn next_batch_until(&mut self, world: &World, last: Tick) -> Option<Batch> {
        let batch = self.pop_live(world, Some(last));
        if batch.is_none() {
            self.now = self.now.max(last);
        }
        batch
    }

    /// Every queued tick with its actors, earliest first, each tick's actors in queued order,
    /// for a snapshot. Despawned actors not yet skipped are included.
    pub fn queue(&self) -> impl Iterator<Item = (Tick, &[EntityId])> {
        self.ready_at
            .iter()
            .map(|(tick, actors)| (*tick, actors.as_slice()))
    }

    /// A scheduler whose clock reads `now` with `queue` queued: the inverse of
    /// [`Scheduler::queue`], for restoring a snapshot.
    pub fn restored(now: Tick, queue: BTreeMap<Tick, Vec<EntityId>>) -> Self {
        Self {
            now,
            ready_at: queue,
        }
    }

    /// Pops the earliest tick, no later than `last` if given, that still holds a live actor.
    fn pop_live(&mut self, world: &World, last: Option<Tick>) -> Option<Batch> {
        while let Some(entry) = self.ready_at.first_entry() {
            if last.is_some_and(|last| *entry.key() > last) {
                return None;
            }
            let (tick, mut actors) = entry.remove_entry();
            actors.retain(|&actor| world.contains(actor));
            if !actors.is_empty() {
                self.now = tick;
                return Some(Batch { tick, actors });
            }
        }
        None
    }
}
