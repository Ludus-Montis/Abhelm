# 09 — Sim Storage & Content

**Status:** Decided in design round 1 (issue #4): storage is hecs behind the
`abhelm-storage` facade (Decision 0004-1); content is strict JSON with a generated schema
and traits (Decision 0004-7), composed by reference with no templates (Decision 0078-1); the tick is 1 ms (Decision 0004-3). Simulation
granularity is open in #18. This doc keeps the options and the limits each accepts.

## What "storage" decides
Storage is how `abhelm-sim` holds entities (creatures, items, parts of the map) and their
state. It decides:
- **How rules are written:** methods on typed structs, or queries over components.
- **What order things are visited in:** storage may never decide an outcome
  (`docs/process/sim-rules.md`, "Identity and order never decide outcomes").
- **How easy snapshots are:** serde on our own types, or a library's serializer.
- **How state is composed at runtime:** whether a wolf can gain a kind of state it didn't
  start with.

It does **not** set the ceiling on world scale. Design `06` sets that through level of
detail:
- *Local* areas run full entities.
- *Nearby* areas run simplified agents.
- *Distant* areas are aggregates (settlements and factions) on a daily cadence.
- *Dormant* areas are not simulated.

So the full-detail population at any moment is local plus nearby: thousands to tens of
thousands of entities, each acting a few times a second on the scheduler. Distant regions
are a different kind of data, not many more wolves. Breach's Rust sim used slot storage at
25k units (Breach spec 39, Decision 97: "slots are storage only").

ECS libraries pay off when millions of similar components are updated every frame in
parallel. Abhelm's sim avoids exactly that:
- one actor's action per scheduler event
- continuous effects evaluated lazily from rate × elapsed time
- work only where something changed
- single-threaded, for determinism

Whatever we pick, rules talk to a sim-owned `World` facade, never to the library. Swapping
storage then means rewriting the facade, not the rules (regret 1 of the round's
pre-mortem).

## A distinction that shrinks the problem: traits are data, state kinds are code
- **Traits** (fiendish, fire affinity 3, climber): ids with levels in a list on the entity.
  A trait can confer other traits and modifiers (`fiendish → fire affinity 2, fire natural
  attacks`). Adding or removing one at runtime is a list edit, whatever the storage. Content
  defines new traits without code (as Breach's trait registry does).
- **State kinds** (a body, an inventory, a mind, a position, a burning fire front): Rust
  types with rules that read them. New ones need code. There are tens, not thousands.

Runtime composition of *traits* needs no ECS. The storage question is only about *state
kinds*: how many there are, and whether entities gain and lose them at runtime.

## The options

### A. Typed entity structs in generational arenas
`Arena<Creature>`, `Arena<Item>`, … Each kind of entity is a struct. Optional state is an
`Option<Body>` field or an enum.
- **Gives:** the simplest code to read and review; serde snapshots by derive; full control of
  order (`EntityId` has no `Ord`, so the compiler stops id ranking).
- **Accepts:** a fixed set of entity kinds. A creature that becomes an item (petrified,
  killed and butchered) is a conversion between arenas. A new state kind is a field added
  to every struct that can hold it. Composition is coarse.

### B. Component stores keyed by entity id (a hand-rolled "ECS-lite")
An entity is just an `EntityId`. Each state kind has its own store
(`ComponentStore<Body>`, `ComponentStore<Inventory>`): a dense arena plus a sparse index.
Rules join the stores they need through the facade.
- **Gives:** runtime composition (any entity can gain a `Body`, a `Mind`, `Burning`). Order is
  still ours, and joins can visit in a defined order. Snapshots are serde per store. No
  dependency churn. Promotion and demotion between detail levels (a creature folding into a
  settlement aggregate) is removing stores and adding one.
- **Accepts:** we write the store, the joins and their tests (a few hundred lines). There is no
  parallel scheduler or change detection, so "work follows change" is our own queue (the
  sim rules want that anyway). Joining many stores is more verbose than an ECS query.

### C. hecs (archetype ECS, minimal)
- **Gives:** runtime composition and concise queries, in a small, stable library.
- **Accepts:** iteration follows archetype order, which shifts when components are added
  or removed and follows spawn order, so every rule must gather and then apply, enforced
  by review. Snapshots need hecs's row or column serializer and a component registry.
  The facade must hide `hecs::Entity` (which is ordered).

### D. bevy_ecs standalone
- **Gives:** the richest toolkit: change detection, events, system scheduling, relationships
  (recent versions).
- **Accepts:** a heavy dependency with breaking releases every few months; change detection
  built around frames, not our ticks; reflection-based serialization; the parallel
  scheduler pinned single-threaded for determinism. The most code tied to someone else's
  API.

### E. flecs (via its Rust bindings)
- **Gives:** first-class relationships (`ChildOf`, `IsA`, custom pairs). That fits body-part
  graphs, containment (a ring in a pouch on a belt), ownership and template inheritance
  (`IsA` prefab chains).
- **Accepts:** a C library under an FFI layer (`unsafe` inside the dependency, a C toolchain in
  CI), a young binding, and iteration order owned by the library.

### F. Other designs, considered and set aside
- **Sparse-set ECS (shipyard, sparsey):** a middle ground between B and C, with stable
  insertion-order iteration. B gives the same with no dependency.
- **specs, legion:** unmaintained.
- **A dynamic property bag** (`BTreeMap<Key, Value>` per entity): the most moddable (mods add
  state kinds without code), but every rule gets untyped access and runs slower. Unit types
  (Decision 0009-2) can't be enforced.
- **Relational tables** (in-memory tables per relation, joined like a database): powerful
  for history queries. Event-log queries can take that shape later without the live sim
  doing so.

## What the choice turns on
1. Do entities gain and lose **state kinds** at runtime? (Traits don't count: they are data.)
2. Do **mods add state kinds** without Rust code, or only data (traits, creatures, items)?
3. How central are **relationships** (body graphs, containment, ownership, `IsA` templates)
   to the storage, rather than to content?
4. Is a **multi-threaded sim** ever wanted? (Determinism allows a parallel gather phase with
   an ordered merge, in any of the options.)

## Content format
- **Authors:** the owner by hand, AI agents, generators and a designer tool (as Breach's
  designer), and modders later. So the format must be strict, directly serializable, and
  validated with precise errors.
- **Reuse:** by reference, not inheritance (Decision 0078-1). Templates with overrides
  (`Grey wolf ← Canine ← Beast`) were the first choice and were superseded. Traits are
  added and removed as data (`fiendish` confers `fire affinity 2` and `fire natural
  attacks`), and anatomy is reused through body plans (Decision 0078-3).
- **Identity:** each entry has a minted UUID entry id, written in every reference, and a
  readable entry key, unique within its package's namespace (`base:grey_wolf`). Packages
  declare their dependencies, which give the load order, and may override a dependency's
  entry only whole. Display names live in locale files (Decisions 0088-1 to 0088-3).
- **Format options:** JSON (native to a web designer and JSON Schema; noisy by hand), RON
  (Rust-native enums, pleasant by hand; no schema ecosystem, and a designer needs a
  converter), TOML (familiar; poor for nested graphs such as body plans).

## Tick length
A tick caps an actor's **actions per second**, not its movement speed. The scheduler skips
idle time and continuous effects are lazy, so a finer tick costs nothing. A 1 ms tick
allows 1000 actions a second. A `u64` count of milliseconds lasts about 580 million years.
Content is authored in seconds and converted at load. A duration that rounds to zero ticks
is a load error, so a creature faster than the tick is reported, never silently capped.
The tick constant can then shrink, legendary and divine speeds included.
