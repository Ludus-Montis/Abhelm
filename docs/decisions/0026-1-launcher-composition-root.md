# Decision 0026-1: A launcher crate is the composition root; only a frontend's binary names it

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #26
- **Authorised by:** owner (@SSidey), answering the block on #26 (relayed by the cascade coordinator, 2026-12-08); merging this PR authorises it
- **Supersedes:** none

## Decision
The launcher, which builds a `SimPort` and hands a frontend a `dyn Port` (the open
consequence of Decision 0039-1), is a crate of its own: `abhelm-scenario`, the composition
root. It loads a scenario, builds the `Sim` with its starting actors, puts it behind the
port, runs the command script through `dyn Port`, and returns a `RunRecord` (end snapshot,
digest, each actor's resolutions). It may depend on sim, perception, api and quantities.

`xtask arch-check` gets a third role, *launcher*. A frontend package may depend on a launcher,
but only its binary targets' root files may name it. Every other file in the frontend
(library, modules, tests) that names a launcher fails the check. `abhelm-headless` keeps its
name and its place in `frontends/`, so `cargo run -p abhelm-headless -- <scenario>`
(Decision 0076-1) holds.

Until content spawns actors, a scenario is interim JSON:
`{ seed, actors: [{ wait: <seconds> }], script: [{ tick, command }], last_tick }`.
`actors` become content references once spawning from content lands (spec 0004 step 11).

## Rationale
The golden runs, the determinism digest and the swapped-order trial compare truth (the end
snapshot and the event log). A frontend must never see truth (Decisions 0002-1, 0039-1). Putting the
wiring in one composition root keeps the truth-side work out of the frontend's own code,
while the binary stays the thing a person runs. Cargo declares dependencies per package,
not per target, so the check reads source files: only a binary's root file may name the
launcher. Pattern: composition root (ports and adapters).

## Alternatives

| Option | Reason rejected |
|---|---|
| Move `abhelm-headless` out of `frontends/` as a harness | The glossary and design 08 call headless a frontend; automated playtesting over the port would then sit beside truth |
| The port exposes a run record (`Port::record()`) | Truth would cross the port, against Decisions 0002-1 and 0039-1 |
| Split each frontend into a thin binary package and a library package | Twice the packages for every frontend, for a rule a source check enforces |

## Consequences
- `abhelm-headless` no longer depends on `abhelm-api`: it holds no frontend code yet, only
  the launcher call. A frontend that presents perceived views (glyph, spec 0003 step 7)
  takes the `dyn Port` from its launcher in `main` and passes it on.
- A binary's submodules may not name the launcher, only its root file.
- Spec 0004 step 11 replaces `actors` with content references and keeps the rest of the format.
