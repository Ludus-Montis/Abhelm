# Decision 0039-1: The api is the port; perception is its adapter

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #39
- **Authorised by:** owner (@SSidey), in the spec 0004 step 6 session; merging this PR authorises it
- **Supersedes:** none

## Decision
The crate layering is hexagonal (ports and adapters). `abhelm-api` is the port: it defines
what a frontend may say and hear (`Command`, `StopCondition`, `Advance`, `PerceivedView`,
`CommandScript`) and the `Port` trait that drives the world, and it depends on no truth
crate, only `abhelm-quantities`. `abhelm-perception` is the adapter: it depends on
`abhelm-sim` and `abhelm-api` and implements `Port` over the sim (`SimPort`), mapping port
commands to the sim's own and the sim's results to what the controlled character perceives.
The sim keeps its own truth-side command and stop types. Frontends still depend on
`abhelm-api` alone. `xtask arch-check` enforces the new allow-lists: `abhelm-api` →
quantities; `abhelm-perception` → sim, api, quantities.

## Rationale
Spec 0003 step 2 drew the layers as a stack that follows data on its way out: sim →
perception → api → frontend. That works for output only. A command flows the other way,
and step 6 found that no crate could see both the port's types and the sim's, so they
could not be mapped. It also pointed the dependency at the detail: the port is the stable
contract frontends rely on, and perception is the part that will change most. With the
port depending on nothing truth-side, no truth type can reach a frontend, not even through
a re-export, and `api-units` and the glossary check scan every port type, because every
port type is defined in `abhelm-api`. Pattern: ports and adapters (dependency inversion).

## Alternatives

| Option | Reason rejected |
|---|---|
| Define the contract types in the sim and re-export them up through perception and api | The port checks only scan `abhelm-api`'s own sources, so they would miss them; a later truth field (an `EntityId` target) would reach frontends with every check green; the first targeted command splits the types anyway |
| A separate bottom crate for the contract types, used by both sim and api | The sim and the port need different types once commands name targets (`EntityId` against a perceived handle), so one shared set does not last |
| Keep api → perception and map in perception | Perception cannot see the api's types, so it cannot map them |

## Consequences
- Something must build a `SimPort` and hand it to a frontend as a `dyn Port`, because a
  frontend can name neither. Spec 0003 step 6 (the headless runner) settles where that
  launcher lives.
- Each port type has a sim-side twin while the two agree (`Command`, `StopCondition`,
  `StopReason`, `Advance`). The glossary marks these terms as `both`.
- The port's errors say what a frontend can act on, not how the sim failed: a refused
  command is `NotAwaitingDecision`, a tick past the last is `PastLastTick`, and a broken sim
  invariant (an event logged before the last one) is `SimFault`, a bug, never bad input.
- Supersedes the layering line of spec 0003 step 2 and `docs/design/08` §2's sketch, which
  now point here.
