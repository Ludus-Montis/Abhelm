//! Spec 0341 step 8b: what an actor is partway through, which sight reads as its motion
//! (Decision 0341-5).
#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::{Length, Speed, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::sim::{Command, Sim, StopCondition};
use abhelm_sim::space::{DetailMap, Direction, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;

/// A row of grass, the character walking at 1 m/s on its west end.
fn row() -> Sim {
    let rows = vec![vec![GroundId::from("grass"); 10]];
    let mut sim = Sim::on_map(7, DetailMap::from_rows(rows, Length(1.0)).unwrap());
    let character = sim.controlled();
    sim.place(character, TilePosition { x: 0, y: 0 }).unwrap();
    sim.give_walking_pace(character, Speed(1.0)).unwrap();
    sim
}

#[test]
fn the_controlled_character_awaiting_a_decision_takes_no_action() {
    let sim = row();

    assert_eq!(sim.action_underway(sim.controlled()), None);
}

#[test]
fn the_controlled_character_partway_through_a_step_is_taking_it() {
    let mut sim = row();

    sim.advance(
        vec![Command::Act(Action::Step(Direction::East))],
        StopCondition::TicksElapsed(Ticks(10)),
    )
    .unwrap();

    assert_eq!(
        sim.action_underway(sim.controlled()),
        Some(Action::Step(Direction::East))
    );
}

#[test]
fn another_actor_is_taking_the_action_it_repeats_until_it_dies() {
    let mut sim = row();
    let repeat = Action::Wait(Ticks(300));
    let rat = sim
        .spawn(BTreeMap::new(), repeat, &TraitRegistry::default())
        .unwrap();
    sim.place(rat, TilePosition { x: 1, y: 0 }).unwrap();

    assert_eq!(sim.action_underway(rat), Some(repeat));

    sim.advance(
        vec![Command::Act(Action::Slay(Some(rat)))],
        StopCondition::NeedsDecision,
    )
    .unwrap();

    assert_eq!(sim.action_underway(rat), None);
}
