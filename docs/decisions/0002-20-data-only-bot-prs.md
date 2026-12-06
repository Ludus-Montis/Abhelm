# Decision 0002-20: Data-only bot PRs may merge themselves

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Workflows that only reflect data (priority-sync writing Priority into labels and spec `**Priority:**` lines; metrics history) may open PRs that merge themselves when their own check passes. No other PR merges without the owner.

## Rationale
The owner sets Priority on the Project; making them merge its echo adds no judgement. Breach uses the same exception for metrics.

## Alternatives

| Option | Reason rejected |
|---|---|
| Owner merges every bot PR | Pure bookkeeping in the review queue |

## Consequences
Each such workflow names its data-only path and has a required check that the PR touches nothing else.
