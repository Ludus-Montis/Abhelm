//! Spec 0004 step 6: the sim entry contract (Decision 0004-5). The seed is held in the state,
//! and `advance` runs scheduler batches through gather/apply until a stop condition holds.

#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::{Tick, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::event_log::{LoggedEvent, TickBeforeLast, WorldEvent};
use abhelm_sim::sim::{AdvanceError, Command, Sim, StopCondition, StopReason};
use abhelm_sim::traits::TraitRegistry;

/// A sim with the controlled character and two actors repeating waits of different lengths.
fn two_actor_sim(seed: u64) -> Sim {
    let mut sim = Sim::new(seed);
    sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(300)),
        &TraitRegistry::default(),
    )
    .unwrap();
    sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(700)),
        &TraitRegistry::default(),
    )
    .unwrap();
    sim
}

/// Runs `script` from `sim`'s start: each command is given at its tick, then the run goes
/// on to tick 5000. Returns the whole event log.
fn run(mut sim: Sim, script: &[(Tick, Command)]) -> Vec<LoggedEvent> {
    let mut pending = Vec::new();
    for &(tick, command) in script {
        sim.advance(std::mem::take(&mut pending), StopCondition::UntilTick(tick))
            .unwrap();
        pending.push(command);
    }
    sim.advance(pending, StopCondition::UntilTick(Tick(5000)))
        .unwrap();
    sim.event_log().read(..).to_vec()
}

#[test]
fn a_replay_from_the_same_state_and_script_gives_equal_event_logs() {
    let script = [
        (Tick(0), Command::Act(Action::Wait(Ticks(250)))),
        (Tick(250), Command::Act(Action::Wait(Ticks(1000)))),
        (Tick(1250), Command::Act(Action::Wait(Ticks(50)))),
    ];

    let first = run(two_actor_sim(42), &script);
    let replay = run(two_actor_sim(42), &script);

    assert!(first.len() > 3, "the run logged its actions: {first:?}");
    assert_eq!(first, replay);
}

#[test]
fn the_seed_is_held_in_the_state() {
    assert_eq!(Sim::new(42).seed(), 42);
}

#[test]
fn needs_decision_stops_when_the_controlled_characters_action_finishes() {
    let mut sim = two_actor_sim(7);
    let controlled = sim.controlled();

    let advance = sim
        .advance(
            vec![Command::Act(Action::Wait(Ticks(1200)))],
            StopCondition::NeedsDecision,
        )
        .unwrap();

    assert_eq!(advance.reason, StopReason::NeedsDecision);
    assert_eq!(advance.tick, Tick(1200));
    assert_eq!(sim.now(), Tick(1200));
    // The 300-tick actor resolves at 1200 too: the batch is a set, so look for the entry.
    let resolved = LoggedEvent {
        tick: Tick(1200),
        event: WorldEvent::ActionResolved { actor: controlled },
    };
    assert!(sim.event_log().read(Tick(1200)..).contains(&resolved));
}

#[test]
fn needs_decision_returns_at_once_while_a_decision_is_awaited() {
    let mut sim = two_actor_sim(7);

    let advance = sim
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();

    assert_eq!(advance.reason, StopReason::NeedsDecision);
    assert_eq!(advance.tick, Tick(0));
}

#[test]
fn ticks_elapsed_stops_on_its_tick_even_when_no_actor_is_ready_then() {
    let mut sim = two_actor_sim(7);
    sim.advance(
        vec![Command::Act(Action::Wait(Ticks(2000)))],
        StopCondition::TicksElapsed(Ticks(500)),
    )
    .unwrap();
    assert_eq!(sim.now(), Tick(500));

    // Counted from where the last advance stopped, not from tick 0.
    let advance = sim
        .advance(Vec::new(), StopCondition::TicksElapsed(Ticks(500)))
        .unwrap();

    assert_eq!(advance.reason, StopReason::TicksElapsed);
    assert_eq!(advance.tick, Tick(1000));
    assert_eq!(sim.now(), Tick(1000));
}

