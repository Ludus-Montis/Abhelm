//! The world's storage facade (Decision 0004-1): entities and the components they hold.
//!
//! The storage library stays behind this crate. No type of it is public, so rules never
//! name it and swapping it rewrites this crate alone (`xtask arch-check` keeps every other
//! crate off it). An [`EntityId`] names an entity and never ranks it: it has no `Ord`.

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Deref;

mod component_registry;

pub use component_registry::{ComponentImportError, ComponentRegistry};

/// What an entity may hold: one kind of state, gained and lost at runtime.
///
/// Every `Send + Sync + 'static` type is a component, so the gather phase can read the world
/// from many threads.
pub trait Component: Send + Sync + 'static {}

impl<T: Send + Sync + 'static> Component for T {}

/// Names an entity. It never ranks one: there is no `Ord` or `PartialOrd`, so no rule can
/// sort or break a tie by it.
///
/// ```compile_fail
/// fn ranks(first: abhelm_storage::EntityId, second: abhelm_storage::EntityId) -> bool {
///     first < second
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityId(hecs::Entity);

impl EntityId {
    /// The id as a number, for a snapshot to write. A snapshot may sort by it to write a set
    /// canonically; no rule may rank or break a tie by it.
    pub fn to_bits(self) -> u64 {
        self.0.to_bits().get()
    }

    /// The id a snapshot wrote with [`EntityId::to_bits`]; `None` for a number no id has.
    pub fn from_bits(bits: u64) -> Option<EntityId> {
        hecs::Entity::from_bits(bits).map(EntityId)
    }
}

/// A storage call named an entity the world doesn't hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NoSuchEntity(pub EntityId);

impl fmt::Display for NoSuchEntity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the world holds no entity {:?}", self.0)
    }
}

impl std::error::Error for NoSuchEntity {}

/// [`World::with_entities`] was given two ids with the same index.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EntityTaken(pub EntityId);

impl fmt::Display for EntityTaken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "another entity already has the index of {:?}",
            self.0
        )
    }
}

impl std::error::Error for EntityTaken {}

/// A shared borrow of one entity's component, from [`World::get`].
pub struct ComponentRef<'world, C: Component>(hecs::Ref<'world, C>);

impl<C: Component> Deref for ComponentRef<'_, C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.0
    }
}

/// Every entity and the components it holds.
#[derive(Default)]
pub struct World(hecs::World);

impl World {
    /// An empty world.
    pub fn new() -> Self {
        Self::default()
    }

    /// A new entity holding no components.
    pub fn spawn(&mut self) -> EntityId {
        EntityId(self.0.spawn(()))
    }

    /// A world holding exactly `entities`, each under its own id and holding no components:
    /// restoring a snapshot keeps every reference to them valid. O(n log n).
    ///
    /// # Errors
    /// [`EntityTaken`] for the first entity whose index another one already used.
    pub fn with_entities(
        entities: impl IntoIterator<Item = EntityId>,
    ) -> Result<World, EntityTaken> {
        let mut world = hecs::World::new();
        let mut indices = BTreeSet::new();
        for entity in entities {
            if !indices.insert(entity.0.id()) {
                return Err(EntityTaken(entity));
            }
            world.spawn_at(entity.0, ());
        }
        Ok(World(world))
    }

    /// Every entity in the world. The order is the storage's and means nothing.
    pub fn entities(&self) -> Vec<EntityId> {
        self.0.iter().map(|held| EntityId(held.entity())).collect()
    }

    /// Whether the world holds `entity`: true from [`World::spawn`] until
    /// [`World::despawn`].
    pub fn contains(&self, entity: EntityId) -> bool {
        self.0.contains(entity.0)
    }

    /// Removes `entity` and every component it holds.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold `entity`.
    pub fn despawn(&mut self, entity: EntityId) -> Result<(), NoSuchEntity> {
        self.0.despawn(entity.0).map_err(|_| NoSuchEntity(entity))
    }

    /// Gives `entity` the component, replacing one of the same kind.
    ///
    /// # Errors
    /// [`NoSuchEntity`] if the world doesn't hold `entity`.
    pub fn insert<C: Component>(
        &mut self,
        entity: EntityId,
        component: C,
    ) -> Result<(), NoSuchEntity> {
        self.0
            .insert_one(entity.0, component)
            .map_err(|_| NoSuchEntity(entity))
    }

