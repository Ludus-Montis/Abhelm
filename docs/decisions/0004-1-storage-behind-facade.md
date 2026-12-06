# Decision 0004-1: World storage is hecs behind the abhelm-storage facade

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
Entities and their state kinds (components) are stored in `hecs`, used only as storage, inside a new crate `abhelm-storage`. That crate exports a small facade: `World`, an `EntityId` that implements neither `Ord` nor `PartialOrd`, and get, insert, remove and iterate over component types. No hecs type appears in its public API. `abhelm-sim` depends on `abhelm-storage` and never on `hecs`. Entities gain and lose components freely at runtime. Relationships (containment, ownership, connections) are our own typed components, not library features. Traits are data (Decision 0004-7), not components.

## Rationale
The owner wants free runtime composition, no reinvented storage, and no significant refactor to remove a library later. A crate boundary turns "rules never touch the library" into a compiler check: swapping to `bevy_ecs` or hand-written stores means rewriting `abhelm-storage` alone. hecs is small, stable and storage-only, so the facade hides little. Scale is bounded by level of detail (`docs/design/06`), not storage. Background: `docs/design/09-sim-storage-and-content.md`.

## Alternatives

| Option | Reason rejected |
|---|---|
| bevy_ecs (scheduler, relationships, hooks) | Its systems, scheduler and relationships shape every rule; removing it later is the refactor the owner wants to avoid. Used as storage only, it is heavier than hecs for the same job |
| Typed entity structs in arenas | Can't gain or lose state kinds freely (petrify, animate, butcher) |
| Hand-written component stores | Reinvents what hecs does well; remains the fallback behind the same facade |
| flecs | C library under FFI; iteration order owned by the library |

## Consequences
- `abhelm-storage` is a new workspace crate. arch-check (spec 0003 step 2) adds the edge rule: only `abhelm-storage` depends on `hecs`.
- Storage iteration order may never decide an outcome. Rules gather then apply (Decision 0004-2); the swapped-order trial checks it.
- Simulation granularity (what is an entity, LOD tiers, budgets) is revisited in #18.
