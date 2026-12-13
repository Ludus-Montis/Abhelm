# Scenario format

A scenario is a seed, a detail map, the controlled character's tile, the starting actors, the controlled character's knowledge
and a command script, run headless
(Decision 0026-1). Scenarios live in `scenarios/*.json`.

```json
{
  "seed": 7,
  "map": { "tile_size": 1.0, "rows": [["grass", "grass", "grass"]] },
  "character": { "position": { "x": 1, "y": 0 } },
  "actors": [
    { "creature": "grey_wolf", "position": { "x": 0, "y": 0 } },
    { "creature": "fiendish_wolf", "position": { "x": 2, "y": 0 } }
  ],
  "knowledge": [
    { "subject": "grey_wolf", "about": "recognition", "evidence": "seen" },
    { "subject": "grey_wolf", "about": { "trait": "fiendish" }, "evidence": "heard" }
  ],
  "script": [{ "tick": 0, "command": { "wait": 6.0 } }],
  "last_tick": 6000
}
```

| Field | Meaning |
|---|---|
| `seed` | The run's seed; every keyed draw derives from it |
| `map` | The detail map (Decision 0137-4): `tile_size`, the length of a tile's side in metres (positive), and `rows`, ground keys from content (`content/grounds/`), north row first, each row west to east, every row as long as the first. Ragged rows fail the load; a ground content lacks fails the run, naming it |
| `character` | The controlled character: `{ "position": { "x": <column>, "y": <row> } }`, on the same axes as an actor's (the owner, on #150; spec 0137 step 6a). Required: a missing position fails the load, naming `position`, and one off the map fails the load, naming the position. Sensing reads from this tile. Optional `sight_range`: how far it sees, in metres (spec 0137 step 8); left out, it is 0 and the character sees only its own tile. Optional `walking_pace`: how fast it walks, in metres per second (spec 0341 step 1); left out, it cannot step |
| `actors` | The starting actors, created in this order, each a content reference on a tile: `{ "creature": <creature id>, "position": { "x": <column>, "y": <row> } }` (spec 0004 step 11a, spec 0137 step 4); `x` counts from the west edge and `y` from the north edge, from 0. An actor off the map fails the load, naming its place in `actors`, its creature and its position. Each spawns at tick 0 with its listed traits expanded (`Spawned` logs them) and a copy of its creature's body plan and size as its `Body` component (`abhelm_sim::body`, Decision 0078-3; none if the entry names neither) and waits its `wind_up` plus `recovery` again and again. An unknown id fails the run before anything spawns |
| `knowledge` | Optional; the controlled character's held facts (Decision 0137-5, spec 0137 step 5), a list of `{ "subject", "about", "evidence" }`. `subject` is a creature, classification or ground key from content (a ground since spec 0341 step 5, Decision 0341-4); `about` is `"recognition"`, `{ "trait": <trait id> }` or `{ "part": <part kind> }` (`leg`, `tail`…); `evidence` is `"seen"` or `"heard"`. A subject, trait or part kind content lacks fails the run before anything spawns, naming it. A fact listed twice keeps its stronger evidence (`seen` over `heard`), so the list's order never matters. The facts become the character's `Knowledge` component (`abhelm_sim::mind`) |
| `shows` | Optional; the behaviours the scenario shows (spec 0275 step 2), a list of `NNNN/id` naming a behaviour in `specs/NNNN-*.md`. The showcase capture checks them against the recorded perceived view; the runner accepts the list and ignores it |
| `script` | The controlled character's commands, in tick order: `tick` (whole ticks, 1 ms each) and `command` (`{ "wait": <seconds> }`, or `{ "move": "<direction>" }` with `north`, `north_east`, `east`, `south_east`, `south`, `south_west`, `west`, `north_west`: one step, taking the tile size over the walking pace, ×√2 on a diagonal) |
| `last_tick` | The tick the run ends on |

Unknown fields are refused, and a duration shorter than a tick is an error.

## Running one
`cargo run -p abhelm-headless -- <scenario> [out]` loads `content/` from the working directory
(see `content-format.md`), runs the scenario to `last_tick` and
writes its run record to `out` (by default `target/scenarios/<name>/`):

| File | Holds |
|---|---|
| `snapshot.json` | The end state: the whole snapshot (Decision 0004-8) |
| `event-log.json` | The event log, in append order |
| `digest.txt` | The snapshot's digest, 16 hex digits; also printed |

## The harness
`crates/abhelm-scenario/tests/` runs every scenario three ways:
- **Golden run:** the end snapshot must match `tests/snapshots/golden__<name>.snap`
  (`insta`). A changed outcome fails it and shows the diff. Accept an intended change with
  `cargo insta review`, and say why in the PR.
- **Determinism digest:** the same scenario run twice must give the same digest.
- **Swapped-order trial:** with the actors created in reverse order, each actor must
  resolve on the same ticks.
