//! Spec 0137 step 6b: sensing by sight in range (Decision 0137-4). The controlled character
//! senses every entity within its sight range, and of each only its tile, its size and the
//! traits and parts that sight reveals.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use abhelm_perception::sense::{self, SensedThing};
use abhelm_quantities::{Length, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::body::{Body, Part, PartId, PartKindId};
use abhelm_sim::sim::Sim;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::{CheckedTrait, Sense, TraitId, TraitLevel, TraitRegistry};

const SIGHT_RANGE: Length = Length(10.0);
const CHARACTER_AT: TilePosition = TilePosition { x: 0, y: 0 };
const WOLF_AT: TilePosition = TilePosition { x: 4, y: 0 };
const FAR_AT: TilePosition = TilePosition { x: 12, y: 0 };

/// `furred` shows to sight; `fears_fire` to no sense.
fn registry() -> TraitRegistry {
    let checked = |revealed_by: &[Sense]| CheckedTrait {
        description: String::new(),
        confers: BTreeMap::new(),
        revealed_by: revealed_by.iter().copied().collect(),
    };
    TraitRegistry::new(BTreeMap::from([
        (TraitId::from("furred"), checked(&[Sense::Sight])),
        (TraitId::from("fears_fire"), checked(&[])),
    ]))
}

fn part(kind: &str, inside: Option<&str>, revealed_by: &[Sense]) -> Part {
    Part {
        kind: PartKindId::from(kind),
        inside: inside.map(PartId::from),
        revealed_by: revealed_by.iter().copied().collect(),
    }
}

/// A wolf's body: four legs, a head and a tail that sight reveals; a heart in its torso
/// that nothing reveals.
fn wolf_body() -> Body {
    let seen = &[Sense::Sight];
    let mut parts = BTreeMap::from([
        (PartId::from("torso"), part("torso", None, seen)),
        (PartId::from("head"), part("head", Some("torso"), seen)),
        (PartId::from("tail"), part("tail", Some("torso"), seen)),
        (PartId::from("heart"), part("heart", Some("torso"), &[])),
    ]);
    for leg in [
        "front_left_leg",
        "front_right_leg",
        "hind_left_leg",
        "hind_right_leg",
    ] {
        parts.insert(PartId::from(leg), part("leg", Some("torso"), seen));
    }
    Body {
        parts,
        size: Some(Length(1.1)),
    }
}

fn wolf_traits() -> BTreeMap<TraitId, TraitLevel> {
    BTreeMap::from([
        (TraitId::from("furred"), TraitLevel(1)),
        (TraitId::from("fears_fire"), TraitLevel(1)),
    ])
}

/// A row of grass 13 tiles long, the character on its west end, and a wolf on each of
/// `creatures_at`, spawned in that order.
fn world(creatures_at: &[TilePosition]) -> Sim {
    let row = vec![GroundId::from("grass"); 13];
    let map = DetailMap::from_rows(vec![row], Length(1.0)).expect("a map");
    let mut sim = Sim::on_map(7, map);
    sim.place(sim.controlled(), CHARACTER_AT)
        .expect("on the map");
    for at in creatures_at {
        let creature = sim
            .spawn(wolf_traits(), Action::Wait(Ticks(300)), &registry())
            .expect("spawns");
        sim.give_body(creature, wolf_body()).expect("given");
        sim.place(creature, *at).expect("on the map");
    }
    sim
}

fn sensed_on(sim: &Sim, at: TilePosition) -> Option<SensedThing> {
    sense::by_sight(sim, &registry(), SIGHT_RANGE)
        .things
        .into_iter()
        .find(|thing| thing.at == at)
}

#[test]
fn a_wolf_in_range_shows_only_what_sight_reveals() {
    let sim = world(&[WOLF_AT]);

    let wolf = sensed_on(&sim, WOLF_AT).expect("the wolf is sensed");

    assert_eq!(wolf.traits, BTreeSet::from([TraitId::from("furred")]));
    let mut kinds: Vec<&str> = wolf.parts.values().map(|kind| kind.0.as_str()).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["head", "leg", "leg", "leg", "leg", "tail", "torso"]);
    assert!(!wolf.parts.contains_key(&PartId::from("heart")));
    assert_eq!(wolf.size, Some(Length(1.1)));
}

#[test]
fn a_creature_out_of_range_is_not_sensed() {
    let sim = world(&[FAR_AT]);

    assert_eq!(sensed_on(&sim, FAR_AT), None);
}

