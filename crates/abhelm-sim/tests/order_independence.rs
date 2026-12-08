//! Spec 0004 step 1: neither creation order nor thread count decides an outcome
//! (Decisions 0004-1 and 0004-2, `docs/process/sim-rules.md`).
//!
//! The toy rule: each entity moves one step on each axis towards the mean position of its
//! neighbours (the others within `NEIGHBOURHOOD`). Positions are integers so the mean is
//! exact in any summing order; the rule itself must not make order matter.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use abhelm_sim::resolution::gather_then_apply;
use abhelm_storage::{EntityId, World};
use proptest::prelude::*;

/// A toy grid position (test-only; not a sim quantity).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Position {
    x: i64,
    y: i64,
}

/// Where an entity started, so outcomes can be matched without its id.
#[derive(Clone, Copy)]
struct Start(Position);

/// The toy rule's intent: where one entity will stand.
struct Move {
    actor: EntityId,
    to: Position,
}

/// How far a neighbour may stand, on each axis.
const NEIGHBOURHOOD: i64 = 4;

/// Bounded by design: the property tests hold at most `MAX_ENTITIES`, so comparing all
/// pairs is at most 32² reads.
const MAX_ENTITIES: usize = 32;

fn gather(world: &World, actor: EntityId) -> Move {
    let here = *world
        .get::<Position>(actor)
        .expect("an actor has a position");
    let (mut sum_x, mut sum_y, mut count) = (0, 0, 0);
    for other in world.each::<Position>() {
        if other == actor {
            continue;
        }
        let there = *world.get::<Position>(other).expect("each yields holders");
        if (there.x - here.x).abs() <= NEIGHBOURHOOD && (there.y - here.y).abs() <= NEIGHBOURHOOD {
            sum_x += there.x;
            sum_y += there.y;
            count += 1;
        }
    }
    let to = if count == 0 {
        here
    } else {
        Position {
            x: here.x + (sum_x - here.x * count).signum(),
            y: here.y + (sum_y - here.y * count).signum(),
        }
    };
    Move { actor, to }
}

fn apply(world: &mut World, intents: Vec<Move>) {
    for intent in intents {
        world
            .insert(intent.actor, intent.to)
            .expect("the actor exists");
    }
}

/// Spawns `positions` in the given order, resolves one batch over every entity, and returns
/// the sorted `(start, end)` outcomes.
fn outcomes(positions: &[Position]) -> Vec<(Position, Position)> {
    let mut world = World::new();
    for &position in positions {
        let entity = world.spawn();
        world.insert(entity, position).expect("just spawned");
        world.insert(entity, Start(position)).expect("just spawned");
    }
    let actors = world.each::<Position>();
    gather_then_apply(&mut world, &actors, gather, apply);
    let mut outcomes: Vec<_> = world
        .each::<Start>()
        .into_iter()
        .map(|entity| {
            let start = world.get::<Start>(entity).expect("held").0;
            let end = *world.get::<Position>(entity).expect("held");
            (start, end)
        })
        .collect();
    outcomes.sort();
    outcomes
}

fn on_threads(threads: usize, positions: &[Position]) -> Vec<(Position, Position)> {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a thread pool")
        .install(|| outcomes(positions))
}

fn positions() -> impl Strategy<Value = Vec<Position>> {
    prop::collection::vec(
        (-8_i64..8, -8_i64..8).prop_map(|(x, y)| Position { x, y }),
        0..MAX_ENTITIES,
    )
}

proptest! {
    #[test]
    fn spawning_in_reversed_order_gives_the_same_outcomes(positions in positions()) {
        let reversed: Vec<_> = positions.iter().rev().copied().collect();
        prop_assert_eq!(outcomes(&positions), outcomes(&reversed));
    }

    #[test]
    fn one_thread_and_four_threads_give_the_same_outcomes(positions in positions()) {
        prop_assert_eq!(on_threads(1, &positions), on_threads(4, &positions));
    }
}

/// The rule reads one state: two neighbours swap towards each other, neither seeing the
/// other's move (a sequential update would let the second see the first's new position).
#[test]
fn every_actor_gathers_from_the_same_state() {
    let a = Position { x: 0, y: 0 };
    let b = Position { x: 2, y: 0 };
    let moved = outcomes(&[a, b]);
    assert_eq!(
        moved,
        vec![(a, Position { x: 1, y: 0 }), (b, Position { x: 1, y: 0 })]
    );
}

/// `gather` returns the intents in the order of `actors`, whatever the thread count.
#[test]
fn gather_keeps_the_order_of_the_actors() {
    let mut world = World::new();
    let actors: Vec<EntityId> = (0..64).map(|_| world.spawn()).rev().collect();
    for threads in [1, 4] {
        let gathered = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a thread pool")
            .install(|| abhelm_sim::resolution::gather(&world, &actors, |_, actor| actor));
        assert_eq!(gathered, actors, "on {threads} threads");
    }
}
