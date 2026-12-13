//! The held row of grass, its three creatures and the port over them (specs 0137 step 8 and
//! 0297 step 2), shared by `perceived_view` and `description`.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};

use abhelm_api::{self as api, Command, PerceivedView, Port, StopCondition};
use abhelm_perception::recognise::{Grounds, Subject, Subjects};
use abhelm_perception::sim_port::{Perception, SimPort};
use abhelm_quantities::{Length, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::body::{Body, Part, PartId, PartKindId};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, SubjectId};
use abhelm_sim::sim::Sim;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::{CheckedTrait, Sense, TraitId, TraitLevel, TraitRegistry};

pub const SIGHT_RANGE: Length = Length(10.0);
pub const CHARACTER_AT: TilePosition = TilePosition { x: 0, y: 0 };
pub const WOLF_AT: TilePosition = TilePosition { x: 2, y: 0 };
pub const GIANT_RAT_AT: TilePosition = TilePosition { x: 4, y: 0 };
pub const SNAKE_AT: TilePosition = TilePosition { x: 6, y: 0 };

/// `furred`, `whiskered` and `scaled` show to sight; `fears_fire` to no sense.
pub fn registry() -> TraitRegistry {
    let checked = |revealed_by: &[Sense]| CheckedTrait {
        description: String::new(),
        confers: BTreeMap::new(),
        revealed_by: revealed_by.iter().copied().collect(),
    };
    TraitRegistry::new(BTreeMap::from([
        (TraitId::from("furred"), checked(&[Sense::Sight])),
        (TraitId::from("whiskered"), checked(&[Sense::Sight])),
        (TraitId::from("scaled"), checked(&[Sense::Sight])),
        (TraitId::from("glowing"), checked(&[Sense::Sight])),
        (TraitId::from("fears_fire"), checked(&[])),
    ]))
}

/// Four legs, a head and a tail that sight reveals, at `size` metres.
pub fn four_legged(size: f64) -> Body {
    let parts = [
        ("front_left_leg", "leg"),
        ("front_right_leg", "leg"),
        ("hind_left_leg", "leg"),
        ("hind_right_leg", "leg"),
        ("head", "head"),
        ("tail", "tail"),
    ]
    .into_iter()
    .map(|(id, kind)| {
        let part = Part {
            kind: PartKindId::from(kind),
            inside: None,
            revealed_by: BTreeSet::from([Sense::Sight]),
        };
        (PartId::from(id), part)
    })
    .collect();
    Body {
        parts,
        size: Some(Length(size)),
    }
}

/// A size and nothing sight reveals: a kind that only gives a size to compare against.
pub fn four_legged_unseen(size: f64) -> Body {
    Body {
        parts: BTreeMap::new(),
        size: Some(Length(size)),
    }
}

/// A snake whose parts nothing reveals at this distance, so only its scales show.
pub fn snake_body() -> Body {
    Body {
        parts: BTreeMap::new(),
        size: Some(Length(2.0)),
    }
}

pub fn traits(ids: &[&str]) -> BTreeMap<TraitId, TraitLevel> {
    ids.iter()
        .map(|id| (TraitId::from(*id), TraitLevel(1)))
        .collect()
}

pub fn subjects() -> Subjects {
    let kind = |ids: &[&str], body| Subject::Kind {
        traits: ids.iter().copied().map(TraitId::from).collect(),
        body,
    };
    Subjects::from([
        (
            SubjectId::from("grey_wolf"),
            kind(&["furred", "fears_fire"], four_legged(1.1)),
        ),
        (
            SubjectId::from("rat"),
            kind(&["furred", "whiskered"], four_legged(0.3)),
        ),
        (SubjectId::from("dog"), kind(&[], four_legged_unseen(0.6))),
        (SubjectId::from("human"), kind(&[], four_legged_unseen(1.8))),
        (
            SubjectId::from("reptile"),
            Subject::Classification {
                traits: BTreeSet::from([TraitId::from("scaled")]),
                parts: BTreeMap::new(),
            },
        ),
    ])
}

pub fn knowledge() -> Knowledge {
    let fact = |subject: &str, aspect, evidence| HeldFact {
        subject: SubjectId::from(subject),
        aspect,
        evidence,
    };
    Knowledge::from_facts([
        fact("grey_wolf", Aspect::Recognition, Evidence::Seen),
        fact(
            "grey_wolf",
            Aspect::Trait(TraitId::from("fears_fire")),
            Evidence::Seen,
        ),
        fact("rat", Aspect::Recognition, Evidence::Seen),
        fact("dog", Aspect::Recognition, Evidence::Seen),
        fact("human", Aspect::Recognition, Evidence::Seen),
        fact("reptile", Aspect::Recognition, Evidence::Heard),
    ])
}

/// What each creature is in truth: its listed traits, its body and its tile.
pub fn creatures() -> Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)> {
    vec![
        (traits(&["furred", "fears_fire"]), four_legged(1.1), WOLF_AT),
        (
            traits(&["furred", "whiskered"]),
            four_legged(0.6),
            GIANT_RAT_AT,
        ),
        (traits(&["scaled"]), snake_body(), SNAKE_AT),
    ]
}

/// A row of grass 13 tiles long, the character on its west end holding `knowledge()`, and
/// `creatures` spawned in that order, behind the port.
pub fn world(creatures: Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)>) -> SimPort {
    let row = vec![GroundId::from("grass"); 13];
    let map = DetailMap::from_rows(vec![row], Length(1.0)).expect("a map");
    let mut sim = Sim::on_map(7, map);
    sim.place(sim.controlled(), CHARACTER_AT)
        .expect("on the map");
    sim.seed_knowledge(sim.controlled(), knowledge())
        .expect("a character");
    for (listed, body, at) in creatures {
        let creature = sim
            .spawn(listed, Action::Wait(Ticks(300)), &registry())
            .expect("spawns");
        sim.give_body(creature, body).expect("given");
        sim.place(creature, at).expect("on the map");
    }
    let perception = Perception {
        registry: registry(),
        subjects: subjects(),
        grounds: Grounds::new(),
        sight_range: SIGHT_RANGE,
    };
    SimPort::new(sim, perception)
}

pub fn look(port: &mut SimPort) -> PerceivedView {
    port.advance(vec![Command::Wait(Ticks(10))], StopCondition::NeedsDecision)
        .expect("advances")
        .perceived
}

pub fn on(view: &PerceivedView, at: TilePosition) -> Option<&api::Percept> {
    let at = api::TilePosition { x: at.x, y: at.y };
    view.percepts.iter().find(|percept| percept.at == at)
}
