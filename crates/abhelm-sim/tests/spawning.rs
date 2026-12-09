//! Spec 0004 step 11a: a creature spawns with its listed traits expanded through the
//! registry (Decisions 0078-2, 0044-1), and `Spawned` carries the expanded set.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::{Tick, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::event_log::WorldEvent;
use abhelm_sim::sim::{Sim, SpawnError};
use abhelm_sim::snapshot::{Snapshot, digest};
use abhelm_traits::{CheckedTrait, TraitId, TraitLevel, TraitRegistry};

fn traits(entries: &[(&str, u32)]) -> BTreeMap<TraitId, TraitLevel> {
    entries
        .iter()
        .map(|(id, level)| (TraitId::from(*id), TraitLevel(*level)))
        .collect()
}

/// `fiendish` confers `fire_affinity 2` and `fire_natural_attacks 1`.
fn registry() -> TraitRegistry {
    let plain = |description: &str| CheckedTrait {
        description: description.to_owned(),
        confers: BTreeMap::new(),
        revealed_by: BTreeSet::new(),
    };
    TraitRegistry::new(BTreeMap::from([
        (
            TraitId::from("fiendish"),
            CheckedTrait {
                description: "Touched by a fiend.".to_owned(),
                confers: traits(&[("fire_affinity", 2), ("fire_natural_attacks", 1)]),
                revealed_by: BTreeSet::new(),
            },
        ),
        (TraitId::from("fire_affinity"), plain("At home in fire.")),
        (
            TraitId::from("fire_natural_attacks"),
            plain("Burning bites."),
        ),
    ]))
}

fn expanded() -> BTreeMap<TraitId, TraitLevel> {
    traits(&[
        ("fiendish", 1),
        ("fire_affinity", 2),
        ("fire_natural_attacks", 1),
    ])
}

#[test]
fn a_spawned_creature_holds_its_listed_and_expanded_traits() {
    let mut sim = Sim::new(7);
    let wait = Action::Wait(Ticks(800));
    let wolf = sim
        .spawn(traits(&[("fiendish", 1)]), wait, &registry())
        .unwrap();
    let held = sim.traits(wolf).unwrap();
    assert_eq!(held.listed, traits(&[("fiendish", 1)]));
    assert_eq!(held.expanded, expanded());
}

#[test]
fn a_setup_spawn_logs_spawned_with_the_expanded_traits_at_tick_0() {
    let mut sim = Sim::new(7);
    let wait = Action::Wait(Ticks(800));
    let wolf = sim
        .spawn(traits(&[("fiendish", 1)]), wait, &registry())
        .unwrap();
    let logged: Vec<_> = sim.event_log().read(..).to_vec();
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].tick, Tick(0));
    assert_eq!(
        logged[0].event,
        WorldEvent::Spawned {
            entity: wolf,
            traits: expanded(),
        }
    );
}

#[test]
fn an_unregistered_listed_trait_spawns_nothing() {
    let mut sim = Sim::new(7);
    let before = sim.snapshot().unwrap();
    let refused = sim.spawn(
        traits(&[("fendish", 1)]),
        Action::Wait(Ticks(800)),
        &registry(),
    );
    assert!(
        matches!(&refused, Err(SpawnError::UnregisteredTrait(missing)) if missing.0 == TraitId::from("fendish")),
        "{refused:?}"
    );
    assert_eq!(sim.snapshot().unwrap(), before);
}

#[test]
fn a_restored_creature_keeps_its_traits_and_the_digest() {
    let mut sim = Sim::new(7);
    let wait = Action::Wait(Ticks(800));
    let wolf = sim
        .spawn(traits(&[("fiendish", 1)]), wait, &registry())
        .unwrap();
    let snapshot = sim.snapshot().unwrap();
    let json = snapshot.to_json().unwrap();
    let restored = Sim::from_snapshot(Snapshot::from_json(&json).unwrap()).unwrap();
    assert_eq!(restored.traits(wolf), sim.traits(wolf));
    assert_eq!(restored.event_log().read(..).len(), 1);
    assert_eq!(
        digest(&restored.snapshot().unwrap()).unwrap(),
        digest(&snapshot).unwrap()
    );
}
