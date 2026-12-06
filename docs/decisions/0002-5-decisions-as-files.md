# Decision 0002-5: Decisions are append-only files linked to issues

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Settled design and process choices are recorded as one file each in `docs/decisions/`, from the template in `docs/decisions/README.md`. A Decision is never edited: a change is a new, owner-authorised Decision that supersedes it, and the old one gets only a `Superseded by` line. `INDEX.md` lists every Decision.

## Rationale
Files are readable offline by every agent and linkable from devlog posts. Append-only keeps the rationale intact under pressure to 'just fix' something.

## Alternatives

| Option | Reason rejected |
|---|---|
| Decisions as closed issues | Hard to keep append-only; agents read them through the API |
| One ledger file | Grows into the giant spec Breach agents must navigate by line number |
| Discussions | Same problems as issues |

## Consequences
`xtask decisions` (infrastructure step 4) checks append-only and regenerates the index; until then the index is kept by hand.
