//! Spec 0137 step 8: percepts in the perceived view (Decision 0137-3). The port's
//! `PerceivedView` holds the tiles in sight and one percept per thing the controlled
//! character perceives, named by a percept id that is kept while the percept stays the
//! same and is never an entity id.

use std::collections::BTreeSet;

use abhelm_api as api;
use abhelm_quantities::Length;
use abhelm_sim::space::TilePosition;

#[path = "fixtures/perceived_world.rs"]
mod perceived_world;

use perceived_world::*;

const OUT_OF_SIGHT: TilePosition = TilePosition { x: 12, y: 0 };

#[test]
fn three_creatures_in_sight_are_three_percepts_with_the_tiles_in_sight() {
    let mut port = world(creatures());

    let view = look(&mut port);

    assert_eq!(view.tiles.len(), 11, "x from 0 to 10 are within 10 m");
    assert!(
        view.tiles
            .iter()
            .all(|tile| tile.ground == api::PerceivedGround::default()),
        "the fixture's grass lists no traits and is held by nothing"
    );
    assert_eq!(view.percepts.len(), 4, "three creatures and the character");
    let wolf = on(&view, WOLF_AT).expect("the wolf is perceived");
    assert_eq!(wolf.recognised.tier, api::IdentificationTier::Kind);
    assert_eq!(
        wolf.recognised.subject,
        Some(api::SubjectId::from("grey_wolf"))
    );
    assert_eq!(wolf.recognised.likeness, None);
    assert_eq!(
        wolf.recognised
            .facts
            .get(&api::Aspect::Trait(api::TraitId::from("fears_fire"))),
        Some(&api::TrustMark::Confirmed)
    );
    let rat = on(&view, GIANT_RAT_AT).expect("the giant rat is perceived");
    assert_eq!(rat.recognised.subject, Some(api::SubjectId::from("rat")));
    let differing = &rat
        .recognised
        .likeness
        .as_ref()
        .expect("a likeness")
        .differing;
    assert_eq!(differing, &BTreeSet::from([api::PerceivedElement::Size]));
    let snake = on(&view, SNAKE_AT).expect("the snake is perceived");
    assert_eq!(snake.recognised.tier, api::IdentificationTier::Category);
    assert_eq!(
        snake.recognised.subject,
        Some(api::SubjectId::from("reptile"))
    );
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
    let held: BTreeSet<api::SubjectId> = ["grey_wolf", "rat", "dog", "human", "reptile"]
        .into_iter()
        .map(api::SubjectId::from)
        .collect();
    for percept in &view.percepts {
        let compared = percept
            .recognised
            .description
            .descriptors
            .iter()
            .filter_map(|descriptor| match descriptor {
                api::Descriptor::SizeComparison(comparison) => Some(&comparison.nearest),
                api::Descriptor::Posture(_)
                | api::Descriptor::Motion(_)
                | api::Descriptor::Trait(_) => None,
            });
        let named = percept.recognised.subject.iter().chain(compared);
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
