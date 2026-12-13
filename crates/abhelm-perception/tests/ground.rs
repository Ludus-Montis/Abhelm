//! Spec 0341 step 5: a tile in sight carries its perceived ground (Decision 0341-4): a
//! description of the ground's visible traits, identified by the held ground subject that
//! best overlaps them, or by none. Recognition runs once per distinct ground in a view.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use abhelm_api::{
    self as api, Command, Description, Descriptor, PerceivedView, Port, StopCondition,
};
use abhelm_perception::recognise::{self, Grounds, Subject, Subjects};
use abhelm_perception::sim_port::{Perception, SimPort};
use abhelm_quantities::{Length, Ticks};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, SubjectId};
use abhelm_sim::sim::Sim;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::{CheckedTrait, Sense, TraitId, TraitRegistry};

const GRASS: [&str; 3] = ["foliage_covered", "short", "green"];
const BRUSH: [&str; 4] = ["foliage_covered", "low", "dense", "green"];
const TREE: [&str; 2] = ["woody", "tall"];
const CAMP: [&str; 2] = ["trampled", "bare"];

fn ids(keys: &[&str]) -> BTreeSet<TraitId> {
    keys.iter().copied().map(TraitId::from).collect()
}

/// Every ground trait shows to sight.
fn registry() -> TraitRegistry {
    let seen = CheckedTrait {
        description: String::new(),
        confers: BTreeMap::new(),
        revealed_by: BTreeSet::from([Sense::Sight]),
    };
    let every = GRASS.iter().chain(&BRUSH).chain(&TREE).chain(&CAMP);
    TraitRegistry::new(every.map(|id| (TraitId::from(*id), seen.clone())).collect())
}

