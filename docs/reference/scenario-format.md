# Scenario format

A scenario is a seed, the starting actors and a command script, run headless
(Decision 0026-1). Scenarios live in `scenarios/*.json`.

```json
{
  "seed": 7,
  "actors": [{ "creature": "grey_wolf" }, { "creature": "fiendish_wolf" }],
  "script": [{ "tick": 0, "command": { "wait": 6.0 } }],
  "last_tick": 6000
}
```

| Field | Meaning |
|---|---|
| `seed` | The run's seed; every keyed draw derives from it |
| `actors` | The starting actors, created in this order, each a content reference: `{ "creature": <creature id> }` (spec 0004 step 11a). Each spawns at tick 0 with its listed traits expanded (`Spawned` logs them) and waits its `wind_up` plus `recovery` again and again. An unknown id fails the run before anything spawns |
| `script` | The controlled character's commands, in tick order: `tick` (whole ticks, 1 ms each) and `command` (`{ "wait": <seconds> }`) |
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
