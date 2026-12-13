//! Running a scenario behind the port, and what the run leaves: the [`RunRecord`].

use std::path::Path;

use abhelm_api::Port;
use abhelm_content::CheckedContent;
use abhelm_perception::sim_port::SimPort;
use abhelm_quantities::{Speed, Tick};
use abhelm_sim::event_log::WorldEvent;
use abhelm_sim::sim::Sim;
use abhelm_sim::snapshot::{Snapshot, digest};
use abhelm_sim::space::PlaceError;

use crate::knowledge::{KnowledgeError, seeded_knowledge};
use crate::map::check_grounds;
use crate::perception::perception;
use crate::scenario::{Scenario, ScenarioError};
use crate::spawning::resolve_actors;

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

/// Runs `scenario` to its last tick: builds the sim on its map with its actors spawned from
/// `content` and placed,
/// puts it behind the port, and runs the script through `dyn Port`, as a frontend would.
///
/// # Errors
/// The first [`ScenarioError`]: a bad duration, an unknown creature, a refused spawn or
/// advance, or a failed snapshot.
pub fn run(scenario: &Scenario, content: &CheckedContent) -> Result<RunRecord, ScenarioError> {
    let script = scenario.command_script()?;
    let sim = build(scenario, content)?;
    // The actors' entities in scenario order: setup logs one `Spawned` per actor, in order.
    let actors: Vec<_> = sim
        .event_log()
        .read(..)
        .iter()
        .filter_map(|logged| match logged.event {
            WorldEvent::Spawned { entity, .. } => Some(entity),
            _ => None,
        })
        .collect();
    let mut port = SimPort::new(sim, perception(scenario, content));
    script
        .run(&mut port as &mut dyn Port, Tick(scenario.last_tick))
        .map_err(ScenarioError::Advance)?;
    let sim = port.sim();
    // Bound: O(events × actors), once after the run, never per tick; a scenario holds a
    // handful of actors. `EntityId` has no `Ord` and `HashMap` is denied, so no keyed map.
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

/// Builds the sim with `scenario`'s actors spawned from `content` and puts it behind the
/// port, unrun: a frontend that drives the script itself (the glyph capture) starts here.
///
/// # Errors
/// An unknown creature or a refused spawn.
pub fn start(
    scenario: &Scenario,
    content: &CheckedContent,
) -> Result<Box<dyn Port>, ScenarioError> {
    let sim = build(scenario, content)?;
    Ok(Box::new(SimPort::new(sim, perception(scenario, content))))
}

/// The sim on `scenario`'s map, its actors spawned from `content` with copies of their
/// bodies and placed, in the scenario's order, and the controlled character on its tile
/// holding the scenario's knowledge. Unrun
/// and not behind the port: the launcher's own tests read its truth.
///
/// # Errors
/// An unknown ground, creature or held fact, or a refused spawn or placement.
pub fn build(scenario: &Scenario, content: &CheckedContent) -> Result<Sim, ScenarioError> {
    check_grounds(&scenario.map, content)?;
    let knowledge =
        seeded_knowledge(&scenario.knowledge, content).map_err(ScenarioError::Knowledge)?;
    let mut sim = Sim::on_map(scenario.seed, scenario.detail_map()?);
    // The controlled character exists from `on_map`, before any actor spawns.
    let controlled = sim.controlled();
    sim.place(controlled, scenario.character.position.into())
        .map_err(ScenarioError::Place)?;
    if let Some(pace) = scenario.character.walking_pace {
        sim.give_walking_pace(controlled, Speed(pace))
            .map_err(|_| ScenarioError::Place(PlaceError::NoSuchEntity(controlled)))?;
    }
    sim.seed_knowledge(controlled, knowledge)
        .map_err(|_| ScenarioError::Knowledge(KnowledgeError::NoControlledCharacter))?;
    for actor in resolve_actors(&scenario.actors, content)? {
        let spawned = sim
            .spawn(actor.listed, actor.repeat, &content.traits)
            .map_err(ScenarioError::Spawn)?;
        sim.place(spawned, actor.position)
            .map_err(ScenarioError::Place)?;
        if let Some(body) = actor.body {
            // Refused only for an entity the world doesn't hold, as a placement is: the same
            // error, though `spawned` was just added, so it can't occur.
            sim.give_body(spawned, body)
                .map_err(|_| ScenarioError::Place(PlaceError::NoSuchEntity(spawned)))?;
        }
    }
    Ok(sim)
}

impl RunRecord {
    /// Writes the record into `directory` (created if missing): `snapshot.json` (the end
    /// state), `event-log.json` and `digest.txt` (16 hex digits).
    ///
    /// # Errors
    /// [`ScenarioError::Io`] if a file can't be written, [`ScenarioError::Json`] if a value
    /// can't be serialised.
    pub fn write(&self, directory: &Path) -> Result<(), ScenarioError> {
        std::fs::create_dir_all(directory).map_err(ScenarioError::Io)?;
        let snapshot = serde_json::to_string_pretty(&self.snapshot).map_err(ScenarioError::Json)?;
        let event_log =
            serde_json::to_string_pretty(&self.snapshot.event_log).map_err(ScenarioError::Json)?;
        for (name, contents) in [
            ("snapshot.json", snapshot),
            ("event-log.json", event_log),
            ("digest.txt", self.digest_hex()),
        ] {
            std::fs::write(directory.join(name), contents + "\n").map_err(ScenarioError::Io)?;
        }
        Ok(())
    }

    /// The digest as 16 hex digits.
    pub fn digest_hex(&self) -> String {
        format!("{:016x}", self.digest)
    }
}
