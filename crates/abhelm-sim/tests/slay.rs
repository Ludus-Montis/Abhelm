//! Spec 0341 step 8a: a slay stub kills what is in reach, and death is a state on the same
//! entity (Decision 0341-5). A slay resolves at its end in the ordered apply; a living body
//! on the actor's tile or an adjacent one gains `Dead`, lies down and leaves the scheduler.
#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::{Length, Speed, Tick, Ticks};
use abhelm_sim::action::{Action, SLAY_DURATION};
use abhelm_sim::body::Posture;
use abhelm_sim::event_log::WorldEvent;
use abhelm_sim::sim::{Command, EntityId, Sim, StopCondition, StopReason};
use abhelm_sim::snapshot::Snapshot;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;

fn tile(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y }
}

/// A 30 × 10 map of grass, 1 m tiles: the character at (17, 3), and a giant rat at (18, 3)
/// that waits 300 ticks at a time.
fn camp(seed: u64) -> (Sim, EntityId) {
    let rows = vec![vec![GroundId::from("grass"); 30]; 10];
    let mut sim = Sim::on_map(seed, DetailMap::from_rows(rows, Length(1.0)).unwrap());
    let character = sim.controlled();
    sim.place(character, tile(17, 3)).unwrap();
    sim.give_walking_pace(character, Speed(1.4)).unwrap();
    let rat = creature(&mut sim, tile(18, 3));
    (sim, rat)
}

fn creature(sim: &mut Sim, at: TilePosition) -> EntityId {
    let spawned = sim
        .spawn(
            BTreeMap::new(),
            Action::Wait(Ticks(300)),
            &TraitRegistry::default(),
        )
        .unwrap();
    sim.place(spawned, at).unwrap();
    spawned
}

/// The controlled character slays `target`, and the run goes on until it decides again.
fn slay(sim: &mut Sim, target: Option<EntityId>) -> Tick {
    let start = sim.now();
    let done = sim
        .advance(
            vec![Command::Act(Action::Slay(target))],
            StopCondition::NeedsDecision,
        )
        .unwrap();
    assert_eq!(done.reason, StopReason::NeedsDecision);
    assert_eq!(
        done.tick,
        start.checked_add(SLAY_DURATION).unwrap(),
        "the time is spent"
    );
    done.tick
}

/// How many times `actor`'s action resolved after `tick`.
fn resolved_after(sim: &Sim, actor: EntityId, tick: Tick) -> usize {
    sim.event_log()
        .read(Tick(tick.0 + 1)..)
        .iter()
        .filter(|logged| logged.event == WorldEvent::ActionResolved { actor })
        .count()
}

#[test]
fn a_slain_rat_is_dead_where_it_was_lying_and_no_longer_scheduled() {
    let (mut sim, rat) = camp(1);
    assert!(!sim.is_dead(rat));
    assert_eq!(sim.posture(rat), Posture::Standing);

    let slain_at = slay(&mut sim, Some(rat));

    assert!(sim.is_dead(rat));
    assert_eq!(sim.position(rat), Some(tile(18, 3)), "the body stays");
    assert_eq!(sim.posture(rat), Posture::Lying);
    sim.advance(
        vec![Command::Act(Action::Wait(Ticks(5000)))],
        StopCondition::NeedsDecision,
    )
    .unwrap();
    assert_eq!(resolved_after(&sim, rat, slain_at), 0, "it no longer acts");
}

#[test]
fn a_slay_on_a_body_two_tiles_away_changes_nothing() {
    let (mut sim, rat) = camp(1);
    sim.place(rat, tile(19, 3)).unwrap();

    slay(&mut sim, Some(rat));

    assert!(!sim.is_dead(rat));
    assert_eq!(sim.posture(rat), Posture::Standing);
}

#[test]
fn a_slay_naming_nothing_changes_nothing() {
    let (mut sim, rat) = camp(1);

    slay(&mut sim, None);

    assert!(!sim.is_dead(rat));
}

#[test]
fn a_slay_on_a_body_already_dead_changes_nothing_and_spends_the_time() {
    let (mut sim, rat) = camp(1);
    slay(&mut sim, Some(rat));
    let before = sim.snapshot().unwrap().to_json().unwrap();

    slay(&mut sim, Some(rat));

    assert!(sim.is_dead(rat));
    let after = sim.snapshot().unwrap().to_json().unwrap();
    let components = |json: &str| {
        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        value["components"].clone()
    };
    assert_eq!(components(&before), components(&after));
}

#[test]
fn a_character_that_slays_themself_is_dead_and_decides_nothing_more() {
    let (mut sim, _) = camp(1);
    let character = sim.controlled();

    let done = sim
        .advance(
            vec![Command::Act(Action::Slay(Some(character)))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(done.reason, StopReason::ControlledCharacterDead);
    assert!(sim.is_dead(character));
    let again = sim
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();
    assert_eq!(again.reason, StopReason::ControlledCharacterDead);
}

#[test]
fn a_slain_rat_restores_dead_and_lying_from_a_snapshot() {
    let (mut sim, rat) = camp(1);
    slay(&mut sim, Some(rat));

    let json = sim.snapshot().unwrap().to_json().unwrap();
    let resumed = Sim::from_snapshot(Snapshot::from_json(&json).unwrap()).unwrap();

    assert!(resumed.is_dead(rat));
    assert_eq!(resumed.posture(rat), Posture::Lying);
    assert_eq!(resumed.position(rat), Some(tile(18, 3)));
}

#[test]
fn a_slay_in_flight_survives_a_snapshot() {
    let (mut sim, rat) = camp(1);
    sim.advance(
        vec![Command::Act(Action::Slay(Some(rat)))],
        StopCondition::UntilTick(Tick(100)),
    )
    .unwrap();

    let json = sim.snapshot().unwrap().to_json().unwrap();
    let mut resumed = Sim::from_snapshot(Snapshot::from_json(&json).unwrap()).unwrap();
    assert!(!resumed.is_dead(rat), "not yet");
    resumed
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();

    assert!(resumed.is_dead(rat));
}

#[test]
fn a_snapshot_naming_a_slay_target_no_entity_can_have_is_refused() {
    let (mut sim, rat) = camp(1);
    sim.advance(
        vec![Command::Act(Action::Slay(Some(rat)))],
        StopCondition::UntilTick(Tick(100)),
    )
    .unwrap();
    let mut snapshot = sim.snapshot().unwrap();
    let underway = snapshot.components.get_mut("underway").unwrap();
    underway[0].value = serde_json::json!({ "slay": { "target": 0 } });

    let refused = Sim::from_snapshot(snapshot).err().unwrap().to_string();
    assert!(refused.contains("is not an entity id"), "{refused}");
}