#[test]
fn the_sensed_set_is_the_same_whatever_the_spawn_order() {
    let forward = world(&[WOLF_AT, FAR_AT, TilePosition { x: 7, y: 0 }, WOLF_AT]);
    let reverse = world(&[WOLF_AT, TilePosition { x: 7, y: 0 }, FAR_AT, WOLF_AT]);

    assert_eq!(by_tile(&forward), by_tile(&reverse));
}

/// What was sensed, by tile and without entity ids, which differ with spawn order. Things
/// sharing a tile are sorted, so their order among themselves can't hide a difference.
fn by_tile(sim: &Sim) -> BTreeMap<TilePosition, Vec<String>> {
    let sensed = sense::by_sight(sim, &registry(), SIGHT_RANGE);
    assert!(sensed.tiles.contains(&CHARACTER_AT));
    let mut shown: BTreeMap<TilePosition, Vec<String>> = BTreeMap::new();
    for thing in sensed.things {
        let line = format!("{:?} {:?} {:?}", thing.size, thing.traits, thing.parts);
        shown.entry(thing.at).or_default().push(line);
    }
    for lines in shown.values_mut() {
        lines.sort_unstable();
    }
    shown
}

proptest! {
    /// Any creature tiles, shared ones included, sense the same, by tile, spawned forwards or backwards.
    #[test]
    fn sensing_never_depends_on_spawn_order(columns in proptest::collection::vec(1u32..13, 0..8)) {
        let tiles: Vec<TilePosition> = columns.into_iter().map(|x| TilePosition { x, y: 0 }).collect();
        let reversed: Vec<TilePosition> = tiles.iter().rev().copied().collect();
        prop_assert_eq!(by_tile(&world(&tiles)), by_tile(&world(&reversed)));
    }
}

/// A wolf and a bare creature (no traits, no body) on `WOLF_AT`, spawned wolf first or not.
fn shared_tile(wolf_first: bool) -> Sim {
    let mut sim = world(&[]);
    for is_wolf in [wolf_first, !wolf_first] {
        let traits = if is_wolf {
            wolf_traits()
        } else {
            BTreeMap::new()
        };
        let creature = sim
            .spawn(traits, Action::Wait(Ticks(300)), &registry())
            .expect("spawns");
        if is_wolf {
            sim.give_body(creature, wolf_body()).expect("given");
        }
        sim.place(creature, WOLF_AT).expect("on the map");
    }
    sim
}

#[test]
fn things_sharing_a_tile_come_in_the_same_order_whatever_the_spawn_order() {
    let wolf_first = sense::by_sight(&shared_tile(true), &registry(), SIGHT_RANGE);
    let wolf_last = sense::by_sight(&shared_tile(false), &registry(), SIGHT_RANGE);

    assert_eq!(wolf_first, wolf_last);
}

#[test]
fn a_character_on_no_tile_senses_nothing() {
    let row = vec![GroundId::from("grass"); 3];
    let map = DetailMap::from_rows(vec![row], Length(1.0)).expect("a map");
    let sim = Sim::on_map(7, map);

    assert_eq!(
        sense::by_sight(&sim, &registry(), SIGHT_RANGE),
        sense::Sensed::default()
    );
}

/// Wolves alike but for size, given in spawn order, all on `WOLF_AT`.
fn sized_wolves(sizes: &[Option<Length>]) -> Sim {
    let mut sim = world(&[]);
    for size in sizes {
        let wolf = sim
            .spawn(wolf_traits(), Action::Wait(Ticks(300)), &registry())
            .expect("spawns");
        let body = Body {
            size: *size,
            ..wolf_body()
        };
        sim.give_body(wolf, body).expect("given");
        sim.place(wolf, WOLF_AT).expect("on the map");
    }
    sim
}

#[test]
fn things_alike_but_for_size_come_in_size_order() {
    let sizes = [Some(Length(1.4)), None, Some(Length(0.9))];
    let reversed: Vec<Option<Length>> = sizes.iter().rev().copied().collect();

    let sensed = sense::by_sight(&sized_wolves(&sizes), &registry(), SIGHT_RANGE);
    let sizes_seen: Vec<Option<Length>> = sensed.things.iter().map(|thing| thing.size).collect();

    assert_eq!(sizes_seen, [None, Some(Length(0.9)), Some(Length(1.4))]);
    assert_eq!(
        sensed,
        sense::by_sight(&sized_wolves(&reversed), &registry(), SIGHT_RANGE)
    );
}
