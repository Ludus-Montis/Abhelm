//! Spec 0341 step 8b: sight reads a body's posture and motion (Decision 0341-5), and
//! `Command::Slay(Target)` reaches the sim through the port, resolved inside the adapter.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use abhelm_api::{
    self as api, Command, Descriptor, Motion, PerceptId, Port, Posture, StopCondition, StopReason,
    Target,
};
use abhelm_perception::sim_port::SimPort;
use abhelm_quantities::{Length, Speed, Tick};
use abhelm_sim::action::SLAY_DURATION;
use abhelm_sim::sim::EntityId;
use abhelm_sim::space::{Direction, TilePosition};

#[path = "fixtures/perceived_world.rs"]
mod perceived_world;

use perceived_world::*;

/// Next to the giant rat, so it is in reach.
const NEXT_TO_RAT: TilePosition = TilePosition { x: 3, y: 0 };
const WALKER_AT: TilePosition = TilePosition { x: 8, y: 0 };

/// The fixture world with the character beside the giant rat.
fn beside_the_rat() -> SimPort {
    let mut port = world(creatures());
    let character = port.sim().controlled();
    port.sim_mut()
        .place(character, NEXT_TO_RAT)
        .expect("on the map");
    port
}

fn entity_at(port: &SimPort, at: TilePosition) -> EntityId {
    let entities = port.sim().within(at, Length(0.0));
    *entities.first().expect("an entity there")
}

fn percept_at(view: &api::PerceivedView, at: TilePosition) -> PerceptId {
    on(view, at).expect("perceived").id
}

fn slay(port: &mut SimPort, target: Target) -> api::Advance {
    port.advance(vec![Command::Slay(target)], StopCondition::NeedsDecision)
        .expect("advances")
}

fn bearing(view: &api::PerceivedView, at: TilePosition) -> Vec<Descriptor> {
    let percept = on(view, at).expect("perceived");
    let descriptors = percept.recognised.description.descriptors.iter();
    descriptors
        .filter(|descriptor| !matches!(descriptor, Descriptor::SizeComparison(_)))
        .cloned()
        .collect()
}

#[test]
fn the_slain_rat_reads_as_its_size_lying_still_and_nothing_says_dead() {
    let mut port = beside_the_rat();
    let rat = percept_at(&look(&mut port), GIANT_RAT_AT);

    let after = slay(&mut port, Target::Percept(rat)).perceived;

    let percept = on(&after, GIANT_RAT_AT).expect("the body stays in sight");
    let size_like_a_dog = Descriptor::SizeComparison(api::SizeComparison {
        nearest: api::SubjectId::from("dog"),
    });
    assert_eq!(
        percept.recognised.description.descriptors,
        vec![
            size_like_a_dog,
            Descriptor::Posture(Posture::Lying),
            Descriptor::Motion(Motion::Still)
        ]
    );
    assert!(
        !format!("{:?}", percept.recognised)
            .to_lowercase()
            .contains("dead")
    );
}

#[test]
fn a_living_wolf_reads_as_standing_still() {
    let view = look(&mut world(creatures()));

    assert_eq!(
        bearing(&view, WOLF_AT),
        vec![
            Descriptor::Posture(Posture::Standing),
            Descriptor::Motion(Motion::Still)
        ]
    );
}

#[test]
fn a_creature_partway_through_a_step_reads_as_moving() {
    let mut port = world(creatures());
    let walker = port
        .sim_mut()
        .spawn_walker(
            traits(&["furred"]),
            Direction::East,
            Speed(1.0),
            &registry(),
        )
        .expect("spawns");
    port.sim_mut()
        .give_body(walker, four_legged(1.1))
        .expect("given");
    port.sim_mut().place(walker, WALKER_AT).expect("on the map");

    let view = look(&mut port);

    assert_eq!(
        bearing(&view, WALKER_AT),
        vec![
            Descriptor::Posture(Posture::Standing),
            Descriptor::Motion(Motion::Moving)
        ]
    );
}

#[test]
fn the_port_slays_the_rat_its_percept_names() {
    let mut port = beside_the_rat();
    let rat = percept_at(&look(&mut port), GIANT_RAT_AT);

    slay(&mut port, Target::Percept(rat));

    assert!(port.sim().is_dead(entity_at(&port, GIANT_RAT_AT)));
}

#[test]
fn a_ground_or_an_id_not_in_the_last_view_changes_nothing_and_spends_the_time() {
    for target in [
        Target::Ground(api::TilePosition { x: 4, y: 0 }),
        Target::Percept(PerceptId(u64::MAX)),
    ] {
        let mut port = beside_the_rat();
        let before = look(&mut port);
        let started = port.sim().now();

        let advance = slay(&mut port, target);

        assert!(
            !port.sim().is_dead(entity_at(&port, GIANT_RAT_AT)),
            "{target:?}"
        );
        assert!(!port.sim().is_dead(port.sim().controlled()), "{target:?}");
        assert_eq!(advance.reason, StopReason::NeedsDecision, "{target:?}");
        assert_eq!(
            advance.tick,
            Tick(started.0 + SLAY_DURATION.0),
            "{target:?}"
        );
        assert_eq!(
            bearing(&advance.perceived, GIANT_RAT_AT),
            bearing(&before, GIANT_RAT_AT)
        );
    }
}

#[test]
fn the_character_slaying_themself_through_the_port_ends_in_controlled_character_dead() {
    let mut port = beside_the_rat();
    let view = look(&mut port);
    let own = view
        .percepts
        .iter()
        .find(|percept| percept.is_self)
        .expect("the self percept")
        .id;

    let advance = slay(&mut port, Target::Percept(own));

    assert_eq!(advance.reason, StopReason::ControlledCharacterDead);
}