    /// Takes the component of kind `C` from `entity`; `None` if it holds none, or if the
    /// world doesn't hold `entity`.
    pub fn remove<C: Component>(&mut self, entity: EntityId) -> Option<C> {
        self.0.remove_one::<C>(entity.0).ok()
    }

    /// The component of kind `C` that `entity` holds; `None` if it holds none, or if the
    /// world doesn't hold `entity`.
    pub fn get<C: Component>(&self, entity: EntityId) -> Option<ComponentRef<'_, C>> {
        self.0.get::<&C>(entity.0).ok().map(ComponentRef)
    }

    /// Every entity holding a component of kind `C`.
    ///
    /// The order is the storage's and means nothing: no outcome may depend on it
    /// (Decision 0004-2).
    pub fn each<C: Component>(&self) -> Vec<EntityId> {
        self.0
            .query::<(hecs::Entity, &C)>()
            .iter()
            .map(|(entity, _)| EntityId(entity))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{EntityId, EntityTaken, NoSuchEntity, World};

    #[derive(Debug, PartialEq)]
    struct Health(u32);
    #[derive(Debug, PartialEq)]
    struct Burning;

    #[test]
    fn a_component_gained_then_lost_is_gone_and_the_others_are_intact() {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Health(7)).unwrap();
        world.insert(entity, Burning).unwrap();
        assert_eq!(world.remove::<Burning>(entity), Some(Burning));
        assert!(world.get::<Burning>(entity).is_none());
        assert_eq!(*world.get::<Health>(entity).unwrap(), Health(7));
    }

    #[test]
    fn the_world_contains_an_entity_from_spawn_until_despawn() {
        let mut world = World::new();
        let entity = world.spawn();
        assert!(world.contains(entity));
        world.despawn(entity).unwrap();
        assert!(!world.contains(entity));
    }

    #[test]
    fn a_despawned_entity_holds_nothing_and_refuses_calls() {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Health(3)).unwrap();
        world.despawn(entity).unwrap();
        assert!(world.get::<Health>(entity).is_none());
        assert_eq!(world.remove::<Health>(entity), None);
        assert_eq!(world.despawn(entity), Err(NoSuchEntity(entity)));
        assert_eq!(world.insert(entity, Burning), Err(NoSuchEntity(entity)));
    }

    #[test]
    fn each_lists_every_holder_of_the_component_and_no_other() {
        let mut world = World::new();
        let burning = world.spawn();
        let healthy = world.spawn();
        world.insert(burning, Burning).unwrap();
        world.insert(healthy, Health(1)).unwrap();
        assert_eq!(world.each::<Burning>(), vec![burning]);
        assert_eq!(world.each::<Health>(), vec![healthy]);
    }

    #[test]
    fn a_world_restored_with_entities_holds_them_under_their_ids() {
        let mut world = World::new();
        let first = world.spawn();
        let second = world.spawn();
        world.despawn(first).unwrap();
        let reused = world.spawn();
        let ids = [second, reused].map(|entity| EntityId::from_bits(entity.to_bits()).unwrap());
        let restored = World::with_entities(ids).unwrap();
        assert!(restored.contains(second) && restored.contains(reused));
        assert!(!restored.contains(first));
        assert_eq!(restored.entities().len(), 2);
        assert_eq!(EntityId::from_bits(0), None);
    }

    #[test]
    fn two_entities_with_one_index_are_refused() {
        let mut world = World::new();
        let entity = world.spawn();
        let taken = World::with_entities([entity, entity]).err();
        assert_eq!(taken, Some(EntityTaken(entity)));
        let message = EntityTaken(entity).to_string();
        assert!(
            message.starts_with("another entity already has the index"),
            "{message}"
        );
    }

    #[test]
    fn no_such_entity_names_the_entity() {
        let mut world = World::new();
        let entity = world.spawn();
        world.despawn(entity).unwrap();
        let message = NoSuchEntity(entity).to_string();
        assert!(
            message.starts_with("the world holds no entity"),
            "{message}"
        );
    }
}
