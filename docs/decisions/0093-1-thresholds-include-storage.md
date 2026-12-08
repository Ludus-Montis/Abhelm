# Decision 0093-1: Kit thresholds are enforced on the sim crates, storage included

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #93
- **Authorised by:** owner (@SSidey), after PR #61
- **Supersedes:** Decision 0002-12

## Decision
90% coverage (overall and changed lines), 300-line files and 40-line functions are enforced on `abhelm-sim`, `abhelm-storage`, `abhelm-perception` and `abhelm-api`. Frontends, tools and spikes are reported but don't fail. Scaling benchmarks start once the scheduler exists (issue #6).

## Rationale
`abhelm-storage` (Decision 0004-1) holds truth for the sim, and it already carries the sim's strict lint table. Its coverage should be held to the same line, so that a drop fails the PR rather than being only reported. The reasons of Decision 0002-12 stand: the sim is where correctness and agent-readability matter most, and frontends and spikes churn.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep storage reported only | A crate every rule depends on could lose coverage silently |
| Kit defaults everywhere | Fights throwaway spike and UI code (as in 0002-12) |

## Consequences
- `xtask` lists `crates/abhelm-storage` in `size_check::ENFORCED`, which coverage shares.
- A new truth-side crate joins the list by a Decision like this one.
- A threshold change needs a Decision.