#[test]
fn until_tick_stops_on_that_tick_and_resolves_batches_on_it() {
    let mut sim = two_actor_sim(7);

    let advance = sim
        .advance(
            vec![Command::Act(Action::Wait(Ticks(2000)))],
            StopCondition::UntilTick(Tick(600)),
        )
        .unwrap();

    assert_eq!(advance.reason, StopReason::TickReached);
    assert_eq!(advance.tick, Tick(600));
    // The 300-tick actor resolved at 300 and 600; the 700-tick one not yet.
    assert_eq!(sim.event_log().read(Tick(1)..).len(), 2);
}

#[test]
fn an_action_while_the_controlled_character_is_busy_is_refused() {
    let mut sim = two_actor_sim(7);
    let wait = Command::Act(Action::Wait(Ticks(1000)));
    sim.advance(vec![wait], StopCondition::TicksElapsed(Ticks(10)))
        .unwrap();

    let refused = sim.advance(vec![wait], StopCondition::NeedsDecision);

    assert_eq!(refused, Err(AdvanceError::NotAwaitingDecision));
    assert_eq!(sim.now(), Tick(10), "a refused advance changes nothing");
}

#[test]
fn a_tick_limit_past_the_last_tick_is_refused() {
    let mut sim = two_actor_sim(7);
    sim.advance(Vec::new(), StopCondition::UntilTick(Tick(5)))
        .unwrap();

    let refused = sim.advance(Vec::new(), StopCondition::TicksElapsed(Ticks(u64::MAX)));

    assert!(
        matches!(refused, Err(AdvanceError::TickOverflow(_))),
        "{refused:?}"
    );
}

#[test]
fn needs_decision_without_a_controlled_character_says_so_instead_of_running_on() {
    // Without the guard, the repeating actors would keep the run going forever.
    let mut sim = two_actor_sim(7);
    sim.despawn(sim.controlled()).unwrap();

    let advance = sim
        .advance(Vec::new(), StopCondition::NeedsDecision)
        .unwrap();

    assert_eq!(advance.reason, StopReason::NoControlledCharacter);
    assert_eq!(advance.tick, Tick(0));
}

#[test]
fn an_actor_whose_action_would_end_past_the_last_tick_is_not_added() {
    let mut sim = Sim::new(7);
    sim.advance(Vec::new(), StopCondition::UntilTick(Tick(1)))
        .unwrap();

    let refused = sim.spawn(
        BTreeMap::new(),
        Action::Wait(Ticks(u64::MAX)),
        &TraitRegistry::default(),
    );

    assert!(refused.is_err(), "{refused:?}");
    // Nothing was queued: only the controlled character could still need a decision.
    let advance = sim
        .advance(Vec::new(), StopCondition::TicksElapsed(Ticks(1000)))
        .unwrap();
    assert_eq!(advance.tick, Tick(1001));
    assert!(sim.event_log().read(..).is_empty());
}

#[test]
fn every_advance_error_says_what_went_wrong() {
    let mut sim = Sim::new(7);
    sim.advance(Vec::new(), StopCondition::UntilTick(Tick(1)))
        .unwrap();
    let overflow = sim
        .advance(Vec::new(), StopCondition::TicksElapsed(Ticks(u64::MAX)))
        .unwrap_err();
    let out_of_order = AdvanceError::from(TickBeforeLast {
        last: Tick(5),
        appended: Tick(3),
    });
    let messages: Vec<String> = [AdvanceError::NotAwaitingDecision, overflow, out_of_order]
        .iter()
        .map(ToString::to_string)
        .collect();

    assert!(messages.iter().all(|message| !message.is_empty()));
    assert_ne!(messages[0], messages[1]);
    assert_ne!(messages[1], messages[2]);
}
