//! Spec 0004 step 7: snapshot and digest (Decision 0004-8). A snapshot is the whole run state
//! as versioned JSON through the sim's own serde types; the digest is a pinned hash of its
//! canonical bytes.

#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::Ticks;
use abhelm_sim::action::Action;
use abhelm_sim::sim::{Command, Sim, StopCondition};
use abhelm_sim::snapshot::{SAVE_VERSION, Snapshot, SnapshotError, digest};
use abhelm_sim::traits::TraitRegistry;

/// The controlled character waiting once, and two actors repeating waits of different
/// lengths, so batches fall on and between the 1000-tick boundary.
fn busy_sim() -> Sim {
    let mut sim = Sim::new(42);
    sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(7)),
        &TraitRegistry::default(),
    )
    .unwrap();
    sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(13)),
        &TraitRegistry::default(),
    )
    .unwrap();
    sim
}

fn advance(sim: &mut Sim, commands: Vec<Command>, span: u64) {
    sim.advance(commands, StopCondition::TicksElapsed(Ticks(span)))
        .unwrap();
}

fn first_command() -> Vec<Command> {
    vec![Command::Act(Action::Wait(Ticks(250)))]
}

/// Snapshot → JSON → snapshot → sim: the round trip a save and load make.
fn saved_and_loaded(sim: &Sim) -> Sim {
    let json = sim.snapshot().unwrap().to_json().unwrap();
    Sim::from_snapshot(Snapshot::from_json(&json).unwrap()).unwrap()
}

#[test]
fn a_run_restored_from_a_snapshot_ends_with_the_digest_of_a_straight_run() {
    let mut halted = busy_sim();
    advance(&mut halted, first_command(), 1000);
    let mut restored = saved_and_loaded(&halted);
    advance(&mut restored, Vec::new(), 1000);

    let mut straight = busy_sim();
    advance(&mut straight, first_command(), 2000);

    let restored = digest(&restored.snapshot().unwrap()).unwrap();
    let straight = digest(&straight.snapshot().unwrap()).unwrap();
    assert_eq!(restored, straight);
}

#[test]
fn a_snapshot_of_another_save_version_is_refused_naming_both_versions() {
    let mut snapshot = busy_sim().snapshot().unwrap();
    let newer = SAVE_VERSION.checked_add(1).unwrap();
    snapshot.save_version = newer;

    let Err(refusal) = Sim::from_snapshot(snapshot) else {
        panic!("a snapshot of save version {newer} was loaded");
    };
    assert!(
        matches!(refusal, SnapshotError::SaveVersion { expected, found }
            if expected == SAVE_VERSION && found == newer),
        "{refusal:?}"
    );
    let message = refusal.to_string();
    assert!(message.contains(&SAVE_VERSION.to_string()), "{message}");
    assert!(message.contains(&newer.to_string()), "{message}");
}

#[test]
fn the_same_state_digests_equal_and_a_one_field_change_differs() {
    let mut sim = busy_sim();
    advance(&mut sim, first_command(), 100);
    let snapshot = sim.snapshot().unwrap();
    assert_eq!(digest(&snapshot).unwrap(), digest(&snapshot).unwrap());
    assert_eq!(
        digest(&snapshot).unwrap(),
        digest(&sim.snapshot().unwrap()).unwrap()
    );

    let mut changed = snapshot.clone();
    changed.seed = changed.seed.checked_add(1).unwrap();
    assert_ne!(digest(&snapshot).unwrap(), digest(&changed).unwrap());
}

/// Pinned: a change to the snapshot format or the hash changes this, and with it every golden
/// run. Change it only with the format change that caused it.
/// Last changed by spec 0341 step 1: `save_version` 6, the `underway` and `walking_pace` kinds.
const NEW_SIM_DIGEST: u64 = 1_625_754_695_740_934_705;

#[test]
fn a_known_small_state_digests_to_the_pinned_constant() {
    let snapshot = Sim::new(7).snapshot().unwrap();
    assert_eq!(digest(&snapshot).unwrap(), NEW_SIM_DIGEST);
}

#[test]
fn a_snapshot_queuing_an_actor_before_its_clock_is_refused() {
    let mut sim = busy_sim();
    advance(&mut sim, first_command(), 100);
    let mut snapshot = sim.snapshot().unwrap();
    snapshot.scheduler_queue[0].tick = snapshot.tick.checked_sub(1).unwrap();

    let refused = Sim::from_snapshot(snapshot);
    assert!(
        matches!(
            refused,
            Err(SnapshotError::QueuedBeforeTick {
                queued: 99,
                tick: 100
            })
        ),
        "{:?}",
        refused.err()
    );
}

/// A snapshot of a busy sim after `busy`'s change, loaded: the refusal it gives.
fn refusal_after(change: impl FnOnce(&mut Snapshot)) -> SnapshotError {
    let mut sim = busy_sim();
    advance(&mut sim, first_command(), 100);
    let mut snapshot = sim.snapshot().unwrap();
    change(&mut snapshot);
    Sim::from_snapshot(snapshot).err().unwrap()
}

#[test]
fn a_snapshot_that_cannot_be_restored_is_refused_saying_why() {
    let refusals = [
        (
            refusal_after(|snapshot| snapshot.controlled = 0),
            "not an entity id",
        ),
        (
            refusal_after(|snapshot| {
                let first = snapshot.entities[0];
                snapshot.entities.push(first);
            }),
            "already has the index",
        ),
        (
            refusal_after(|snapshot| {
                let actions = snapshot.components.remove("repeat_action").unwrap();
                snapshot.components.insert("mana".to_owned(), actions);
            }),
            "no component kind \"mana\"",
        ),
        (
            refusal_after(|snapshot| {
                let actions = snapshot.components.get_mut("repeat_action").unwrap();
                actions[0].value = serde_json::json!({ "fly": {} });
            }),
            "doesn't decode",
        ),
        (
            refusal_after(|snapshot| snapshot.event_log.reverse()),
            "the event log has",
        ),
        (
            refusal_after(|snapshot| snapshot.scheduler_queue[0].tick = 0),
            "before the clock",
        ),
    ];
    for (refusal, expected) in refusals {
        let message = refusal.to_string();
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn text_that_is_not_a_snapshot_is_refused() {
    let refusal = Snapshot::from_json("{}").unwrap_err();
    assert!(matches!(refusal, SnapshotError::Json(_)), "{refusal:?}");
    assert!(refusal.to_string().contains("missing field"), "{refusal}");
}
