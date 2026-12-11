# Decision 0002-4: Upcoming work and open questions are GitHub issues

> Superseded by Decision 0266-1 on 2026-12-11.

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Ideas, bugs, open questions and 'remind me when…' items are GitHub issues from day one. Questions carry the `question` label and a **Raise when** line. Only the owner closes an issue directly.

## Rationale
Issues are visible to every session and machine, link to PRs, and close when the PR that settles them merges.

## Alternatives

| Option | Reason rejected |
|---|---|
| An open-questions register file | Another file to keep in sync; no linking or closing on merge |

## Consequences
`/capture` and issue forms create them. `/triage` routes them. A later `github-sync` manages labels.
