//! Spec 0297 step 2: a percept carries its description (Decision 0297-2): what it is
//! taken to be, then what is perceived about it, as data a frontend phrases.

use abhelm_api as api;
use abhelm_sim::space::TilePosition;

#[path = "fixtures/perceived_world.rs"]
mod perceived_world;

use perceived_world::*;

fn described(identified_as: Option<&str>, size_like: &str) -> api::Description {
    api::Description {
        identified_as: identified_as.map(api::SubjectId::from),
        descriptors: vec![
            api::Descriptor::SizeComparison(api::SizeComparison {
                nearest: api::SubjectId::from(size_like),
            }),
            api::Descriptor::Posture(api::Posture::Standing),
            api::Descriptor::Motion(api::Motion::Still),
        ],
    }
}

#[test]
fn the_giant_rat_is_described_as_a_rat_the_size_of_a_dog_and_never_by_its_name() {
    let view = look(&mut world(creatures()));

    let rat = on(&view, GIANT_RAT_AT).expect("the giant rat is perceived");

    assert_eq!(rat.recognised.description, described(Some("rat"), "dog"));
    assert!(!format!("{:?}", rat.recognised.description).contains("giant_rat"));
}

#[test]
fn the_snake_is_described_as_a_reptile_the_size_of_a_human() {
    let view = look(&mut world(creatures()));

    let snake = on(&view, SNAKE_AT).expect("the snake is perceived");

    assert_eq!(
        snake.recognised.description,
        described(Some("reptile"), "human")
    );
}

#[test]
fn a_creature_nothing_held_matches_has_no_identification_and_only_descriptors() {
    let mut nameless = creatures();
    nameless.push((
        traits(&["glowing"]),
        four_legged_unseen(5.0),
        TilePosition { x: 8, y: 0 },
    ));
    let view = look(&mut world(nameless));

    let unknown = on(&view, TilePosition { x: 8, y: 0 }).expect("perceived");

    assert_eq!(unknown.recognised.description, described(None, "human"));
}

#[test]
fn the_descriptions_are_equal_whatever_the_creation_order() {
    let described_in = |creatures| {
        look(&mut world(creatures))
            .percepts
            .into_iter()
            .map(|percept| (percept.at, percept.recognised.description))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        described_in(creatures()),
        described_in(creatures().into_iter().rev().collect())
    );
}
