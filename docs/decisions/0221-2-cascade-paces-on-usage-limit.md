# Decision 0221-2: A cascade paces itself on the usage limit instead of a cap

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #221
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
A cascade still starts every ready step at once (Decision 0002-19: no cap). When
`create_session` is refused because the account's usage limit is reached, the run leaves
the refused steps under **Ready**, sets State to `paused on usage limit until <time>`, and
creates one one-shot task that fires the coordinator task at that time. The time is the
reset time the refusal names, or five hours later if it names none. It never retries in a
loop. Nothing else changes: running steps carry on.

## Rationale
The point of a cascade is output while the owner is away. With no cap and no pacing,
4–5 sessions used up the 5-hour window, and everything after that failed until the owner
came back (`Cascade continue #10`, 03:51 on 2026-12-10). A cap spends less of the window
but leaves capacity unused. Pacing uses all of it and resumes on its own.

## Alternatives

| Option | Reason rejected |
|---|---|
| Fixed cap of 2 or 3 | Slower whenever the window has room |
| Owner-set cap per cascade | Not wanted now; a standing rule can add one later |
| Cap by time of day | Needs the window and time zone known in advance; hard to follow |

## Consequences
The one-shot resume is the cascade's single scheduled wake, and it has a reason: a known
refusal, not a fallback check-in. The `paused on usage limit` state maps to Next on the
Project like `paused`.
