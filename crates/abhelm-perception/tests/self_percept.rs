//! Spec 0341 step 4: the controlled character is perceived like any body, on its own tile,
//! and its percept is marked `is_self` (Decision 0341-3).

use abhelm_api as api;

#[path = "fixtures/perceived_world.rs"]
mod perceived_world;

use perceived_world::*;

fn self_percepts(view: &api::PerceivedView) -> Vec<&api::Percept> {
    view.percepts.iter().filter(|p| p.is_self).collect()
}

#[test]
fn one_percept_is_the_character_on_its_own_tile() {
    let view = look(&mut world(creatures()));

    let own = self_percepts(&view);

    assert_eq!(own.len(), 1);
    let here = api::TilePosition {
        x: CHARACTER_AT.x,
        y: CHARACTER_AT.y,
    };
    assert_eq!(own[0].at, here);
    assert_eq!(on(&view, CHARACTER_AT), Some(own[0]));
    assert_eq!(view.character_at, Some(own[0].at));
}

#[test]
fn the_view_is_the_same_whatever_the_scene_build_order() {
    let mut forward = world(creatures());
    let mut reversed = world(creatures().into_iter().rev().collect());

    assert_eq!(look(&mut forward), look(&mut reversed));
}

#[test]
fn no_other_percept_is_marked_self() {
    let view = look(&mut world(creatures()));

    assert_eq!(view.percepts.len(), 4, "three creatures and the character");
    assert_eq!(
        view.percepts.iter().filter(|p| !p.is_self).count(),
        3,
        "only the character is self"
    );
}
