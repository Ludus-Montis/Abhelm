---
spec_type: policy
issue: 313
status: draft
---

# Spec 0313: A cascade that keeps going, coordinated by the session that started it

Cascades #293 and #312 stopped. The sessions the coordinator task started had no
repository, GitHub access or session tools (#313). The coordinator is now the session that
started the cascade. Step sessions message it, and it hands off once summarised more than
once (Decision 0313-1). It plans the cascade at the start, and a report without deviation
takes the fast path (Decision 0313-2).

## Pre-mortem
- **Regret in a month:** the coordinator session's context bloats back to the $8.8–$16
  coordinators of #137 and #58; cascades stall silently again, as #293 and #312 did; the
  owner ends up being the coordinator, running `/cascade continue` by hand.
- **Riskiest assumption:** that a starting session receiving every report stays affordable,
  given the fast path and a hand-off on the second summary.
- **Cheapest test:** cascade #312, already coordinated by its starting session (the #293
  workaround). When it ends, note on #313 its coordinator session's cost and how many times
  it was summarised. Compare with #137 (about $8.8) and #58 (about $16). No new step is
  needed.

## Context
- Issue #313, and the owner's comment on it: a task can carry a repository only with a
  schedule or a GitHub event, and no GitHub event narrows to one issue's comments.
- Decision 0221-1 (now superseded), 0221-2 (pacing, kept), 0221-3 (stacking, kept), 0002-19
  (cascade, no cap). `.claude/skills/cascade/SKILL.md`,
  `.claude/skills/implement-step/SKILL.md`, `docs/process/workflow.md` ("Build").
- A GitHub Action coordinator stays open as #226.
- The owner's view of a deviation: context they gave in a step session that changes the
  direction, which the cascade doesn't otherwise hear about.

## Decisions
- [0313-1](../docs/decisions/0313-1-coordinator-is-the-starting-session.md): the
  coordinator is the starting session, woken by step messages, hands off on the second
  summary, and a step checks that the coordinator ran.
- [0313-2](../docs/decisions/0313-2-cascade-plan-and-deviation.md): a cascade plan at
  the start; a report without deviation takes the fast path.

Qualitative checks (process, no sim code): every rule applies to every step and every
cascade, with no special cases. Start order doesn't matter, because a start is still
claimed by the earliest `Starting step` comment. Work is bounded: a fast-path run reads
the record and starts at most the planned steps, a step waits at most two minutes for
**Last run:**, and the coordinator's context is bounded by the hand-off. No truth/belief
surface is involved.

## Steps

### Step 1: The coordinator session, woken by step messages
**Needs:** none
**Touches:** `.claude/skills/cascade/SKILL.md`, `.claude/skills/implement-step/SKILL.md`, `docs/process/workflow.md`
**Pattern:** Long-lived worker over an external store, woken by messages, with a bounded
lifetime (a hand-off on the second summary). The record stays the state, so a new session
resumes from it. Why: the starting session is the only one with the repository, GitHub
access and the session tools. Alternatives: a fresh run per fired task (fired sessions lack
the tools); a task fired into the starting session (every hand-off must recreate the task);
steps start the next steps (depth limit); a CI coordinator (#226, unproven).
**Priority:** P0
**Commit type:** chore

Scenarios:
- Given `/cascade #NNNN`, when it starts, then it writes **Coordinator session:** `<its own
  session link>` on the record (no **Coordinator task:**, no `create_trigger`), starts the
  ready steps and ends its turn.
- Given a step session ending in a cascade, when it reports, then it comments on the record,
  reads **Coordinator session:** from the record at that moment, and sends that session the
  report with `send_message` (no `fire_trigger`).
- Given the report was sent, then the step waits up to two minutes with a bounded `Monitor`
  for **Last run:** to move past its report comment. If it doesn't, the step comments
  `Coordinator did not run: <reason>` on the record and stops. A failed `send_message` is
  reported the same way.
- Given the coordinator session receives a report, then it runs as a fired run does today:
  it reads the record and the comments since **Last run:**, applies them, starts what is
  ready, updates **Last run:** and ends its turn without waiting.
- Given the coordinator session has been summarised more than once, then on its next run it
  starts a new session with `Run the cascade skill with these arguments: /cascade continue
  #C`, rewrites **Coordinator session:** to that session's link, and ends.
- Given `/cascade continue #C` run in a new session (a hand-off, or the owner's), then it
  rewrites **Coordinator session:** to itself before doing anything else.
- Given `create_session` is refused for the usage limit, then the resume is one `send_later`
  into the coordinator session at the reset time (Decision 0221-2), not a fired task.
- Given the cascade is done or stopped, then there is no task to delete; any pending resume
  is cancelled with `delete_trigger` on its id.
- Given cascades #293 and #312, which still have a **Coordinator task:**, then a run that
  finds that line replaces it with **Coordinator session:** and deletes the task.

Done when: the cascade and implement-step skills and workflow "Build" say the above;
"never `send_message`", `fire_trigger` and the coordinator task are gone from them; and
`ci/followups/test_conventions.py`, `ci/github/test_pr_filing.py` and
`ci/github/test_cascade_status.py` still pass.

### Step 2: The cascade plan and the fast path
**Needs:** step 1
**Touches:** `.claude/skills/cascade/SKILL.md`, `.claude/skills/implement-step/SKILL.md`, `docs/process/workflow.md`
**Pattern:** Plan, then execute by exception (a precomputed plan advanced by confirmations,
replanned only when an event says the world differs). Why: most reports confirm the plan,
so a long-lived coordinator spends a few lines on each, and the owner's in-session steering
reaches the cascade. Alternatives: recompute Ready on every report (dearer now that runs
share a session); the coordinator infers deviation from PR facts (misses the owner's
context, which only the step session saw).
**Priority:** P1
**Commit type:** chore

Scenarios:
- Given `/cascade #NNNN`, when it starts, then it writes **Plan:** on the record: every step
  in run order, each with its base and what it waits on, checking Touches overlap and
  stacking (Decision 0221-3) once. In auto mode, the plan holds the steps picked so far.
- Given a step session, when it reports, then its comment has a `Deviation:` line: `none`,
  or what changed. Blocked, failed, or context someone gave in the session that changes the
  direction the spec or plan expected is a deviation. The step says briefly what that
  context was.
- Given a report with `Deviation: none`, then the coordinator moves the step to Done and
  starts the planned steps whose waits are now met, reading only the record.
- Given a report with a deviation, then the coordinator checks the later planned steps
  against it. If the spec still holds, it rewrites the plan and goes on. Otherwise, it sets
  State to `paused` and lists the question under **Waiting on the owner**.
- Given a blocked or failed report, then the coordinator pauses as today (it is a deviation
  that always needs the owner).

Done when: the cascade and implement-step skills and workflow "Build" say the above, the
record template has **Plan:**, the report format has `Deviation:`, and
`ci/followups/test_conventions.py` and `ci/github/test_cascade_status.py` still pass.
