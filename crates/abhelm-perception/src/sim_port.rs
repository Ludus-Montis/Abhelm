//! The adapter from the port to the sim (Decision 0039-1): [`SimPort`] implements
//! [`abhelm_api::Port`] by mapping port commands to sim commands and the sim's result to
//! what the controlled character perceives. When an advance returns, perception runs its
//! stages (sense → recognise → present) once, never per tick.

use std::collections::BTreeMap;

use abhelm_api as port;
use abhelm_quantities::Length;
use abhelm_sim::action::Action;
use abhelm_sim::mind::Knowledge;
use abhelm_sim::sim::{self, Sim};
use abhelm_sim::space::{DetailMap, Direction, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;

use crate::present::{self, PerceptIds};
use crate::recognise::{self, Grounds, RecognisedGround, Subjects};
use crate::sense;

/// What perception needs beyond the sim: the launcher builds it from content and the
/// scenario.
#[derive(Debug, Clone, Default)]
pub struct Perception {
    /// Which senses reveal each trait.
    pub registry: TraitRegistry,
    /// Every subject a character could hold, as content describes it.
    pub subjects: Subjects,
    /// Each ground's traits (Decision 0341-4).
    pub grounds: Grounds,
    /// How far the controlled character sees.
    pub sight_range: Length,
}

/// A [`Sim`] behind the port. Whoever starts a frontend builds one and hands it over as a
/// `dyn Port`; the frontend never names the sim.
pub struct SimPort {
    sim: Sim,
    perception: Perception,
    /// Belief-side: which percept id names what (Decision 0137-3).
    percept_ids: PerceptIds,
    /// The entity each percept of the last view is: a slay's target resolves through it
    /// (Decision 0341-5), and the truth sidecar reads it (Decision 0275-3). Never crosses
    /// the port.
    perceived_entities: Vec<(port::PerceptId, sim::EntityId)>,
}

impl SimPort {
    /// Puts `sim` behind the port, perceived through `perception`.
    pub fn new(sim: Sim, perception: Perception) -> Self {
        Self {
            sim,
            perception,
            percept_ids: PerceptIds::default(),
            perceived_entities: Vec::new(),
        }
    }

    /// The sim behind the port (truth): for perception and tests, never for a frontend.
    pub fn sim(&self) -> &Sim {
        &self.sim
    }

    /// The sim behind the port, to change truth between advances: for launchers and tests,
    /// never for a frontend (a frontend holds a `dyn Port`).
    pub fn sim_mut(&mut self) -> &mut Sim {
        &mut self.sim
    }

    /// What the percept `id` of the last view is in truth: for the truth sidecar only
    /// (Decision 0275-3), never for a frontend. None for an id not in the last view.
    #[cfg(feature = "showcase-truth")]
    pub fn truth_of(&self, id: port::PerceptId) -> Option<crate::truth::Truth> {
        let (_, entity) = self
            .perceived_entities
            .iter()
            .find(|(named, _)| *named == id)?;
        Some(crate::truth::of(
            &self.sim,
            *entity,
            &self.perception.registry,
        ))
    }

    /// What the controlled character perceives now: sensed, recognised against what it
    /// holds, and presented with its percepts named.
    fn perceived_view(&mut self) -> port::PerceivedView {
        let (registry, subjects) = (&self.perception.registry, &self.perception.subjects);
        let range = self.perception.sight_range;
        let (sensed, entities) = sense::by_sight_with_entities(&self.sim, registry, range);
        // No controlled character holds nothing (`StopReason::NoControlledCharacter`).
        let knowledge = self
            .sim
            .knowledge(self.sim.controlled())
            .unwrap_or_default();
        let own = sensed
            .own
            .iter()
            .map(|thing| (thing, true, self.sim.controlled()));
        let others = sensed
            .things
            .iter()
            .zip(entities)
            .map(|(thing, entity)| (thing, false, entity));
        let recognised = own.chain(others).map(|(thing, is_self, entity)| {
            let recognised = recognise::recognise(thing, &knowledge, subjects, registry);
            (thing, recognised, is_self, entity)
        });
        let map = self.sim.detail_map();
        let grounds = recognised_grounds(map, &sensed.tiles, &self.perception, &knowledge);
        let (view, perceived_entities) = present::view(
            map,
            sensed.from,
            &sensed.tiles,
            &grounds,
            recognised,
            &mut self.percept_ids,
        );
        self.perceived_entities = perceived_entities;
        view
    }

    /// `command` as the sim's own. A slay's target resolves here, inside the adapter, to the
    /// entity its percept of the last view is (Decision 0341-5); a ground, or a percept not
    /// in the last view, names nothing, and the slay spends its time all the same.
    fn to_sim_command(&self, command: port::Command) -> sim::Command {
        let action = match command {
            port::Command::Wait(span) => Action::Wait(span),
            port::Command::Move(direction) => Action::Step(to_sim_direction(direction)),
            port::Command::Slay(port::Target::Percept(id)) => Action::Slay(
                self.perceived_entities
                    .iter()
                    .find(|(named, _)| *named == id)
                    .map(|(_, entity)| *entity),
            ),
            port::Command::Slay(port::Target::Ground(_)) => Action::Slay(None),
        };
        sim::Command::Act(action)
    }
}

impl port::Port for SimPort {
    fn advance(
        &mut self,
        commands: Vec<port::Command>,
        until: port::StopCondition,
    ) -> Result<port::Advance, port::AdvanceError> {
        let commands = commands
            .into_iter()
            .map(|command| self.to_sim_command(command))
            .collect();
        let advance = self
            .sim
            .advance(commands, to_sim_stop_condition(until))
            .map_err(to_port_error)?;
        Ok(port::Advance {
            reason: to_port_stop_reason(advance.reason),
            tick: advance.tick,
            perceived: self.perceived_view(),
        })
    }
}

/// Each distinct ground on `tiles`, recognised once against what the character holds
/// (Decision 0341-4).
fn recognised_grounds(
    map: &DetailMap,
    tiles: &[TilePosition],
    perception: &Perception,
    knowledge: &Knowledge,
) -> BTreeMap<GroundId, RecognisedGround> {
    let in_sight = tiles.iter().filter_map(|at| map.ground(*at));
    recognise::grounds_in_sight(in_sight, |ground| {
        let traits = perception.grounds.get(ground).cloned().unwrap_or_default();
        recognise::recognise_ground(
            &traits,
            knowledge,
            &perception.subjects,
            &perception.registry,
        )
    })
}

fn to_sim_direction(direction: port::Direction) -> Direction {
    match direction {
        port::Direction::North => Direction::North,
        port::Direction::NorthEast => Direction::NorthEast,
        port::Direction::East => Direction::East,
        port::Direction::SouthEast => Direction::SouthEast,
        port::Direction::South => Direction::South,
        port::Direction::SouthWest => Direction::SouthWest,
        port::Direction::West => Direction::West,
        port::Direction::NorthWest => Direction::NorthWest,
    }
}

fn to_sim_stop_condition(until: port::StopCondition) -> sim::StopCondition {
    match until {
        port::StopCondition::NeedsDecision => sim::StopCondition::NeedsDecision,
        port::StopCondition::TicksElapsed(span) => sim::StopCondition::TicksElapsed(span),
        port::StopCondition::UntilTick(tick) => sim::StopCondition::UntilTick(tick),
    }
}

fn to_port_stop_reason(reason: sim::StopReason) -> port::StopReason {
    match reason {
        sim::StopReason::NeedsDecision => port::StopReason::NeedsDecision,
        sim::StopReason::TicksElapsed => port::StopReason::TicksElapsed,
        sim::StopReason::TickReached => port::StopReason::TickReached,
        sim::StopReason::NoControlledCharacter => port::StopReason::NoControlledCharacter,
        sim::StopReason::ControlledCharacterDead => port::StopReason::ControlledCharacterDead,
    }
}

fn to_port_error(error: sim::AdvanceError) -> port::AdvanceError {
    match error {
        sim::AdvanceError::NotAwaitingDecision => port::AdvanceError::NotAwaitingDecision,
        sim::AdvanceError::CannotWalk => port::AdvanceError::CannotWalk,
        sim::AdvanceError::TickOverflow(_) => port::AdvanceError::PastLastTick,
        sim::AdvanceError::TickBeforeLast(_) => port::AdvanceError::SimFault,
    }
}
