# Decision 0002-16: AI review runs both in session and in CI

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
The implementing session runs `step-reviewer` and `rubric-judge` before marking a PR ready. CI also runs `claude-code-action` for an independent review, and `@claude` on issues and PRs.

## Rationale
Two independent reviews build the track record needed before any auto-merge Decision.

## Alternatives

| Option | Reason rejected |
|---|---|
| In-session only | Not independent of the implementing session |
| CI only | Catches problems later and costs a CI round-trip |

## Consequences
The owner installs the Claude GitHub App and adds its secret (issue #7). Infrastructure step 10.