fn table() -> [(&'static str, &'static [&'static str]); 4] {
    [
        ("grass", &GRASS),
        ("brush", &BRUSH),
        ("tree", &TREE),
        ("camp", &CAMP),
    ]
}

/// Each ground's traits, listed in `order`.
fn grounds(order: &[(&str, &[&str])]) -> Grounds {
    order
        .iter()
        .map(|(id, traits)| (GroundId::from(*id), ids(traits)))
        .collect()
}

fn subjects(order: &[(&str, &[&str])]) -> Subjects {
    order
        .iter()
        .map(|(id, traits)| {
            let subject = Subject::Ground {
                traits: ids(traits),
            };
            (SubjectId::from(*id), subject)
        })
        .collect()
}

fn holding(held: &[&str]) -> Knowledge {
    Knowledge::from_facts(held.iter().map(|subject| HeldFact {
        subject: SubjectId::from(*subject),
        aspect: Aspect::Recognition,
        evidence: Evidence::Seen,
    }))
}

/// `rows` of grounds behind the port, the character at the west end of the first row
/// holding `held`; the ground and subject tables listed in `order`.
fn world(rows: Vec<Vec<&str>>, held: &[&str], order: &[(&str, &[&str])]) -> SimPort {
    let rows = rows
        .into_iter()
        .map(|row| row.into_iter().map(GroundId::from).collect())
        .collect();
    let map = DetailMap::from_rows(rows, Length(1.0)).expect("a map");
    let mut sim = Sim::on_map(7, map);
    sim.place(sim.controlled(), TilePosition { x: 0, y: 0 })
        .expect("on the map");
    sim.seed_knowledge(sim.controlled(), holding(held))
        .expect("a character");
    let perception = Perception {
        registry: registry(),
        subjects: subjects(order),
        grounds: grounds(order),
        sight_range: Length(10.0),
    };
    SimPort::new(sim, perception)
}

fn look(port: &mut SimPort) -> PerceivedView {
    port.advance(vec![Command::Wait(Ticks(1))], StopCondition::NeedsDecision)
        .expect("advances")
        .perceived
}

fn ground_at(view: &PerceivedView, x: u32) -> &Description {
    let at = api::TilePosition { x, y: 0 };
    let tile = view
        .tiles
        .iter()
        .find(|tile| tile.at == at)
        .expect("in sight");
    &tile.ground.recognised.description
}

fn seen(keys: &[&str]) -> Vec<Descriptor> {
    let mut keys = keys.to_vec();
    keys.sort_unstable();
    keys.into_iter()
        .map(|key| Descriptor::Trait(api::TraitId::from(key)))
        .collect()
}

#[test]
fn held_grass_is_identified_as_grass_with_its_visible_traits() {
    let mut port = world(vec![vec!["grass", "grass"]], &["grass"], &table());

    let view = look(&mut port);

    let ground = ground_at(&view, 1);
    assert_eq!(ground.identified_as, Some(api::SubjectId::from("grass")));
    assert_eq!(ground.descriptors, seen(&GRASS));
}

/// Decision 0364-1: a ground is recognised into the same shape a percept is.
#[test]
fn held_grass_is_a_kind_whose_seen_traits_are_marked_visible() {
    let mut port = world(vec![vec!["grass", "grass"]], &["grass"], &table());

    let view = look(&mut port);

    let tile = view
        .tiles
        .iter()
        .find(|tile| tile.at.x == 1)
        .expect("in sight");
    let recognised = &tile.ground.recognised;
    assert_eq!(recognised.tier, api::IdentificationTier::Kind);
    assert_eq!(recognised.subject, Some(api::SubjectId::from("grass")));
    assert_eq!(recognised.likeness, None);
    let visible = GRASS.map(|key| {
        let aspect = api::Aspect::Trait(api::TraitId::from(key));
        (aspect, api::TrustMark::Visible)
    });
    assert_eq!(recognised.facts, BTreeMap::from(visible));
}

/// Decision 0364-1: unheld brush beside held grass reads as like grass, with how it differs.
#[test]
fn unheld_brush_is_likened_to_held_grass_with_how_it_differs() {
    let mut port = world(vec![vec!["grass", "brush"]], &["grass"], &table());

    let view = look(&mut port);

    let tile = view
        .tiles
        .iter()
        .find(|tile| tile.at.x == 1)
        .expect("in sight");
    let recognised = &tile.ground.recognised;
    assert_eq!(recognised.tier, api::IdentificationTier::Kind);
    assert_eq!(recognised.subject, Some(api::SubjectId::from("grass")));
    let differing =
        ["dense", "low", "short"].map(|key| api::PerceivedElement::Trait(api::TraitId::from(key)));
    assert_eq!(
        recognised.likeness,
        Some(api::Likeness {
            differing: BTreeSet::from(differing)
        })
    );
    assert_eq!(recognised.description.descriptors, seen(&BRUSH));
}

#[test]
fn unheld_brush_has_no_identification_only_what_is_seen() {
    let mut port = world(vec![vec!["grass", "brush"]], &["tree"], &table());

    let view = look(&mut port);

    let ground = ground_at(&view, 1);
    assert_eq!(ground.identified_as, None);
    assert_eq!(ground.descriptors, seen(&BRUSH));
}

#[test]
fn no_tile_in_sight_carries_a_ground_key() {
    let row = vec!["grass", "brush", "tree", "camp"];
    let mut port = world(vec![row], &["grass", "brush", "tree"], &table());

    let view = look(&mut port);

    let shown = format!("{view:?}");
    assert!(!shown.contains("GroundId"), "{shown}");
}

#[test]
fn an_unheld_camp_appears_nowhere_in_the_view() {
    let mut port = world(vec![vec!["grass", "camp"]], &["grass"], &table());

    let view = look(&mut port);

    let shown = format!("{view:?}");
    assert!(!shown.contains("camp"), "{shown}");
    assert_eq!(ground_at(&view, 1).descriptors, seen(&CAMP));
}

#[test]
fn recognition_runs_once_per_distinct_ground_not_once_per_tile() {
    let in_sight: Vec<GroundId> = (0..60)
        .map(|n| GroundId::from(if n % 3 == 0 { "brush" } else { "grass" }))
        .collect();
    let (held, subjects, grounds) = (holding(&["grass"]), subjects(&table()), grounds(&table()));
    let runs = Cell::new(0);

    let recognised = recognise::grounds_in_sight(&in_sight, |ground| {
        runs.set(runs.get() + 1);
        let traits = grounds.get(ground).cloned().unwrap_or_default();
        recognise::recognise_ground(&traits, &held, &subjects, &registry())
    });

    assert_eq!(runs.get(), 2);
    assert_eq!(recognised.len(), 2);
}

#[test]
fn the_tables_listed_in_the_opposite_order_give_an_equal_view() {
    let rows = || vec![vec!["grass", "brush", "tree", "camp", "grass"]];
    let mut reversed = table();
    reversed.reverse();
    let held = ["grass", "tree"];
    let mut held_reversed = held;
    held_reversed.reverse();

    let forward = look(&mut world(rows(), &held, &table()));
    let backward = look(&mut world(rows(), &held_reversed, &reversed));

    assert_eq!(forward, backward);
}

#[test]
fn a_ground_trait_sight_does_not_reveal_is_not_described() {
    let damp = (
        TraitId::from("damp"),
        CheckedTrait {
            description: String::new(),
            confers: BTreeMap::new(),
            revealed_by: BTreeSet::new(),
        },
    );
    let traits = ids(&["foliage_covered", "short", "green", "damp"]);
    let registry = TraitRegistry::new(
        GRASS
            .iter()
            .map(|id| {
                let seen = CheckedTrait {
                    description: String::new(),
                    confers: BTreeMap::new(),
                    revealed_by: BTreeSet::from([Sense::Sight]),
                };
                (TraitId::from(*id), seen)
            })
            .chain([damp])
            .collect(),
    );

    let recognised = recognise::recognise_ground(
        &traits,
        &holding(&["grass"]),
        &subjects(&table()),
        &registry,
    );

    assert_eq!(recognised.descriptors, ids(&GRASS));
    assert_eq!(
        recognised.recognised.subject,
        Some(SubjectId::from("grass"))
    );
}
