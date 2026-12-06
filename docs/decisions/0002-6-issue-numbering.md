# Decision 0002-6: Decisions and specs take their issue's number

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
A Decision or spec is numbered by the GitHub issue that raised it (`0042-slug.md`); several Decisions from one issue are `0042-1`, `0042-2`. Gaps are normal.

## Rationale
Issue numbers are unique, so there is no claiming race between parallel sessions and no numbers check. Breach's sequential numbering needed draft-PR claims and a CI check.

## Alternatives

| Option | Reason rejected |
|---|---|
| Sequential, check open PRs first | Still racy between sessions; needs a CI backstop |

## Consequences
Every Decision and spec starts from an issue.
