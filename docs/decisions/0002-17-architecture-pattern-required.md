# Decision 0002-17: Every step and PR names its architectural pattern

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Each spec step carries a `**Pattern:**` line, and each PR an `## Architecture` section, naming the pattern adopted (e.g. command, event sourcing, state machine, strategy, data-driven table), why it fits, and alternatives considered. 'None: a plain function' is valid when true.

## Rationale
Naming the pattern makes the design choice reviewable and keeps the codebase coherent across many agent sessions.

## Alternatives

| Option | Reason rejected |
|---|---|
| Leave it to code review | Implicit choices drift between sessions |

## Consequences
`pr-lint` checks that the section is filled (step 4); `rubric-judge` judges the fit.
