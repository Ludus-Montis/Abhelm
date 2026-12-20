//! Sensing, stage 1 of perception (sense → recognise → present): what the controlled
//! character's senses take in from truth, before it is matched against what the character
//! knows. A pure function of the sim's state; its output stays inside perception and never
//! crosses the port (Decision 0137-3).
//!
//! Sight is the first sense (Decision 0137-4): every tile within the sight range, and every
//! entity on one, with its tile, its size and only the traits and parts whose content lists
//! sight among the senses that reveal them, and how its body is held and moving (Decision
//! 0341-5): never whether it is dead.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::Length;
use abhelm_sim::action::Action;
use abhelm_sim::body::{Body, PartId, PartKindId, Posture};
use abhelm_sim::sim::{EntityId, Sim};
use abhelm_sim::space::TilePosition;
use abhelm_sim::traits::{Sense, TraitId, TraitRegistry, Traits};

/// What the controlled character senses now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sensed {
    /// The tile the character senses from; none when it is on no tile.
    pub from: Option<TilePosition>,
    /// The tiles in sight range, row-major.
    pub tiles: Vec<TilePosition>,
    /// The character itself, sensed on its own tile as any body is (Decision 0341-3);
    /// none exactly when `from` is none.
    pub own: Option<SensedThing>,
    /// Each entity on those tiles but the character itself, ordered by what is sensed of
    /// it (tile, then traits, parts and size), never by id or spawn order.
    pub things: Vec<SensedThing>,
}

/// One entity as the senses reveal it: no entity id, and nothing no sense reveals.
#[derive(Debug, Clone, PartialEq)]
pub struct SensedThing {
    /// The tile it is on.
    pub at: TilePosition,
    /// How big it is, if it has a size.
    pub size: Option<Length>,
    /// The traits it holds that a sense reveals.
    pub traits: BTreeSet<TraitId>,
    /// The parts of its body that a sense reveals, by id, with their kind.
    pub parts: BTreeMap<PartId, PartKindId>,
    /// How its body is held.
    pub posture: Posture,
    /// Whether it is moving.
    pub motion: Motion,
}

/// Whether a sensed body is moving: while its action is a step (Decision 0341-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Motion {
    /// Partway through a step.
    Moving,
    /// Taking no step.
    #[default]
    Still,
}

impl Motion {
    /// How a body taking `action` (none: taking none) moves.
    pub fn of(action: Option<Action>) -> Self {
        match action {
            Some(Action::Step(_)) => Self::Moving,
            _ => Self::Still,
        }
    }
}

/// What the controlled character sees within `sight_range` of its tile; nothing if it is on
/// no tile. `registry` says which senses reveal each trait. Visits only the tiles in range.
pub fn by_sight(sim: &Sim, registry: &TraitRegistry, sight_range: Length) -> Sensed {
    let (sensed, _) = by_sight_with_entities(sim, registry, sight_range);
    sensed
}

/// [`by_sight`], with the entity each sensed thing is, in the same order. The entities stay
/// inside perception: only the truth sidecar reads them (Decision 0275-3).
pub(crate) fn by_sight_with_entities(
    sim: &Sim,
    registry: &TraitRegistry,
    sight_range: Length,
) -> (Sensed, Vec<EntityId>) {
    let character = sim.controlled();
    let Some(from) = sim.position(character) else {
        return (Sensed::default(), Vec::new());
    };
    let tiles = sim.tiles_within(from, sight_range);
    let mut things: Vec<(SensedThing, EntityId)> = tiles
        .iter()
        .flat_map(|at| {
            sim.within(*at, Length(0.0))
                .into_iter()
                .map(move |entity| (*at, entity))
        })
        .filter(|(_, entity)| *entity != character)
        .map(|(at, entity)| (sensed_thing(sim, at, entity, registry), entity))
        .collect();
    things.sort_by(|(left, _), (right, _)| by_content(left, right));
    let (things, entities) = things.into_iter().unzip();
    let own = Some(sensed_thing(sim, from, character, registry));
    let sensed = Sensed {
        from: Some(from),
        tiles,
        own,
        things,
    };
    (sensed, entities)
}

/// What sight reveals of `entity` on `at`: its body, its traits, its posture and motion.
fn sensed_thing(
    sim: &Sim,
    at: TilePosition,
    entity: EntityId,
    registry: &TraitRegistry,
) -> SensedThing {
    let body = sim.body(entity).unwrap_or_default();
    SensedThing {
        at,
        size: body.size,
        traits: sim
            .traits(entity)
            .map(|held: Traits| seen_traits(held.expanded.keys(), registry))
            .unwrap_or_default(),
        parts: seen_parts(body),
        posture: sim.posture(entity),
        motion: Motion::of(sim.action_underway(entity)),
    }
}

/// The traits among `held` whose registered senses include sight.
pub(crate) fn seen_traits<'a>(
    held: impl Iterator<Item = &'a TraitId>,
    registry: &TraitRegistry,
) -> BTreeSet<TraitId> {
    held.filter(|id| {
        registry
            .get(id)
            .is_some_and(|checked| checked.revealed_by.contains(&Sense::Sight))
    })
    .cloned()
    .collect()
}

/// The parts of `body` whose senses include sight, with their kind.
pub(crate) fn seen_parts(body: Body) -> BTreeMap<PartId, PartKindId> {
    body.parts
        .into_iter()
        .filter(|(_, part)| part.revealed_by.contains(&Sense::Sight))
        .map(|(id, part)| (id, part.kind))
        .collect()
}

/// The canonical order of sensed things: by what is sensed of them alone, so two worlds that
/// differ only in spawn order sense the same list.
fn by_content(left: &SensedThing, right: &SensedThing) -> Ordering {
    let size = |thing: &SensedThing| thing.size.map(|size| size.0);
    left.at
        .cmp(&right.at)
        .then_with(|| left.traits.cmp(&right.traits))
        .then_with(|| left.parts.cmp(&right.parts))
        .then_with(|| match (size(left), size(right)) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            (left, right) => left.is_some().cmp(&right.is_some()),
        })
}
