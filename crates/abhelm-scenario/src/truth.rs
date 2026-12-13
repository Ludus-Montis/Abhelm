//! The truth sidecar (spec 0275 step 4, Decision 0275-3): a scenario replayed to each
//! capture moment, and each percept the character perceives there written beside what it
//! is in truth: its kind, traits, parts, size and what sight reveals. Built only with the
//! `showcase-truth` feature, for review and debugging; it never reaches a frontend.

use abhelm_api::{Command, IdentificationTier, Percept, Port, StopCondition, Tick};
use abhelm_content::{CheckedContent, CreatureId};
use abhelm_perception::sim_port::SimPort;
use abhelm_perception::truth::Truth;
use abhelm_sim::event_log::WorldEvent;
use abhelm_sim::mind::Aspect;
use abhelm_sim::sim::EntityId;
use serde_json::{Map, Value, json};

use crate::perception::perception;
use crate::run_record::build;
use crate::scenario::{Scenario, ScenarioError};

/// What each percept of `scenario` is in truth at each of `moments` (a capture moment's
/// name and its tick), as `{"moments": {<name>: {"tick", "percepts"}}}`. Each percept lists
/// its tile and what it is believed to be beside its `truth`, by tile then content, so
/// spawn order changes nothing. Bounded by the moments times the percepts in sight.
///
/// # Errors
/// The first [`ScenarioError`]: a bad script, an unknown creature, a refused spawn or
/// advance.
pub fn truth(
    scenario: &Scenario,
    content: &CheckedContent,
    moments: &[(String, Tick)],
) -> Result<Value, ScenarioError> {
    let script = scenario.command_script()?;
    let sim = build(scenario, content)?;
    let kinds = spawned_kinds(scenario, &sim);
    let mut port = SimPort::new(sim, perception(scenario, content));
    let mut stops: Vec<&(String, Tick)> = moments.iter().collect();
    stops.sort_by_key(|(_, tick)| *tick);
    let (mut entries, mut pending) = (script.entries.iter().peekable(), Vec::<Command>::new());
    let mut written = Map::new();
    for (moment, tick) in stops {
        // As the glyph capture gives them: a command before the moment is given from its
        // own tick, and one at the moment from the moment on, so both see the same world.
        // Keep this in step with `capture` in `frontends/abhelm-glyph/src/capture.rs`.
        while let Some((command_tick, command)) = entries.next_if(|(at, _)| at < tick) {
            advance(&mut port, &mut pending, *command_tick)?;
            pending.push(*command);
        }
        let advanced = advance(&mut port, &mut pending, *tick)?;
        while let Some((_, command)) = entries.next_if(|(at, _)| at == tick) {
            pending.push(*command);
        }
        let percepts = percepts(&port, &advanced.perceived.percepts, &kinds);
        written.insert(
            moment.clone(),
            json!({ "tick": tick.0, "percepts": percepts }),
        );
    }
    Ok(json!({ "moments": written }))
}

/// Advances to `tick`, giving the pending commands.
fn advance(
    port: &mut SimPort,
    pending: &mut Vec<Command>,
    tick: Tick,
) -> Result<abhelm_api::Advance, ScenarioError> {
    port.advance(std::mem::take(pending), StopCondition::UntilTick(tick))
        .map_err(ScenarioError::Advance)
}

/// Each actor's entity with its creature: setup logs one `Spawned` per actor, in the
/// scenario's order.
fn spawned_kinds(scenario: &Scenario, sim: &abhelm_sim::sim::Sim) -> Vec<(EntityId, CreatureId)> {
    let spawned = sim
        .event_log()
        .read(..)
        .iter()
        .filter_map(|logged| match logged.event {
            WorldEvent::Spawned { entity, .. } => Some(entity),
            _ => None,
        })
        .collect::<Vec<_>>();
    let creatures = scenario.actors.iter().map(|actor| actor.creature.clone());
    spawned.into_iter().zip(creatures).collect()
}

/// Each percept beside its truth, by tile, then by what is written of it.
fn percepts(port: &SimPort, percepts: &[Percept], kinds: &[(EntityId, CreatureId)]) -> Vec<Value> {
    let mut written: Vec<((u32, u32), String, Value)> = percepts
        .iter()
        .map(|percept| {
            let truth = port
                .truth_of(percept.id)
                .map_or(Value::Null, |truth| truth_json(&truth, kinds));
            let value = json!({
                "at": { "x": percept.at.x, "y": percept.at.y },
                "tier": tier_name(percept.recognised.tier),
                "subject": percept.recognised.subject.as_ref().map(|subject| subject.0.as_str()),
                "truth": truth,
            });
            ((percept.at.y, percept.at.x), value.to_string(), value)
        })
        .collect();
    written.sort_by(|(left, left_text, _), (right, right_text, _)| {
        left.cmp(right).then_with(|| left_text.cmp(right_text))
    });
    written.into_iter().map(|(_, _, value)| value).collect()
}

fn truth_json(truth: &Truth, kinds: &[(EntityId, CreatureId)]) -> Value {
    let kind = kinds
        .iter()
        .find(|(entity, _)| *entity == truth.entity)
        .map(|(_, creature)| creature.0.as_str());
    let parts: Map<String, Value> = truth
        .parts
        .iter()
        .map(|(kind, count)| (kind.0.clone(), json!(count)))
        .collect();
    json!({
        "kind": kind,
        "size": truth.size.map(|size| size.0),
        "traits": truth.traits.iter().map(|id| id.0.as_str()).collect::<Vec<_>>(),
        "parts": parts,
        "seen": truth.seen.iter().filter_map(aspect_key).collect::<Vec<_>>(),
    })
}

/// `trait:<key>` or `part:<key>`, as the recorded view names a fact.
fn aspect_key(aspect: &Aspect) -> Option<String> {
    match aspect {
        Aspect::Trait(id) => Some(format!("trait:{}", id.0)),
        Aspect::Part(kind) => Some(format!("part:{}", kind.0)),
        Aspect::Recognition => None,
    }
}

fn tier_name(tier: IdentificationTier) -> &'static str {
    match tier {
        IdentificationTier::Unknown => "unknown",
        IdentificationTier::Category => "category",
        IdentificationTier::Kind => "kind",
    }
}
