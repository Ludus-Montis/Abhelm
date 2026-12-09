//! The event log (Decision 0004-8): an append-only, typed history of the world.
//!
//! The apply phase writes it, in apply order, so entries are in tick order. No method edits
//! or removes an entry; the log is read by tick range. The same records will queue the
//! checks that follow change.

use std::collections::BTreeMap;
use std::ops::{Bound, RangeBounds};

use abhelm_quantities::Tick;
use abhelm_storage::EntityId;
use abhelm_traits::{TraitId, TraitLevel};

/// Something that happened in the world (truth).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum WorldEvent {
    /// `entity` came into the world, holding `traits` (expanded, Decision 0044-1).
    Spawned {
        entity: EntityId,
        traits: BTreeMap<TraitId, TraitLevel>,
    },
    /// `entity` left the world.
    Despawned { entity: EntityId },
    /// An action of `actor`'s took effect.
    ActionResolved { actor: EntityId },
}

/// One event-log entry: when, and what.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LoggedEvent {
    /// The tick of the batch that applied it.
    pub tick: Tick,
    pub event: WorldEvent,
}

/// The append-only event log.
#[derive(Clone, Default, Debug)]
pub struct EventLog {
    entries: Vec<LoggedEvent>,
}

impl EventLog {
    /// An empty log.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `event` at `tick`, after every earlier entry. Entries stay in tick order, so an
    /// append before the last entry's tick is refused.
    ///
    /// # Errors
    /// [`TickBeforeLast`] when `tick` is earlier than the last entry's; nothing is logged.
    pub fn append(&mut self, tick: Tick, event: WorldEvent) -> Result<(), TickBeforeLast> {
        self.accepts(tick)?;
        self.entries.push(LoggedEvent { tick, event });
        Ok(())
    }

    /// Whether an entry at `tick` would be appended, without appending one.
    ///
    /// # Errors
    /// [`TickBeforeLast`] when `tick` is earlier than the last entry's.
    pub fn accepts(&self, tick: Tick) -> Result<(), TickBeforeLast> {
        match self.entries.last().map(|entry| entry.tick) {
            Some(last) if tick < last => Err(TickBeforeLast {
                last,
                appended: tick,
            }),
            _ => Ok(()),
        }
    }

    /// A log holding `entries`, appended in order: the inverse of reading it whole.
    ///
    /// # Errors
    /// [`TickBeforeLast`] at the first entry out of tick order.
    pub fn from_entries(
        entries: impl IntoIterator<Item = LoggedEvent>,
    ) -> Result<Self, TickBeforeLast> {
        let mut log = Self::new();
        for entry in entries {
            log.append(entry.tick, entry.event)?;
        }
        Ok(log)
    }

    /// The entries whose tick lies in `ticks`, in append order. Two binary searches: O(log n)
    /// whatever the log's length.
    pub fn read(&self, ticks: impl RangeBounds<Tick>) -> &[LoggedEvent] {
        let start = self.index_after(ticks.start_bound(), RangeEnd::Start);
        let end = self.index_after(ticks.end_bound(), RangeEnd::End);
        self.entries.get(start..end.max(start)).unwrap_or_default()
    }

    /// The index of the first entry that is not before `bound`: for a start bound, the first
    /// entry inside the range; for an end bound, the first entry past it.
    fn index_after(&self, bound: Bound<&Tick>, end: RangeEnd) -> usize {
        match (bound, end) {
            (Bound::Unbounded, RangeEnd::Start) => 0,
            (Bound::Unbounded, RangeEnd::End) => self.entries.len(),
            (Bound::Included(&tick), RangeEnd::Start) | (Bound::Excluded(&tick), RangeEnd::End) => {
                self.entries.partition_point(|entry| entry.tick < tick)
            }
            (Bound::Excluded(&tick), RangeEnd::Start) | (Bound::Included(&tick), RangeEnd::End) => {
                self.entries.partition_point(|entry| entry.tick <= tick)
            }
        }
    }
}

/// Which end of a tick range a bound is.
#[derive(Clone, Copy)]
enum RangeEnd {
    Start,
    End,
}

/// An append at a tick earlier than the log's last entry: the log is in tick order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TickBeforeLast {
    /// The last entry's tick.
    pub last: Tick,
    /// The tick that was refused.
    pub appended: Tick,
}
