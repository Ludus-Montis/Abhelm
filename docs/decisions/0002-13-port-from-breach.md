# Decision 0002-13: Breach's agent tooling is ported at bootstrap

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey), infrastructure planning interview
- **Supersedes:** none

## Decision
Abhelm ports and adapts Breach's skills (run-phase as implement-step, handoff, cascade, find-decision, design-check folded into design-round), agents (step-reviewer, rubric-judge), guard hooks and deny list, github-sync and project-status.

## Rationale
Breach has already paid for these lessons. Adaptation: Abhelm's cloud sessions write to GitHub through the REST API from the gh CLI, so the GitHub guard hook denies the owner's actions by endpoint instead of denying all writes.

## Alternatives

| Option | Reason rejected |
|---|---|
| Build from the kit alone | Re-learns what Breach already learned |

## Consequences
The workflow-only parts land in the bootstrap PR; CI ports land as infrastructure steps.
