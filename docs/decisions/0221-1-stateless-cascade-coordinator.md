# Decision 0221-1: A stateless cascade coordinator, run by a fired task

> Superseded by Decision 0313-1 on 2026-12-10.

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #221
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
A cascade coordinator holds no state between runs. `/cascade #NNNN` (or `auto`) creates a
scheduled task with no schedule that starts a fresh session each time it is fired, with
the prompt `/cascade continue #C`, and writes its id on the record (**Coordinator task:**).
Each run reads the record, applies the step reports since the last run, starts the
ready steps, rewrites the body and ends. A step session reports by commenting on the
record and firing the task. The record is the only memory.

Starting a step is claimed first: a run comments `Starting step <id>` before
`create_session`, then re-reads the comments, and if an earlier `Starting step <id>` exists,
it doesn't start that step. Two runs fired together therefore start each step once,
whichever finishes first.

Side questions never go to a coordinator run: they go to a new session.

## Rationale
Long-lived coordinators reached 200–280K tokens and cost about $8.8 (cascade #137) to
$16 (cascade #58). Every report was dearer than the one before it. A fresh run reads only
the skill and the record. A task that is fired avoids the nesting a session-started
chain builds up, which ends at the depth limit.

## Alternatives

| Option | Reason rejected |
|---|---|
| Step sessions start the next coordinator with `create_session` | Each round nests one level deeper and hits the depth limit |
| Long-lived coordinator with a lower hand-off threshold | Context still grows between hand-offs; a soft threshold gets ignored |
| A GitHub Action as coordinator | Starting cloud sessions from CI is unproven; captured to explore separately |

## Consequences
The record body must hold everything a run needs (Ready, Running, claims, standing rules,
the task id). If a step session can't fire the task, it still comments on the record, and
the owner runs `/cascade continue #C`. The cascade skill's "summarised more than once
hands over" no longer applies to coordinators. This refines how Decision 0002-19's
coordinator runs, without changing what it does.
