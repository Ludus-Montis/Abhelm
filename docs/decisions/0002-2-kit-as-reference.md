# Decision 0002-2: The AI-First Development Kit is a reference, not vendored

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
The kit is not copied into the repository. Each of its ideas is placed where it is best enforced: mechanical checks in CI, hooks and settings; sequencing and judgement in Claude Code infrastructure (a short CLAUDE.md, skills, agents, path-scoped rules); the reasoning in `docs/process/`.

## Rationale
A vendored kit is a second copy of rules that drifts from the project's own, and every agent pays to read it. Most of its rows can be mechanical for a Rust workspace.

## Alternatives

| Option | Reason rejected |
|---|---|
| Vendor whole as `dev_kit/` | Duplicates rules; generic text agents must re-interpret per project |
| Vendor trimmed | Still a second source of truth |

## Consequences
`docs/process/` is the project's own statement of the rules. Breach (which vendors the kit) is the reference implementation to port from.
