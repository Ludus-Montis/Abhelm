//! Spec 0004 step 6, the port half (Decision 0039-1): a frontend drives the sim through
//! `abhelm_api::Port` alone, and `SimPort` adapts it to the sim's own contract.

#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_api::{
    AdvanceError, Command, CommandScript, Direction, Port, StopCondition, StopReason,
};
use abhelm_perception::sim_port::{Perception, SimPort};
use abhelm_quantities::{Length, Tick, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::sim::{Command as SimCommand, Sim, StopCondition as SimStopCondition};
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;

/// The sim behind a port: the controlled character and one actor repeating 300-tick waits.
fn sim_port(seed: u64) -> SimPort {
    let mut sim = Sim::new(seed);
    sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(300)),
        &TraitRegistry::default(),
    )
    .unwrap();
    SimPort::new(sim, Perception::default())
}

#[test]
fn a_frontend_drives_the_sim_through_the_port_alone() {
    let mut adapter = sim_port(42);
    let port: &mut dyn Port = &mut adapter;

    let advance = port
        .advance(
            vec![Command::Wait(Ticks(1200))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(advance.reason, StopReason::NeedsDecision);
    assert_eq!(advance.tick, Tick(1200));
}

#[test]
fn a_command_script_replayed_through_the_port_gives_equal_event_logs() {
    let script = CommandScript {
        entries: vec![
            (Tick(0), Command::Wait(Ticks(250))),
            (Tick(250), Command::Wait(Ticks(1000))),
        ],
    };
    let (mut first, mut replay) = (sim_port(42), sim_port(42));

    let ended = script.run(&mut first, Tick(3000)).unwrap();
    script.run(&mut replay, Tick(3000)).unwrap();

    assert_eq!(ended.reason, StopReason::TickReached);
    assert_eq!(ended.tick, Tick(3000));
    let log = first.sim().event_log().read(..);
    assert!(log.len() > 2, "{log:?}");
    assert_eq!(log, replay.sim().event_log().read(..));
}

#[test]
fn tick_limits_map_to_their_stop_reasons() {
    let mut port = sim_port(42);

    let elapsed = port
        .advance(Vec::new(), StopCondition::TicksElapsed(Ticks(500)))
        .unwrap();
    let reached = port
        .advance(Vec::new(), StopCondition::UntilTick(Tick(800)))
        .unwrap();

    assert_eq!(
        (elapsed.reason, elapsed.tick),
        (StopReason::TicksElapsed, Tick(500))
    );
    assert_eq!(
        (reached.reason, reached.tick),
        (StopReason::TickReached, Tick(800))
    );
}

#[test]
fn refusals_map_to_port_errors() {
    let mut port = sim_port(42);
    let wait = Command::Wait(Ticks(1000));
    port.advance(vec![wait], StopCondition::TicksElapsed(Ticks(1)))
        .unwrap();

    assert_eq!(
        port.advance(vec![wait], StopCondition::NeedsDecision),
        Err(AdvanceError::NotAwaitingDecision)
    );
    assert_eq!(
        port.advance(Vec::new(), StopCondition::TicksElapsed(Ticks(u64::MAX))),
        Err(AdvanceError::PastLastTick)
    );
}

#[test]
fn no_controlled_character_reaches_the_port_as_its_own_reason() {
    let mut sim = Sim::new(42);
    sim.despawn(sim.controlled()).unwrap();
    let mut port = SimPort::new(sim, Perception::default());

    let advance = port
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();

    assert_eq!(advance.reason, StopReason::NoControlledCharacter);
}

#[test]
fn a_dead_controlled_character_reaches_the_port_as_its_own_reason() {
    let map = DetailMap::from_rows(vec![vec![GroundId::from("grass")]], Length(1.0)).unwrap();
    let mut sim = Sim::on_map(42, map);
    let character = sim.controlled();
    sim.place(character, TilePosition { x: 0, y: 0 }).unwrap();
    sim.advance(
        vec![SimCommand::Act(Action::Slay(Some(character)))],
        SimStopCondition::NeedsDecision,
    )
    .unwrap();
    let mut port = SimPort::new(sim, Perception::default());

    let advance = port
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();

    assert_eq!(advance.reason, StopReason::ControlledCharacterDead);
}

#[test]
fn a_move_through_the_port_steps_in_every_direction_and_a_missing_pace_is_refused() {
    use abhelm_quantities::{Length, Speed};
    use abhelm_sim::space::{DetailMap, GroundId, TilePosition};

    let directions = [
        (Direction::North, (1, 0)),
        (Direction::NorthEast, (2, 0)),
        (Direction::East, (2, 1)),
        (Direction::SouthEast, (2, 2)),
        (Direction::South, (1, 2)),
        (Direction::SouthWest, (0, 2)),
        (Direction::West, (0, 1)),
        (Direction::NorthWest, (0, 0)),
    ];
    for (direction, (x, y)) in directions {
        let rows = vec![vec![GroundId::from("grass"); 3]; 3];
        let mut sim = Sim::on_map(1, DetailMap::from_rows(rows, Length(1.0)).unwrap());
        let character = sim.controlled();
        sim.place(character, TilePosition { x: 1, y: 1 }).unwrap();
        sim.give_walking_pace(character, Speed(1.4)).unwrap();
        let mut port = SimPort::new(sim, Perception::default());

        port.advance(vec![Command::Move(direction)], StopCondition::NeedsDecision)
            .unwrap();

        let at = port.sim().position(port.sim().controlled());
        assert_eq!(at, Some(TilePosition { x, y }), "{direction:?}");
    }

    let mut paceless = SimPort::new(Sim::new(1), Perception::default());
    let refused = paceless.advance(
        vec![Command::Move(Direction::East)],
        StopCondition::NeedsDecision,
    );
    assert_eq!(refused.err(), Some(AdvanceError::CannotWalk));
}
