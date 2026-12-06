# Decision 0002-9: Gate 1 metrics are computed in CI and posted on the PR

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
`xtask metrics` computes tests, coverage, warnings and size on each PR and on `main`, fails on regression, and posts one sticky PR comment. On merge, the values are kept as history for the site and the devlog. No committed progress-log file.

## Rationale
A step an agent can forget isn't a gate. A committed log causes merge conflicts between parallel PRs.

## Alternatives

| Option | Reason rejected |
|---|---|
| Committed log file per PR (kit default) | Conflicts between parallel PRs; relies on the agent running it |
| Drop Gate 1 | Loses the trend that catches slow drift |

## Consequences
Infrastructure step 3.
