//! Spec 0004 step 4: the scheduler pops every actor ready at the earliest tick as one batch,
//! jumps the clock there, and never walks the empty ticks between (Decision 0004-2,
//! `docs/design/03-time-and-turns.md`).

use abhelm_quantities::{Tick, Ticks};
use abhelm_sim::scheduler::{Scheduler, TickOverflow};
use abhelm_storage::{EntityId, World};

/// True if `first` and `second` hold the same actors, whatever their order. `EntityId` has
/// no `Ord`, so this compares by membership.
fn same_set(first: &[EntityId], second: &[EntityId]) -> bool {
    first.len() == second.len() && first.iter().all(|actor| second.contains(actor))
}

#[test]
fn actors_ready_at_one_tick_pop_together_and_the_clock_jumps_there() {
    let mut world = World::new();
    let (early, also_early, late) = (world.spawn(), world.spawn(), world.spawn());
    let mut scheduler = Scheduler::new();
    scheduler.schedule(early, Ticks(5)).unwrap();
    scheduler.schedule(late, Ticks(9)).unwrap();
    scheduler.schedule(also_early, Ticks(5)).unwrap();

    let batch = scheduler
        .next_batch(&world)
        .expect("two actors are ready at tick 5");

    assert_eq!(batch.tick, Tick(5));
    assert!(same_set(&batch.actors, &[early, also_early]));
    assert_eq!(scheduler.now(), Tick(5));
}

#[test]
fn an_empty_gap_is_crossed_in_one_pop() {
    let mut world = World::new();
    let actor = world.spawn();
    let mut scheduler = Scheduler::new();
    // 10⁹ is the spec's gap; 10¹⁸ is one no per-tick loop could walk before the test times
    // out, so passing it shows the work does not grow with the gap.
    for gap in [Ticks(1_000_000_000), Ticks(1_000_000_000_000_000_000)] {
        let start = scheduler.now();
        scheduler.schedule(actor, gap).unwrap();

        let batch = scheduler.next_batch(&world).expect("the actor is queued");

        assert_eq!(batch.tick, start + gap);
        assert_eq!(scheduler.now(), start + gap);
        assert!(scheduler.next_batch(&world).is_none());
    }
}

#[test]
fn reversed_insertion_gives_equal_batches_as_sets() {
    let mut world = World::new();
    let actors: Vec<EntityId> = (0..12).map(|_| world.spawn()).collect();
    let entries: Vec<(EntityId, Ticks)> = actors
        .iter()
        .zip([3, 7, 3, 1, 7, 7, 3, 1, 12, 3, 7, 1])
        .map(|(&actor, ready)| (actor, Ticks(ready)))
        .collect();
    let mut forward = Scheduler::new();
    let mut reversed = Scheduler::new();
    for &(actor, ready) in &entries {
        forward.schedule(actor, ready).unwrap();
    }
    for &(actor, ready) in entries.iter().rev() {
        reversed.schedule(actor, ready).unwrap();
    }

    let mut batches = 0;
    loop {
        match (forward.next_batch(&world), reversed.next_batch(&world)) {
            (Some(first), Some(second)) => {
                assert_eq!(first.tick, second.tick);
                assert!(same_set(&first.actors, &second.actors));
                batches += 1;
            }
            (None, None) => break,
            (first, second) => panic!("one ran dry first: {first:?} vs {second:?}"),
        }
    }
    assert_eq!(batches, 4);
}

#[test]
fn a_despawned_actor_still_queued_never_appears_in_a_batch() {
    let mut world = World::new();
    let (survivor, despawned, alone) = (world.spawn(), world.spawn(), world.spawn());
    let mut scheduler = Scheduler::new();
    scheduler.schedule(survivor, Ticks(2)).unwrap();
    scheduler.schedule(despawned, Ticks(2)).unwrap();
    scheduler.schedule(alone, Ticks(4)).unwrap();
    world.despawn(despawned).unwrap();
    world.despawn(alone).unwrap();

    let batch = scheduler.next_batch(&world).expect("the survivor is ready");

    assert_eq!(batch.actors, vec![survivor]);
    assert!(
        scheduler.next_batch(&world).is_none(),
        "a tick whose actors all despawned yields no batch"
    );
}

#[test]
fn a_span_past_the_last_tick_is_refused_and_queues_nothing() {
    let mut world = World::new();
    let (actor, other) = (world.spawn(), world.spawn());
    let mut scheduler = Scheduler::new();
    scheduler.schedule(actor, Ticks(u64::MAX)).unwrap();
    scheduler
        .next_batch(&world)
        .expect("the actor is queued at the last tick");

    let refused = scheduler.schedule(other, Ticks(1));

    assert_eq!(
        refused,
        Err(TickOverflow {
            now: Tick(u64::MAX),
            ready_in: Ticks(1)
        })
    );
    assert!(scheduler.next_batch(&world).is_none());
}

#[test]
fn a_tick_overflow_says_which_span_passed_the_last_tick_and_from_when() {
    let refused = TickOverflow {
        now: Tick(40),
        ready_in: Ticks(u64::MAX),
    };

    assert_eq!(
        refused.to_string(),
        format!("Ticks({}) after Tick(40) passes the last tick", u64::MAX)
    );
}
