# Decision 0002-7: Specs are files; their steps are synced to issues

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
A buildable spec is `specs/NNNN-slug.md` (format in `specs/README.md`). A `github-sync` workflow, ported from Breach (infrastructure step 5), makes a milestone, a parent issue and a sub-issue per step. A step's PR closes its issue.

## Rationale
Agents read the spec offline as one document; the issues give the owner a board and close automatically.

## Alternatives

| Option | Reason rejected |
|---|---|
| Issues are the spec | History lives in issue edits; agents read specs through the API |
| Issues now, specs later | Two conventions to migrate between |

## Consequences
Until step 5 lands, steps are started by spec and step number.
