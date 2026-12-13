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
| `detail_map` | The detail map (Decision 0137-4): `{ "tile_size": <metres>, "rows": [[<ground key>, …], …] }`, north row first, each row west to east. The occupancy index is not saved: it is rebuilt from the `tile_position` components on restore, and a position off the map is refused |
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
| `dead` | `Dead` | `true`: the body has died (Decision 0341-5, spec 0341 step 8) |
| `knowledge` | `Knowledge` | a list of held facts, by subject then aspect: `{ "subject": "<key>", "aspect": "recognition" \| { "trait": "<id>" } \| { "part": "<kind>" }, "evidence": "heard" \| "seen" }` (Decision 0137-5). A mind holding no facts has no component |
| `posture` | `Posture` | `"lying"` (or `"standing"`); a body with no component stands (spec 0341 step 8) |
| `repeat_action` | `RepeatAction` | an action: `{ "wait": { "ticks": n } }` |
| `underway` | `Underway` | an action, as `repeat_action`; a step is `{ "step": { "direction": "east" } }` (spec 0341 step 1), a slay `{ "slay": { "target": <entity id> \| null } }` (step 8) |
| `walking_pace` | `WalkingPace` | metres per second, a number (spec 0341 step 1) |
| `tile_position` | `TilePosition` | `{ "x", "y" }`: the tile the entity is on (Decision 0137-4) |
| `traits` | `Traits` | `{ "listed": { "<trait id>": level }, "expanded": { … } }`: the traits the holder's entry lists, and their cached expansion (Decision 0044-1). Restored as saved, not re-expanded |

A new component kind that must survive a save is registered there, and bumps `SAVE_VERSION`.
Version 2 (spec 0004 step 11a) added `traits` and the traits on `spawned`. Version 3 (spec
0137 step 4) added `detail_map` and `tile_position`. Version 4 (spec 0137 step 5) added
`knowledge`. Version 5 added `body`. Version 6 (spec 0341 step 1) added `underway`, `walking_pace`
and the `step` action. Version 7 (spec 0341 step 8) added `dead`, `posture` and the `slay`
action.

## Digest

`digest(&Snapshot)` is the 64-bit FNV-1a hash (the RNG stream key hash, Decision 0004-6) of the
snapshot's compact JSON. Field order is fixed by the types and every set is sorted, so equal
states digest equal. A test pins the digest of `Sim::new(7)`: a format change shows up there
and in every golden run.

## Limits
- Entity ids are restored, but not the storage's free list: a sim restored after despawns may
  give a later spawn a different id than the original run would. Nothing spawns during
  `advance` yet.
