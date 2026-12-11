# 08 — Architecture Implications

**Status:** Core tech decided in design round 1 (Decisions 0004-1 to 0004-8; options in
`09`). The sim runs in the player's client: Decision 0344-3. This is the bridge to the infrastructure planning session.

These are the technical consequences of `01`–`07`. None of it fixes an engine
choice.

## 1. A headless simulation core
A pure Rust crate (or workspace of crates) with **no engine dependency**. It
contains:
- the world state, the scheduler and all the rules
- the **truth/belief split** (see `01`)
- a command interface in and a perception interface out

```
          Commands (move, attack, craft, ask…)
Frontend  ─────────────────────────────────▶  Sim core
(Godot /  ◀─────────────────────────────────  (truth + beliefs)
 glyph /     PerceivedView (beliefs only)
 headless)
```

## 2. Enforcing truth and belief at compile time
Split the crates so the frontend **cannot** import truth types. For example:
- `abhelm-sim` (truth and rules; internal)
- `abhelm-perception` (belief types; public)
- `abhelm-api` (commands plus a `PerceivedView`)

Since Decision 0039-1 the layering is hexagonal: `abhelm-api` is the port and depends on
no truth crate, and `abhelm-perception` is the adapter that implements it over the sim.

The frontend depends only on `abhelm-api`. "Never leak truth" then becomes a property
the compiler checks, not just a convention.

## 3. Determinism
- `(state, commands, seed) → state`
- Separate seeded RNG streams per system, so adding a system doesn't reshuffle the
  others' random numbers.
- Same-binary determinism is enough for single-player. Floating point across
  platforms is a later concern; avoid unordered iteration (`HashMap` order) in sim
  logic.

## 4. Scheduler
A priority queue keyed by the tick each actor is next ready. Clock drivers (step /
continuous) live in the frontend or an outer loop, not in the sim (see `03`).

## 5. ECS or not
Inside the sim, an ECS library (`bevy_ecs` standalone, or `hecs`) is a good fit for
many heterogeneous entities with composable components. Plain structs with arenas
are also viable for a turn-based sim. This decision is independent of the engine.

## 6. Data-driven content
Body plans, tissues, materials, creatures, patterns and cultures go in data files
(RON or TOML) from day one, validated at load time. Seeded per-world truths (see
`02`) come from data plus the seed.

## 7. Event log
An append-only log of meaningful world events. It drives:
- history and legends, and so NPC knowledge and books (see `06`)
- worn paths and other accumulated effects
- debugging and replays
- snapshots for time travel (see `07`)
- **devlog material:** stats and memorable emergent stories from test runs

## 8. Persistence
`serde` snapshots plus diffs for generated detail maps. Save format versioning from
the first save.

## 9. Frontends
| Frontend | Purpose |
|---|---|
| Glyph/TUI (e.g. `ratatui`) | Fastest path to H1; a permanent debug view |
| Godot via `gdext` | Main target. Strong UI tooling for journals, maps, inspect panels and minigames |
| Headless | Tests, balance scripts, **automated playtesting**, possibly by AI agents over the same command and perception API |

Bevy as the full engine is still viable (all Rust, no FFI boundary), but its UI
story and API churn count against it for a UI-heavy game. Decide in the planning
session. The core doesn't care.

Every frontend runs the sim in its own process: natively, or as WASM in a browser for a
web build. There is no game server (Decision 0344-3). CI packages every frontend for
Windows and Linux as a playable package (Decisions 0344-1, 0344-2).

## 10. Testing strategy
- Unit and property tests for rules (wound resolution, decay curves).
- **Golden runs:** a fixed seed and command script must produce a known end state.
- Scenario tests: "a character with no anatomy knowledge sees 'a huge lizard'".

## 11. Workflow
- `docs/decisions/`: short decision records once explorations settle.
- `devlog/`: an agent or command drafts entries from commits, decision records and
  event-log highlights, for the developer to edit into posts.
- CI: fmt, clippy, tests, golden runs.
