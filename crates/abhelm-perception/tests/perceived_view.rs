//! Spec 0137 step 8: percepts in the perceived view (Decision 0137-3). The port's
//! `PerceivedView` holds the tiles in sight and one percept per thing the controlled
//! character perceives, named by a percept id that is kept while the percept stays the
//! same and is never an entity id.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};

use abhelm_api::{self as api, Command, PerceivedView, Port, StopCondition};
use abhelm_perception::recognise::{Subject, Subjects};
use abhelm_perception::sim_port::{Perception, SimPort};
use abhelm_quantities::{Length, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::body::{Body, Part, PartId, PartKindId};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, SubjectId};
use abhelm_sim::sim::Sim;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::{CheckedTrait, Sense, TraitId, TraitLevel, TraitRegistry};

const SIGHT_RANGE: Length = Length(10.0);
const CHARACTER_AT: TilePosition = TilePosition { x: 0, y: 0 };
const WOLF_AT: TilePosition = TilePosition { x: 2, y: 0 };
const GIANT_RAT_AT: TilePosition = TilePosition { x: 4, y: 0 };
const SNAKE_AT: TilePosition = TilePosition { x: 6, y: 0 };
const OUT_OF_SIGHT: TilePosition = TilePosition { x: 12, y: 0 };

/// `furred`, `whiskered` and `scaled` show to sight; `fears_fire` to no sense.
fn registry() -> TraitRegistry {
    let checked = |revealed_by: &[Sense]| CheckedTrait {
        description: String::new(),
        confers: BTreeMap::new(),
        revealed_by: revealed_by.iter().copied().collect(),
    };
    TraitRegistry::new(BTreeMap::from([
        (TraitId::from("furred"), checked(&[Sense::Sight])),
        (TraitId::from("whiskered"), checked(&[Sense::Sight])),
        (TraitId::from("scaled"), checked(&[Sense::Sight])),
        (TraitId::from("fears_fire"), checked(&[])),
    ]))
}

/// Four legs, a head and a tail that sight reveals, at `size` metres.
fn four_legged(size: f64) -> Body {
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

/// A snake whose parts nothing reveals at this distance, so only its scales show.
fn snake_body() -> Body {
    Body {
        parts: BTreeMap::new(),
        size: Some(Length(2.0)),
    }
}

fn traits(ids: &[&str]) -> BTreeMap<TraitId, TraitLevel> {
    ids.iter()
        .map(|id| (TraitId::from(*id), TraitLevel(1)))
        .collect()
}

fn subjects() -> Subjects {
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
        (
            SubjectId::from("reptile"),
            Subject::Classification {
                traits: BTreeSet::from([TraitId::from("scaled")]),
                parts: BTreeMap::new(),
            },
        ),
    ])
}

fn knowledge() -> Knowledge {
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
        fact("reptile", Aspect::Recognition, Evidence::Heard),
    ])
}

/// What each creature is in truth: its listed traits, its body and its tile.
fn creatures() -> Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)> {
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
fn world(creatures: Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)>) -> SimPort {
    world_of_rows(1, creatures)
}

/// As [`world`], on `rows` rows of grass.
fn world_of_rows(
    rows: usize,
    creatures: Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)>,
) -> SimPort {
    let row = vec![GroundId::from("grass"); 13];
    let map = DetailMap::from_rows(vec![row; rows], Length(1.0)).expect("a map");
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
        sight_range: SIGHT_RANGE,
    };
    SimPort::new(sim, perception)
}

fn look(port: &mut SimPort) -> PerceivedView {
    port.advance(vec![Command::Wait(Ticks(10))], StopCondition::NeedsDecision)
        .expect("advances")
        .perceived
}

fn on(view: &PerceivedView, at: TilePosition) -> Option<&api::Percept> {
    let at = api::TilePosition { x: at.x, y: at.y };
    view.percepts.iter().find(|percept| percept.at == at)
}

