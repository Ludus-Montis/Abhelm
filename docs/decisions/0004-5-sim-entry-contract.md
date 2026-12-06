# Decision 0004-5: The sim entry contract: seed in state, advance in place

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
The seed enters once, when a world is created, and is held in its state. `Sim::advance(&mut self, commands, until: StopCondition)` applies the commands and runs the scheduler in place until a stop condition holds: the controlled character needs a decision, a tick limit, or an auto-pause interrupt. It returns what happened as perceived output for the frontend. A run is an initial state plus a command script of `(Tick, Command)` pairs, so the same script on the same state gives the same end state. Clock modes (step, continuous) live outside the sim and are expressed as stop conditions.

## Rationale
This is `(state, commands, seed) → state` with the seed folded into the state, so a snapshot alone resumes a run exactly (`docs/design/03`, Determinism). Mutating in place avoids cloning the world on every step. Pattern: expected command pattern plus a step function.

## Alternatives

| Option | Reason rejected |
|---|---|
| Pure `fn step(&State, &[Command]) -> State` | Clones the world every step |
| Seed passed on every call | A snapshot alone couldn't resume a run |

## Consequences
Spec 0003 step 6 (the headless runner) builds on this contract. Foresight forks the state and advances the copy.
