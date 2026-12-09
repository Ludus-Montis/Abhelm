//! Spec 0137 step 4: a detail map and positions behind the space module (Decision 0137-4).
//! Only `space` knows positions are tiles; it answers positions, distances and range
//! queries through an occupancy index that spawn, despawn and moves keep current.
#![expect(
    clippy::unwrap_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::BTreeMap;

use abhelm_quantities::{Metres, Ticks};
use abhelm_sim::action::Action;
use abhelm_sim::sim::Sim;
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};
use abhelm_sim::traits::TraitRegistry;
use abhelm_storage::EntityId;

fn tile(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y }
}

/// A `width` × `height` map of grass, 1 m tiles.
fn detail_map(width: usize, height: usize) -> DetailMap {
    let rows = vec![vec![GroundId::from("grass"); width]; height];
    DetailMap::from_rows(rows, Metres(1.0)).unwrap()
}

/// A creature with no traits, placed at `at`.
fn spawn_at(sim: &mut Sim, at: TilePosition) -> EntityId {
    let registry = TraitRegistry::new(BTreeMap::new());
    let creature = sim
        .spawn(BTreeMap::new(), Action::Wait(Ticks(1000)), &registry)
        .unwrap();
    sim.place(creature, at).unwrap();
    creature
}

/// The tiles of the entities `within` returned, sorted: comparable across spawn orders.
fn tiles_of(sim: &Sim, entities: &[EntityId]) -> Vec<TilePosition> {
    let mut tiles: Vec<TilePosition> = entities
        .iter()
        .map(|entity| sim.position(*entity).unwrap())
        .collect();
    tiles.sort_unstable();
    tiles
}

const ACTORS: [(u32, u32); 6] = [(7, 3), (10, 3), (11, 3), (7, 8), (3, 0), (23, 9)];

#[test]
fn within_returns_the_entities_in_range_and_visits_only_tiles_in_range() {
    let mut sim = Sim::on_map(7, detail_map(24, 10));
    let placed: Vec<EntityId> = ACTORS
        .iter()
        .map(|&(x, y)| spawn_at(&mut sim, tile(x, y)))
        .collect();
    let range = Metres(5.0);
    let in_range = |at: TilePosition| {
        let (dx, dy) = (f64::from(at.x) - 7.0, f64::from(at.y) - 3.0);
        (dx * dx + dy * dy).sqrt() <= range.0
    };

    let visited = sim.tiles_within(tile(7, 3), range);
    let every_tile = (0..10).flat_map(|y| (0..24).map(move |x| tile(x, y)));
    let expected_tiles: Vec<TilePosition> = every_tile.filter(|at| in_range(*at)).collect();
    assert_eq!(visited, expected_tiles);

    let found = sim.within(tile(7, 3), range);
    let mut expected: Vec<TilePosition> = placed
        .iter()
        .map(|entity| sim.position(*entity).unwrap())
        .filter(|at| in_range(*at))
        .collect();
    expected.sort_unstable();
    assert_eq!(tiles_of(&sim, &found), expected);
    let out_of_range = [tile(23, 9)];
    assert_eq!(expected.len(), ACTORS.len() - out_of_range.len());
    let distance = sim.distance(placed[0], placed[1]).unwrap();
    assert!((distance.0 - 3.0).abs() < 1e-9);
}

#[test]
fn within_returns_the_same_set_whichever_order_actors_spawn_in() {
    let found = |order: &[(u32, u32)]| {
        let mut sim = Sim::on_map(7, detail_map(24, 10));
        for &(x, y) in order {
            spawn_at(&mut sim, tile(x, y));
        }
        let found = sim.within(tile(7, 3), Metres(5.0));
        tiles_of(&sim, &found)
    };
    let mut reversed = ACTORS;
    reversed.reverse();
    assert_eq!(found(&ACTORS), found(&reversed));
}

#[test]
fn despawn_and_move_keep_the_occupancy_index_current() {
    let mut sim = Sim::on_map(7, detail_map(24, 10));
    let mover = spawn_at(&mut sim, tile(7, 3));
    let leaver = spawn_at(&mut sim, tile(8, 3));
    sim.place(mover, tile(20, 9)).unwrap();
    sim.despawn(leaver).unwrap();
    assert!(sim.within(tile(7, 3), Metres(5.0)).is_empty());
    assert_eq!(sim.within(tile(20, 9), Metres(0.5)), vec![mover]);
}

#[test]
fn a_tile_off_the_map_is_refused() {
    let mut sim = Sim::on_map(7, detail_map(24, 10));
    let registry = TraitRegistry::new(BTreeMap::new());
    let creature = sim
        .spawn(BTreeMap::new(), Action::Wait(Ticks(1000)), &registry)
        .unwrap();
    assert!(sim.place(creature, tile(24, 3)).is_err());
    assert_eq!(sim.position(creature), None);
}

#[test]
fn a_restored_snapshot_keeps_positions_and_the_occupancy_index() {
    let mut sim = Sim::on_map(7, detail_map(24, 10));
    let placed: Vec<EntityId> = ACTORS
        .iter()
        .map(|&(x, y)| spawn_at(&mut sim, tile(x, y)))
        .collect();
    let restored = Sim::from_snapshot(sim.snapshot().unwrap()).unwrap();
    for entity in &placed {
        assert_eq!(restored.position(*entity), sim.position(*entity));
    }
    assert_eq!(restored.detail_map(), sim.detail_map());
    for &(x, y) in &ACTORS {
        let range = Metres(5.0);
        assert_eq!(
            restored.within(tile(x, y), range),
            sim.within(tile(x, y), range)
        );
    }
}
