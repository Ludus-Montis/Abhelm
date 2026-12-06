# Decision 0002-18: Related repositories are read-only references

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
`Ludus-Montis/world-building` (lore; Erden) and `Ludus-Montis/Abbrew` (TTRPG stats) are read-only references. Design sessions may attach them read-only. Anything adopted is copied into Abhelm through a Decision; neither is a build dependency.

## Rationale
Keeps Abhelm buildable and reviewable on its own, while letting design draw on existing work.

## Alternatives

| Option | Reason rejected |
|---|---|
| A lore sync pipeline | Premature before H2 needs the setting |
| Ignore | Loses useful context |

## Consequences
CLAUDE.md names them.
