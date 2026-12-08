# Decision 0002-12: Kit thresholds are enforced on the sim crates only

> Superseded by Decision 0093-1 on 2026-12-08.

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
90% coverage (overall and changed lines), 300-line files and 40-line functions are enforced on `abhelm-sim`, `abhelm-perception` and `abhelm-api`. Frontends, tools and spikes are reported but don't fail. Scaling benchmarks start once the scheduler exists (issue #6).

## Rationale
The sim is where correctness and agent-readability matter most; frontends and spikes churn.

## Alternatives

| Option | Reason rejected |
|---|---|
| Kit defaults everywhere | Fights throwaway spike and UI code |
| Advisory until H1 | Drift is cheapest to stop at the start |

## Consequences
A threshold change needs a Decision.
