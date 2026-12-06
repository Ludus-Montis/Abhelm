# Decision 0002-3: Agents open PRs; the owner merges

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Every change goes on a Conventional Branch and through a PR. The agent opens it and stops; the owner reviews and merges. Auto-merge is a later goal, enabled by a future Decision once AI review has earned trust (see `docs/process/workflow.md`, 'Path to auto-merge').

## Rationale
Whoever made a change is not a credible judge of whether it was good. Starting strict and loosening with evidence is cheaper than the reverse.

## Alternatives

| Option | Reason rejected |
|---|---|
| Auto-merge docs/chore on green now | No track record of AI review on this project yet |
| Auto-merge everything on green | Removes Gate 2 |

## Consequences
A ruleset on `main` (issue #7). Hooks deny merges and auto-merge from agents. Data-only bot PRs are the one exception (Decision 0002-20).
