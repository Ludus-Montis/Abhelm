# Snapshot format

A snapshot is one run's whole state as JSON, written through the sim's own serde types
(`abhelm_sim::snapshot`), never the storage library's (Decision 0004-8). `Sim::snapshot` takes
one; `Sim::from_snapshot` resumes the run, and advancing it then gives what the original run
would have.

## Fields

| Field | Holds |
|---|---|
| `save_version` | The format version (`SAVE_VERSION`). Any other is refused, naming both versions: there are no migrations until the first public save |
| `seed` | The seed every keyed draw derives from |
| `tick` | The clock |
| `controlled` | The controlled character's entity id |
| `awaiting_decision` | Whether the controlled character awaits a decision |
| `entities` | Every entity in the world, ascending; those holding no component included |
| `components` | Every saved component by kind name, each kind ascending by entity: `{ "entity", "value" }` |
| `scheduler_queue` | The scheduler queue, earliest tick first: `{ "tick", "actors" }`, actors in queued order |
| `event_log` | The event log in append order: `{ "tick", "event" }`. Events: `{ "spawned": { "entity", "traits" } }` (the expanded traits, `{ "<trait id>": level }`), `{ "despawned": { "entity" } }`, `{ "action_resolved": { "actor" } }` |

An entity id is written as a number (`EntityId::to_bits`) and restored under the same id, so
every reference in the queue and log stays valid. Sorting by it only makes the bytes
canonical; no rule ranks entities by it.

## Component kinds

A component is saved only if its kind is registered in the `ComponentRegistry`
(`abhelm-storage`), which `abhelm_sim::snapshot` fills once:

| Kind | Component | Value |
|---|---|---|
| `repeat_action` | `RepeatAction` | an action: `{ "wait": { "ticks": n } }` |
| `traits` | `Traits` | `{ "listed": { "<trait id>": level }, "expanded": { … } }`: the traits the holder's entry lists, and their cached expansion (Decision 0044-1). Restored as saved, not re-expanded |

A new component kind that must survive a save is registered there, and bumps `SAVE_VERSION`.
Version 2 (spec 0004 step 11a) added `traits` and the traits on `spawned`.

## Digest

`digest(&Snapshot)` is the 64-bit FNV-1a hash (the RNG stream key hash, Decision 0004-6) of the
snapshot's compact JSON. Field order is fixed by the types and every set is sorted, so equal
states digest equal. A test pins the digest of `Sim::new(7)`: a format change shows up there
and in every golden run.

## Limits
- Entity ids are restored, but not the storage's free list: a sim restored after despawns may
  give a later spawn a different id than the original run would. Nothing spawns during
  `advance` yet.