#[test]
fn three_creatures_in_sight_are_three_percepts_with_the_tiles_in_sight() {
    let mut port = world(creatures());

    let view = look(&mut port);

    assert_eq!(view.tiles.len(), 11, "x from 0 to 10 are within 10 m");
    assert!(
        view.tiles
            .iter()
            .all(|tile| tile.ground == api::GroundId::from("grass"))
    );
    assert_eq!(view.percepts.len(), 3);
    let wolf = on(&view, WOLF_AT).expect("the wolf is perceived");
    assert_eq!(wolf.tier, api::IdentificationTier::Kind);
    assert_eq!(wolf.subject, Some(api::SubjectId::from("grey_wolf")));
    assert_eq!(wolf.likeness, None);
    assert_eq!(
        wolf.facts
            .get(&api::Aspect::Trait(api::TraitId::from("fears_fire"))),
        Some(&api::TrustMark::Confirmed)
    );
    let rat = on(&view, GIANT_RAT_AT).expect("the giant rat is perceived");
    assert_eq!(rat.subject, Some(api::SubjectId::from("rat")));
    let differing = &rat.likeness.as_ref().expect("a likeness").differing;
    assert_eq!(differing, &BTreeSet::from([api::PerceivedElement::Size]));
    let snake = on(&view, SNAKE_AT).expect("the snake is perceived");
    assert_eq!(snake.tier, api::IdentificationTier::Category);
    assert_eq!(snake.subject, Some(api::SubjectId::from("reptile")));
}

#[test]
fn nothing_moved_keeps_every_percept_id() {
    let mut port = world(creatures());

    let first = look(&mut port);
    let second = look(&mut port);

    assert_eq!(first, second);
}

#[test]
fn a_creature_that_leaves_sight_and_returns_gets_a_new_id() {
    let mut port = world(creatures());
    let wolf = *port
        .sim()
        .within(WOLF_AT, Length(0.0))
        .first()
        .expect("the wolf");
    let before = on(&look(&mut port), WOLF_AT).expect("seen").id;

    port.sim_mut()
        .place(wolf, OUT_OF_SIGHT)
        .expect("on the map");
    let away = look(&mut port);
    port.sim_mut().place(wolf, WOLF_AT).expect("on the map");
    let back = on(&look(&mut port), WOLF_AT).expect("seen again").id;

    assert!(on(&away, WOLF_AT).is_none());
    assert_ne!(before, back);
}

#[test]
fn no_unheld_subject_key_is_reachable_from_the_view() {
    let mut port = world(creatures());

    let view = look(&mut port);

    // No `EntityId` can be: `abhelm-api` depends on no truth crate (arch-check).
    let held: BTreeSet<api::SubjectId> = ["grey_wolf", "rat", "reptile"]
        .into_iter()
        .map(api::SubjectId::from)
        .collect();
    for percept in &view.percepts {
        let named = percept.subject.iter().chain(
            percept
                .size_comparison
                .iter()
                .map(|comparison| &comparison.nearest),
        );
        for subject in named {
            assert!(held.contains(subject), "{subject:?} is not held");
        }
    }
}

#[test]
fn the_view_is_the_same_whatever_the_spawn_order() {
    let mut forward = world(creatures());
    let mut reversed = world(creatures().into_iter().rev().collect());

    assert_eq!(look(&mut forward), look(&mut reversed));
}

#[test]
fn the_view_holds_the_tile_the_character_is_on() {
    let view = look(&mut world(creatures()));
    assert_eq!(
        view.character_at,
        Some(api::TilePosition {
            x: CHARACTER_AT.x,
            y: CHARACTER_AT.y
        })
    );
}

/// The wolf, rat and snake on three rows, the column order opposite to the row order.
fn on_three_rows() -> Vec<(BTreeMap<TraitId, TraitLevel>, Body, TilePosition)> {
    let [wolf, rat, snake] = <[_; 3]>::try_from(creatures()).expect("three creatures");
    let at = |x, y| TilePosition { x, y };
    vec![
        (wolf.0, wolf.1, at(6, 0)),
        (rat.0, rat.1, at(2, 1)),
        (snake.0, snake.1, at(4, 2)),
    ]
}

#[test]
fn percepts_are_minted_and_listed_in_reading_order() {
    let mut forward = world_of_rows(3, on_three_rows());
    let mut reversed = world_of_rows(3, on_three_rows().into_iter().rev().collect());

    let view = look(&mut forward);

    let rows: Vec<u32> = view.percepts.iter().map(|percept| percept.at.y).collect();
    assert_eq!(rows, vec![0, 1, 2], "row first, not column");
    let ids: Vec<u64> = view.percepts.iter().map(|percept| percept.id.0).collect();
    assert_eq!(ids, vec![0, 1, 2], "minted in reading order");
    assert_eq!(view, look(&mut reversed));
}
