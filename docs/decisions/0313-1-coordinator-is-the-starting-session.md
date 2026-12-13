# Decision 0313-1: The cascade coordinator is the session that started it, woken by step messages

> Superseded by Decision 0410-1 on 2026-12-13.

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #313
- **Authorised by:** owner (@SSidey)
- **Supersedes:** Decision 0221-1

## Decision
The session that runs `/cascade #NNNN` (or `auto`) is the cascade's coordinator session.
Its link is on the record as **Coordinator session:**. There is no coordinator task.

A step session that ends in a cascade comments its report on the record, as now. Then it
reads **Coordinator session:** from the record at that moment and sends that session the
report with `send_message`. The message wakes the coordinator, which handles the report as a
coordinator run: it reads the record, applies the report, starts what is ready, and ends
its turn. The record stays the only state, and the earliest `Starting step <id>` comment
still decides who starts a step.

The coordinator session hands off once it has been summarised more than once. It starts a
new session with `/cascade continue #C`, rewrites **Coordinator session:** to the new link,
and ends. Reports sent after that rewrite go to the new session.

After sending its report, a step session checks that the coordinator ran. It waits up to
two minutes (a bounded `Monitor`, not a scheduled check-in) for **Last run:** to move past
its report comment. If it hasn't, the step comments `Coordinator did not run: <reason>` on
the record and stops. This catches a message that is delivered but does nothing.

## Rationale
Fresh sessions started by `create_trigger` have no repository, no GitHub access and no
session tools (#313), so every fired run of Decision 0221-1 ended having done nothing, and
cascades #293 and #312 stopped. A task can carry a repository only with a schedule or a
GitHub event, and no GitHub event narrows to one issue's comments. The starting session
already has the repository, GitHub access and `create_session`. Firing into it worked on #293
and #312.

Messaging the session directly needs no task. A hand-off then only rewrites one record
line, instead of deleting and recreating a task. Handing off on the second summary keeps
the context bounded, as `CLAUDE.md` already asks of every session. Decision 0313-2 keeps
each run small.

## Alternatives

| Option | Reason rejected |
|---|---|
| Fresh run per fired task (Decision 0221-1) | Fired sessions get no repository, GitHub or session tools |
| A coordinator task fired into the starting session (`persistent_session_id`, the #293 workaround) | Works, but every hand-off must recreate the task and its id; a direct message needs no task |
| A task with a repository and a schedule, fired by `fire_trigger` | Unproven: needs the owner to set it up on the task's page, and the session tools are unknown |
| Step sessions start the next steps themselves | Each round nests a level deeper and hits the depth limit |
| A GitHub Action as coordinator | Starting cloud sessions from CI is unproven (#226) |
| No bound on the coordinator's context | Returns to the $8.8–$16 long-lived coordinators of #137 and #58 |

## Consequences
The cascade and implement-step skills, and workflow "Build", drop the coordinator task
(`create_trigger`, `fire_trigger`, `delete_trigger`) and the rule "never `send_message`".
Decision 0221-2 stands. Its one-shot resume on the usage limit now wakes the coordinator
session with `send_later`, since there is no task to fire. That resume is the only
scheduled wake. The claim on `Starting step` and the rule that side questions go to a new
session are kept from 0221-1. If the coordinator session is gone, the owner runs
`/cascade continue #C` in a new session, which rewrites **Coordinator session:**.
