# Decision 0410-1: GitHub reports a step's merge; the step declares its deviation when its PR is ready

- **Status:** accepted
- **Date:** 2026-12-13
- **Issue:** #410
- **Authorised by:** owner (@SSidey)
- **Supersedes:** Decision 0313-1

## Decision
A cascade step's report has two parts, and neither one waits for the end of the step
session.

- **Ready report.** The step session posts it on the cascade record when its PR is ready,
  in the same turn, just before it calls `ready_for_review` and before it subscribes to the
  PR:
  `Step <id>: ready | blocked | failed — <PR link> — touched outside: <paths or none> — Deviation: <none or what changed>`.
  The session wakes nobody. It never sends `send_message` or `fire_trigger`, and it does
  not wait to see whether the coordinator ran.
- **Merge report.** A GitHub workflow posts it on the record when a step PR closes:
  `Step <id>: merged — <PR link>` or `Step <id>: closed unmerged — <PR link>`. It finds the
  step issue from the PR's `Closes #N`, and finds the record as the open `cascade` issue
  blocked by that step issue.

Every coordinator run **reconciles** before it acts. A Running step with no report is
read from facts: a merged PR counts as its merge report, and a ready PR, or a completed
session with an open PR, counts as a ready report with `Deviation: not declared`, which
the run notes on the record. A lost comment then costs at most the time until the next
wake.

The rest of Decision 0313-1 stays. The coordinator is the session that started the
cascade, and its link is on the record as **Coordinator session:**. It hands off once it
has been summarised more than once, by starting `/cascade continue #C` and rewriting that
line. Decision 0410-2 says what wakes it.

## Rationale
In cascade #386 (spec 0341), the sessions for steps 2 and 4 got their PRs merged, but
neither posted a report or woke the coordinator. Steps 3, 5 and 8 sat ready for two days
(#410). `implement-step` puts the report in its last section, after the session subscribes
to the PR and waits for CI. The turn ends at the subscription, and no later wake reliably
reaches the report. A session's last job, at the end of a turn that waits on something
else, can't be relied on.

The PR being marked ready is a moment every step reaches in a turn it is still running.
A merge is a GitHub fact that no session has to remember. Only the step session knows
whether the owner steered it (Decision 0313-2), so the deviation stays its own to declare.
It declares it at the first point where it is sure to be awake.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep the report at the end of the session, made louder (Decision 0313-1) | Still depends on a wake reaching the session after CI; that is what failed in #386 |
| Report at PR-ready and again at the end | Two coordinator wakes per step, and the second is the unreliable one |
| GitHub reports everything; the step says nothing | Loses the deviation, which only the step knows (Decision 0313-2) |
| The step waits up to two minutes to check that the coordinator ran (Decision 0313-1) | Costs every step a wait, and does nothing when the step never gets to report |

## Consequences
`implement-step` posts the ready report before `ready_for_review` and drops the report from
its "Stop" section. A new workflow (`cascade-report`) posts merge reports. The cascade
skill reconciles on every run. The record's report format gains `ready` and `merged`.
Decision 0313-2 stands: its `Deviation:` line now belongs to the ready report.
Decisions 0221-2 and 0221-3 stand, and the usage-limit resume is one `send_later` into the
coordinator session, as 0313-1 had it. The step's `send_message` and its two-minute check
from 0313-1 are gone.
