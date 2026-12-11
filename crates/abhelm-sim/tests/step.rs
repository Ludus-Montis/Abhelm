//! Spec 0341 step 1: a step is a timed move (Decision 0341-2). It is scheduled for its
//! length over the mover's walking pace and resolves at its end, in the ordered apply.
#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::{Length, Speed, Tick, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::sim::{Command, Sim, StopCondition, StopReason};
use abhelm_sim::space::{DetailMap, Direction, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;

fn tile(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y }
}

/// A 10 × 10 map of grass, 1 m tiles, with the controlled character at (7, 3) walking 1.4 m/s.
fn walker_sim(seed: u64) -> Sim {
    let rows = vec![vec![GroundId::from("grass"); 10]; 10];
    let mut sim = Sim::on_map(seed, DetailMap::from_rows(rows, Length(1.0)).unwrap());
    let character = sim.controlled();
    sim.place(character, tile(7, 3)).unwrap();
    sim.give_walking_pace(character, Speed(1.4)).unwrap();
    sim
}

fn step(sim: &mut Sim, direction: Direction) {
    sim.advance(
        vec![Command::Act(Action::Step(direction))],
        StopCondition::NeedsDecision,
    )
    .unwrap();
}

#[test]
fn an_orthogonal_step_takes_the_tile_size_over_the_pace_and_needs_a_decision_then() {
    let mut sim = walker_sim(1);
    let character = sim.controlled();

    let early = sim
        .advance(
            vec![Command::Act(Action::Step(Direction::East))],
            StopCondition::UntilTick(Tick(713)),
        )
        .unwrap();
    assert_eq!(early.reason, StopReason::TickReached);
    assert_eq!(sim.position(character), Some(tile(7, 3)), "not there yet");

    let arrived = sim
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();
    assert_eq!(arrived.reason, StopReason::NeedsDecision);
    assert_eq!(arrived.tick, Tick(714));
    assert_eq!(sim.position(character), Some(tile(8, 3)));
}

#[test]
fn a_diagonal_step_takes_the_tile_size_times_root_two_over_the_pace() {
    let mut sim = walker_sim(1);
    let character = sim.controlled();

    let arrived = sim
        .advance(
            vec![Command::Act(Action::Step(Direction::SouthEast))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(arrived.tick, Tick(1010));
    assert_eq!(sim.position(character), Some(tile(8, 4)));
}

#[test]
fn a_step_off_the_map_stays_and_spends_the_time() {
    let mut sim = walker_sim(1);
    let character = sim.controlled();
    sim.place(character, tile(0, 0)).unwrap();

    let done = sim
        .advance(
            vec![Command::Act(Action::Step(Direction::NorthWest))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(done.tick, Tick(1010), "the time is spent");
    assert_eq!(sim.position(character), Some(tile(0, 0)));
}

#[test]
fn a_step_into_a_tile_holding_a_body_stays_and_spends_the_time() {
    let mut sim = walker_sim(1);
    let character = sim.controlled();
    let blocker = sim
        .spawn(
            BTreeMap::new(),
            Action::Wait(Ticks(5000)),
            &TraitRegistry::default(),
        )
        .unwrap();
    sim.place(blocker, tile(8, 3)).unwrap();

    let done = sim
        .advance(
            vec![Command::Act(Action::Step(Direction::East))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(done.tick, Tick(714));
    assert_eq!(sim.position(character), Some(tile(7, 3)));
    assert_eq!(sim.position(blocker), Some(tile(8, 3)));
}

/// The controlled character and a spawned walker both step into (8, 3); returns who entered.
fn contested(seed: u64) -> (bool, bool) {
    let mut sim = walker_sim(seed);
    let character = sim.controlled();
    let registry = TraitRegistry::default();
    let rival = sim
        .spawn_walker(BTreeMap::new(), Direction::West, Speed(1.4), &registry)
        .unwrap();
    sim.place(rival, tile(9, 3)).unwrap();

    step(&mut sim, Direction::East);

    let mine = sim.position(character) == Some(tile(8, 3));
    let theirs = sim.position(rival) == Some(tile(8, 3));
    (mine, theirs)
}

#[test]
fn two_movers_into_one_free_tile_on_one_tick_let_one_enter_and_the_other_stay() {
    let mut character_won = 0;
    for seed in 0..64 {
        let (mine, theirs) = contested(seed);
        assert!(mine != theirs, "exactly one enters (seed {seed})");
        assert_eq!((mine, theirs), contested(seed), "a replay agrees");
        character_won += u32::from(mine);
    }
    assert!(
        character_won > 0 && character_won < 64,
        "creation order doesn't decide: the character won {character_won} of 64"
    );
}
