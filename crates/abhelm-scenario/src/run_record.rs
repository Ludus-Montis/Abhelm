//! Running a scenario behind the port, and what the run leaves: the [`RunRecord`].

use abhelm_api::Port;
use abhelm_perception::sim_port::SimPort;
use abhelm_quantities::Tick;
use abhelm_sim::action::Action;
use abhelm_sim::event_log::WorldEvent;
use abhelm_sim::sim::Sim;
use abhelm_sim::snapshot::{Snapshot, digest};

use crate::scenario::{Scenario, ScenarioError, ticks};

/// What a scenario run leaves: its end snapshot (the event log included), the snapshot's
/// digest, and each actor's resolutions.
#[derive(Clone, PartialEq, Debug)]
pub struct RunRecord {
    /// The whole state the run ended in.
    pub snapshot: Snapshot,
    /// The pinned hash of `snapshot`, compared for determinism.
    pub digest: u64,
    /// For each scenario actor, in the scenario's order, the ticks its actions resolved on.
    /// Entity ids depend on creation order; these don't.
    pub resolutions_by_actor: Vec<Vec<Tick>>,
}

/// Runs `scenario` to its last tick: builds the sim with its actors, puts it behind the
/// port, and runs the script through `dyn Port`, as a frontend would.
///
/// # Errors
/// The first [`ScenarioError`]: a bad duration, a refused advance, or a failed snapshot.
pub fn run(scenario: &Scenario) -> Result<RunRecord, ScenarioError> {
    let script = scenario.command_script()?;
    let mut sim = Sim::new(scenario.seed);
    let mut actors = Vec::with_capacity(scenario.actors.len());
    for actor in &scenario.actors {
        let repeat = Action::Wait(ticks(actor.wait)?);
        actors.push(sim.spawn_actor(repeat).map_err(ScenarioError::Spawn)?);
    }
    let mut port = SimPort::new(sim);
    script
        .run(&mut port as &mut dyn Port, Tick(scenario.last_tick))
        .map_err(ScenarioError::Advance)?;
    let sim = port.sim();
    let mut resolutions_by_actor = vec![Vec::new(); actors.len()];
    for logged in sim.event_log().read(..) {
        if let WorldEvent::ActionResolved { actor } = logged.event
            && let Some(index) = actors.iter().position(|spawned| *spawned == actor)
            && let Some(resolutions) = resolutions_by_actor.get_mut(index)
        {
            resolutions.push(logged.tick);
        }
    }
    let snapshot = sim.snapshot().map_err(ScenarioError::Snapshot)?;
    let digest = digest(&snapshot).map_err(ScenarioError::Snapshot)?;
    Ok(RunRecord {
        snapshot,
        digest,
        resolutions_by_actor,
    })
}
