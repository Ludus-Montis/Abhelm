//! Spec 0004 step 5: the event log (Decision 0004-8).

use std::collections::BTreeMap;

use abhelm_quantities::Tick;
use abhelm_sim::event_log::{EventLog, LoggedEvent, TickBeforeLast, WorldEvent};
use abhelm_sim::resolution::gather_then_apply;
use abhelm_storage::{EntityId, World};
use proptest::prelude::*;
use std::ops::{Bound, RangeBounds};

#[test]
fn read_from_a_tick_returns_only_events_at_or_after_it() {
    let mut world = World::new();
    let first = world.spawn();
    let second = world.spawn();
    let mut log = EventLog::new();
    log.append(
        Tick(3),
        WorldEvent::Spawned {
            entity: first,
            traits: BTreeMap::new(),
        },
    )
    .expect("ticks rise");
    log.append(
        Tick(7),
        WorldEvent::Spawned {
            entity: second,
            traits: BTreeMap::new(),
        },
    )
    .expect("ticks rise");

    let read = log.read(Tick(4)..);

    assert_eq!(
        read,
        [LoggedEvent {
            tick: Tick(7),
            event: WorldEvent::Spawned {
                entity: second,
                traits: BTreeMap::new()
            },
        }]
    );
}

#[test]
fn an_apply_phase_logs_a_batch_at_its_tick_in_apply_order() {
    let mut world = World::new();
    let actors: Vec<EntityId> = (0..2).map(|_| world.spawn()).collect();
    let batch_tick = Tick(12);
    let mut log = EventLog::new();

    gather_then_apply(
        &mut world,
        &actors,
        |_, actor| actor,
        |_, intents: Vec<EntityId>| {
            for actor in intents {
                log.append(batch_tick, WorldEvent::ActionResolved { actor })
                    .expect("ticks rise");
            }
        },
    );

    let expected: Vec<LoggedEvent> = actors
        .iter()
        .map(|&actor| LoggedEvent {
            tick: batch_tick,
            event: WorldEvent::ActionResolved { actor },
        })
        .collect();
    assert_eq!(log.read(..), expected);
}

#[test]
fn no_public_method_removes_or_edits_an_entry() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/event_log/*.rs");
}

#[test]
fn an_append_before_the_last_tick_is_refused_and_not_logged() {
    let mut world = World::new();
    let entity = world.spawn();
    let mut log = EventLog::new();
    log.append(
        Tick(7),
        WorldEvent::Spawned {
            entity,
            traits: BTreeMap::new(),
        },
    )
    .expect("ticks rise");

    let refused = log.append(Tick(3), WorldEvent::Despawned { entity });

    assert_eq!(
        refused,
        Err(TickBeforeLast {
            last: Tick(7),
            appended: Tick(3),
        })
    );
    assert_eq!(log.read(..).len(), 1);
}

/// A tick bound for the range property, drawn from a small window so bounds hit entries.
fn tick_bound() -> impl Strategy<Value = Bound<Tick>> {
    prop_oneof![
        Just(Bound::Unbounded),
        (0..12_u64).prop_map(|tick| Bound::Included(Tick(tick))),
        (0..12_u64).prop_map(|tick| Bound::Excluded(Tick(tick))),
    ]
}

proptest! {
    #[test]
    fn read_returns_exactly_the_entries_in_any_tick_range(
        mut ticks in prop::collection::vec(0..10_u64, 0..16),
        start in tick_bound(),
        end in tick_bound(),
    ) {
        ticks.sort_unstable();
        let mut world = World::new();
        let mut log = EventLog::new();
        for &tick in &ticks {
            let entity = world.spawn();
            log.append(Tick(tick), WorldEvent::Spawned { entity, traits: BTreeMap::new() })
                .expect("ticks rise");
        }
        let range = (start, end);
        let expected: Vec<LoggedEvent> = log
            .read(..)
            .iter()
            .filter(|entry| range.contains(&entry.tick))
            .cloned()
            .collect();

        prop_assert_eq!(log.read(range), expected);
    }
}
