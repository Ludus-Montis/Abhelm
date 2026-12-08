//! The component registry: every component kind a snapshot covers, by name, with how to
//! export it from the world and import it back (Decision 0004-8).
//!
//! The registry knows no format: the caller gives each kind an encoding into its own value
//! type `V` and a decoding back, failing with its own error `E`. So snapshots go through the
//! sim's own serde types and never the storage library's (Decision 0004-1).

use std::collections::BTreeMap;
use std::fmt;

use crate::{Component, EntityId, NoSuchEntity, World};

type Export<V, E> = Box<dyn Fn(&World) -> Result<Vec<(EntityId, V)>, E>>;
type Import<V, E> = Box<dyn Fn(&mut World, EntityId, V) -> Result<(), ComponentImportError<E>>>;

/// One registered kind: how to take every component of it out, and how to put one back.
struct ComponentKind<V, E> {
    export: Export<V, E>,
    import: Import<V, E>,
}

/// Every component kind a snapshot covers, by name. A kind left out is not saved.
pub struct ComponentRegistry<V, E> {
    kinds: BTreeMap<&'static str, ComponentKind<V, E>>,
}

impl<V: 'static, E: 'static> Default for ComponentRegistry<V, E> {
    fn default() -> Self {
        Self {
            kinds: BTreeMap::new(),
        }
    }
}

impl<V: 'static, E: 'static> ComponentRegistry<V, E> {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Covers components of kind `C` under `kind`, replacing a kind of that name.
    pub fn register<C: Component>(
        &mut self,
        kind: &'static str,
        encode: fn(&C) -> Result<V, E>,
        decode: fn(V) -> Result<C, E>,
    ) {
        let export: Export<V, E> = Box::new(move |world: &World| {
            world
                .each::<C>()
                .into_iter()
                .filter_map(|entity| world.get::<C>(entity).map(|held| (entity, held)))
                .map(|(entity, held)| encode(&*held).map(|value| (entity, value)))
                .collect()
        });
        let import: Import<V, E> = Box::new(move |world: &mut World, entity, value| {
            let component = decode(value).map_err(|error| ComponentImportError::Undecodable {
                kind: kind.to_owned(),
                error,
            })?;
            world
                .insert(entity, component)
                .map_err(ComponentImportError::NoSuchEntity)
        });
        self.kinds.insert(kind, ComponentKind { export, import });
    }

    /// Every registered kind's components in `world`, by kind name. Within a kind the order
    /// is the storage's and means nothing.
    ///
    /// # Errors
    /// The first encoding error.
    pub fn export(&self, world: &World) -> Result<BTreeMap<String, Vec<(EntityId, V)>>, E> {
        self.kinds
            .iter()
            .map(|(kind, registered)| Ok(((*kind).to_owned(), (registered.export)(world)?)))
            .collect()
    }

    /// Gives `entity` the component of `kind` that `value` encodes.
    ///
    /// # Errors
    /// [`ComponentImportError`]: an unregistered kind, a value that doesn't decode, or an
    /// entity the world doesn't hold.
    pub fn import(
        &self,
        world: &mut World,
        kind: &str,
        entity: EntityId,
        value: V,
    ) -> Result<(), ComponentImportError<E>> {
        let registered = self
            .kinds
            .get(kind)
            .ok_or_else(|| ComponentImportError::UnknownKind(kind.to_owned()))?;
        (registered.import)(world, entity, value)
    }
}

/// [`ComponentRegistry::import`] refused a component.
#[derive(Debug)]
pub enum ComponentImportError<E> {
    /// No kind of this name is registered.
    UnknownKind(String),
    /// The value doesn't decode as the kind.
    Undecodable { kind: String, error: E },
    /// The entity isn't in the world.
    NoSuchEntity(NoSuchEntity),
}

impl<E: fmt::Display> fmt::Display for ComponentImportError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComponentImportError::UnknownKind(kind) => {
                write!(formatter, "no component kind {kind:?} is registered")
            }
            ComponentImportError::Undecodable { kind, error } => {
                write!(formatter, "a {kind:?} component doesn't decode: {error}")
            }
            ComponentImportError::NoSuchEntity(missing) => missing.fmt(formatter),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for ComponentImportError<E> {}

#[cfg(test)]
mod tests {
    use super::{ComponentImportError, ComponentRegistry};
    use crate::World;

    #[derive(Debug, PartialEq)]
    struct Health(u32);

    fn registry() -> ComponentRegistry<u32, String> {
        let mut registry = ComponentRegistry::new();
        registry.register::<Health>("health", |health| Ok(health.0), |value| Ok(Health(value)));
        registry
    }

    #[test]
    fn an_exported_component_imports_back_onto_its_entity() {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Health(9)).unwrap();
        let exported = registry().export(&world).unwrap();
        assert_eq!(exported["health"], vec![(entity, 9)]);

        let mut restored = World::with_entities([entity]).unwrap();
        registry()
            .import(&mut restored, "health", entity, 9)
            .unwrap();
        assert_eq!(*restored.get::<Health>(entity).unwrap(), Health(9));
    }

    #[test]
    fn an_unregistered_kind_is_refused_by_name() {
        let mut world = World::new();
        let entity = world.spawn();
        let refused = registry().import(&mut world, "mana", entity, 1);
        assert!(matches!(refused, Err(ComponentImportError::UnknownKind(kind)) if kind == "mana"));
    }

    #[test]
    fn every_import_refusal_says_what_was_refused() {
        let mut registry = registry();
        registry.register::<Health>("strict", |health| Ok(health.0), |_| Err("bad".to_owned()));
        let mut world = World::new();
        let entity = world.spawn();
        let undecodable = registry
            .import(&mut world, "strict", entity, 1)
            .unwrap_err();
        world.despawn(entity).unwrap();
        let missing = registry
            .import(&mut world, "health", entity, 1)
            .unwrap_err();
        let unknown = registry.import(&mut world, "mana", entity, 1).unwrap_err();
        assert!(matches!(missing, ComponentImportError::NoSuchEntity(_)));
        for (refusal, expected) in [
            (undecodable, "a \"strict\" component doesn't decode: bad"),
            (missing, "the world holds no entity"),
            (unknown, "no component kind \"mana\""),
        ] {
            let message = refusal.to_string();
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn an_encoding_error_fails_the_export() {
        let mut registry: ComponentRegistry<u32, String> = ComponentRegistry::new();
        registry.register::<Health>(
            "health",
            |_| Err("unencodable".to_owned()),
            |value| Ok(Health(value)),
        );
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Health(1)).unwrap();
        assert_eq!(
            registry.export(&world).err(),
            Some("unencodable".to_owned())
        );
    }
}
