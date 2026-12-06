# Decision 0002-10: Gate 2 is the owner's review, made with the per-PR showcase

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
The owner's PR review and merge is the qualitative verdict. To make that review possible without playing, every PR that changes the game gets a showcase: replays of each scenario as a PR comment and on the project's Pages site, as Breach does (https://ludus-montis.github.io/Breach/).

## Rationale
A separate qualitative log adds bookkeeping without adding judgement. A visual replay is what makes reviewing behaviour fast.

## Alternatives

| Option | Reason rejected |
|---|---|
| Per-change log file (kit default) | Bookkeeping the review already covers |

## Consequences
Infrastructure steps 7 and 8. Playtest notes per slice go to `docs/playtests/`.
