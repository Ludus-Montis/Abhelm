//! Spec 0137 step 5: the controlled character's held facts are a `Knowledge` component of its
//! entity, its mind (Decisions 0004-1, 0137-5), snapshotted like any component.

use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, PartKindId, SubjectId};
use abhelm_sim::sim::Sim;
use abhelm_traits::TraitId;

fn fact(subject: &str, aspect: Aspect, evidence: Evidence) -> HeldFact {
    HeldFact {
        subject: SubjectId::from(subject),
        aspect,
        evidence,
    }
}

fn seeded() -> Knowledge {
    Knowledge::from_facts([
        fact("grey_wolf", Aspect::Recognition, Evidence::Seen),
        fact(
            "rat",
            Aspect::Trait(TraitId::from("carries_sickness")),
            Evidence::Heard,
        ),
        fact(
            "rat",
            Aspect::Part(PartKindId::from("tail")),
            Evidence::Seen,
        ),
    ])
}

#[test]
fn a_snapshot_round_trip_leaves_the_knowledge_unchanged() {
    let mut sim = Sim::new(7);
    let controlled = sim.controlled();
    sim.seed_knowledge(controlled, seeded()).unwrap();

    let snapshot = sim.snapshot().unwrap();
    let restored = Sim::from_snapshot(snapshot.clone()).unwrap();

    assert_eq!(restored.knowledge(controlled), Some(seeded()));
    assert_eq!(restored.snapshot().unwrap(), snapshot);
}

#[test]
fn a_fact_held_twice_keeps_its_strongest_evidence_whatever_the_order() {
    let heard = fact("grey_wolf", Aspect::Recognition, Evidence::Heard);
    let seen = fact("grey_wolf", Aspect::Recognition, Evidence::Seen);

    let forward = Knowledge::from_facts([heard.clone(), seen.clone()]);
    let reversed = Knowledge::from_facts([seen.clone(), heard]);

    assert_eq!(forward, reversed);
    assert_eq!(forward.facts().collect::<Vec<_>>(), vec![seen]);
}

#[test]
fn a_mind_holding_no_facts_has_no_knowledge_component() {
    let mut sim = Sim::new(7);
    let controlled = sim.controlled();
    sim.seed_knowledge(controlled, Knowledge::default())
        .unwrap();

    assert_eq!(sim.knowledge(controlled), None);
    let snapshot = sim.snapshot().unwrap();
    assert!(
        snapshot
            .components
            .get("knowledge")
            .is_none_or(Vec::is_empty)
    );
}

fn any_fact() -> impl proptest::strategy::Strategy<Value = HeldFact> {
    use proptest::prelude::*;
    let subject = prop::sample::select(vec!["grey_wolf", "rat", "reptile"]);
    let aspect = prop_oneof![
        Just(Aspect::Recognition),
        Just(Aspect::Trait(TraitId::from("carries_sickness"))),
        Just(Aspect::Part(PartKindId::from("tail"))),
    ];
    let evidence = prop_oneof![Just(Evidence::Heard), Just(Evidence::Seen)];
    (subject, aspect, evidence)
        .prop_map(|(subject, aspect, evidence)| fact(subject, aspect, evidence))
}

proptest::proptest! {
    #[test]
    fn knowledge_is_the_same_whatever_order_its_facts_arrive_in(
        facts in proptest::collection::vec(any_fact(), 0..12)
    ) {
        let reversed: Vec<_> = facts.iter().rev().cloned().collect();
        proptest::prop_assert_eq!(Knowledge::from_facts(facts), Knowledge::from_facts(reversed));
    }
}
