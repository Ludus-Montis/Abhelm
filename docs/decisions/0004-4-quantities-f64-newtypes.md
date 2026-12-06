# Decision 0004-4: Physical quantities are f64 newtypes; time is integer ticks

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
SI quantities (`Metres`, `Kilograms`, `Seconds`, …) are `f64` newtypes (Decision 0009-2). Sim time is `Tick`/`Ticks` (`u64`, Decision 0004-3). The set grows on first use; each type gets a glossary entry in the PR that adds it. Reductions over many values run in a fixed order.

## Rationale
Same-binary determinism is enough for a single-player game (`docs/design/08` §3). Floats keep the physics maths (sqrt, trig) plain. Integer time keeps scheduling exact.

## Alternatives

| Option | Reason rejected |
|---|---|
| Fixed-point integers | Overflow care and clumsy maths everywhere, for cross-platform identity not yet needed |
| `uom` | Heavy compile times and generic-heavy errors |

## Consequences
Cross-platform replays or lockstep multiplayer would need a new Decision. Outcome code avoids non-associative parallel float reductions (Decision 0004-2).
