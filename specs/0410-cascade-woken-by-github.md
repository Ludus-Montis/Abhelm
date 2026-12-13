---
spec_type: hybrid
issue: 410
status: draft
---

# Spec 0410: A cascade woken by GitHub, not by its step sessions

In cascade #386, the sessions for steps 2 and 4 got their PRs merged without posting a
report or waking the coordinator. The cascade stalled for two days (#410). With this spec,
a step declares its deviation when its PR is ready, GitHub reports the merge (Decision
0410-1), and GitHub events wake the coordinator session through a carrier a spike picks
(Decision 0410-2). It also builds spec 0313, which was never built: the coordinator
session, the plan and the fast path.

## Pre-mortem
- **Regret in a month:** we patched when the report is posted but still relied on the step
  session to wake the coordinator, so one missed message stalls the cascade again.
- **Riskiest assumption:** that a session can be relied on to do its last job at the end of
  a turn that waits on CI. This spec stops relying on it: only a GitHub fact or an event
  moves the cascade on.
- **Cheapest test:** step 1, a spike that wakes a coordinator-like session from a real PR
  event through each carrier, before any skill changes.

## Context
**The player can now:** nothing new; this is a process spec. The owner can now leave a
cascade running without looking in to unstick it.

- Issue #410: the stall in #386, its cause (`implement-step` reports in "Stop", after the
  PR subscription), and the cost concern. Cost is left for a later round: #413.
- Spec 0313 and its step issues #331 and #332, never built, are folded into steps 3 and 4.
  Decision 0313-2 stands. Decision 0313-1 is superseded by 0410-1, which keeps the
  coordinator session and its hand-off.
- Decisions 0221-2 (pacing on the usage limit) and 0221-3 (stacking) stand. #226 (a GitHub
  Action as the coordinator) is the fallback if the spike finds no carrier. #388 (held
  sessions, duplicate records) stays separate.
- `.claude/skills/cascade/SKILL.md`, `.claude/skills/implement-step/SKILL.md`,
  `docs/process/workflow.md` ("Build"), `.github/workflows/cascade-status.yml` and
  `ci/github/cascade_status.py` (the pattern to follow for a workflow backed by a tested
  script).

## Decisions
- [0410-1](../docs/decisions/0410-1-github-reports-step-merges.md): the step posts a ready
  report with its deviation before marking the PR ready, a workflow posts the merge report,
  and every coordinator run reconciles from facts. Supersedes 0313-1, whose coordinator
  session and hand-off it keeps.
- [0410-2](../docs/decisions/0410-2-github-wakes-the-coordinator.md): PR ready and closed
  events wake the coordinator. The carrier is a GitHub-event task fired into the
  coordinator session or a cascade inbox PR, whichever the spike shows works.
- [0313-2](../docs/decisions/0313-2-cascade-plan-and-deviation.md) (kept): the cascade plan
  and the fast path.

Qualitative checks (process, no sim code). Every rule applies to every step of every
cascade: no step is special, and a step with no issue is reported from its PR's
`Closes #N` like any other. Order independence: wakes may arrive in any order or twice.
Each run reconciles from the record and PR facts, and the earliest `Starting step <id>`
comment still claims a start, so a duplicate or reordered wake changes nothing. Bounded
work: one wake per ready event and one per close event for each step PR. A fast-path run
reads only the record, and reconciliation reads one PR per Running step. A wake for a PR
outside every running cascade ends in one line. No truth/belief surface is involved.

## Behaviours
None: a process spec with no showcase scenario, like spec 0313. Step 5's trial cascade
plays the part of a showcase.

## Steps

### Step 1: Spike: which carrier wakes the coordinator session
**Needs:** none
**Touches:** `specs/0410-cascade-woken-by-github.md` (a "Spike result" section)
**Pattern:** Spike (a throwaway experiment that answers one question before the build
depends on it). Why: both carriers in Decision 0410-2 are unproven, and steps 3 and 5
depend on the answer. Alternatives: pick one and build (the owner chose to test first);
build both (twice the work, with one thrown away).
**Priority:** P0
**Commit type:** docs

Scenarios:
- Given a stand-in coordinator session and a throwaway draft PR, when a GitHub-event task
  on `pull_request` (ready_for_review, closed), set up by the owner on the task's page and
  given that session as `persistent_session_id`, sees the PR marked ready and then closed,
  then the spike records whether each event woke that session, how long the wake took, and
  whether the woken turn had the repository, `gh api` and `create_session`.
- Given the stand-in session subscribed to a second draft PR (the inbox), when a workflow
  run, or a `github-actions` comment, posts on that PR, then the spike records whether the
  bot comment woke the session and how long it took.
- Given both results, then the "Spike result" section names the carrier (the task if both
  work), the evidence (session links, times), and the setup the owner does once. If
  neither works, it says so, step 5 waits, and the session runs `/capture` for a new design
  round (#226).
- Given the spike ends, then its throwaway PRs are closed unmerged and its task deleted.

Done when: spec 0410 has a "Spike result" section naming the carrier with evidence. No
code; the throwaway PRs are closed.

### Spike result
**Carrier: the cascade inbox PR (option 2).** Evidence, 2026-12-13, stand-in session
`session_011AyPi23KYvABAB6eBZA1M3`, throwaway draft PR #421:
- The stand-in called `subscribe_pr_activity` on #421 at 17:23:51Z. It was then woken by a
  `check_run.completed` event (17:24:01Z), and by an `issue_comment.created` event from
  `github-actions[bot]` (comment posted 17:25:47Z, session read it at 17:25:51Z: about 4
  seconds).
- The woken turns had the repository, `gh api` (REST) and `create_session`.
- A bot comment posted before the subscription (17:23:43Z) did not wake the session, as
  expected: step 3 must subscribe before the first report is posted.
- The owner closed #421 unmerged, and a `pull_request.closed` event woke the stand-in at
  17:27:02Z. The harness then unsubscribed it, so a closed PR ends the subscription and
  needs no `unsubscribe_pr_activity` call. The inbox PR is closed by the owner or at the
  cascade's end, so the coordinator's last wake is the close.
- No task was ever created, so none needed deleting. The owner agreed in this session to
  run the inbox half only, after seeing that option 1 is manual per cascade.
- Option 1 (a GitHub-event task into the coordinator session) was **not tested**. Its
  setup is by hand on the task's page, and a task fires into one fixed session, so each
  cascade would need its own task or a re-point. That is manual work per cascade, so it
  is not the default carrier. Decision 0410-2 needs no new Decision: option 2 is the
  carrier that works.
- Owner setup, once: none for option 2. The cascade skill opens and closes the inbox PR.

### Step 2: The merge report, posted by a workflow
**Needs:** none
**Touches:** `.github/workflows/cascade-report.yml`, `ci/github/cascade_report.py`,
`ci/github/test_cascade_report.py`, `ci/github/README.md`
**Pattern:** Event-driven projector (a stateless handler that turns one GitHub event into
one record comment), as `cascade-status` does for the record's State. Why: a merge is a
fact GitHub already has, so no session needs to remember it. Alternatives: the step
session reports at the end (#410's failure); the coordinator polls PRs (a scheduled check,
which `CLAUDE.md` forbids).
**Priority:** P0
**Commit type:** feat

Scenarios:
- Given a PR whose body has `Closes #N`, where #N is a step issue that blocks an open issue
  labelled `cascade`, when the PR is merged, then the workflow comments
  `Step <id>: merged — <PR link>` on that record. `<id>` comes from the step issue's sync
  marker.
- Given the same PR closed without merging, then it comments
  `Step <id>: closed unmerged — <PR link>`.
- Given a PR that closes no step issue, or a step issue that blocks no open cascade record,
  then the workflow comments nothing and passes.
- Given a step issue blocking two open records (#388's duplicates), then it comments on
  each.
- Given the workflow runs twice for one event, then the second run finds its comment and
  posts nothing.
- Given `ready_for_review`, then the workflow posts no record comment. Step 3 adds the
  inbox comment if the spike picks the inbox.

Done when: `ci/github/test_cascade_report.py` goes red to green against `fake_client.py`.

### Step 3: The coordinator session, woken by GitHub
**Needs:** step 1, step 2
**Note (from step 2):** the merge report's `<id>` is the sync marker's part after the spec
number (`0410-2` is `2`); the coordinator matches `Step <id>:` comments by that form.
**Touches:** `.claude/skills/cascade/SKILL.md`, `docs/process/workflow.md`, and, if the
spike picks the inbox, `.github/workflows/cascade-report.yml` and
`ci/github/cascade_report.py` with its test
**Pattern:** Long-lived worker over an external store, woken by external events, with a
bounded lifetime (a hand-off on the second summary). The record stays the state, and a
reconcile step makes every wake idempotent. Why: the starting session is the one with the
tools (#313), and GitHub events don't depend on a step remembering. Alternatives: a fresh
run per fired task (no tools, Decision 0221-1); woken by step messages (Decision 0313-1,
failed in #410); a CI coordinator (#226, unproven).
**Priority:** P0
**Commit type:** chore

Scenarios:
- Given `/cascade #NNNN`, when it starts, then it writes **Coordinator session:**
  `<its own link>` on the record, sets up the carrier the spike chose (the task with this
  session as `persistent_session_id`, or the inbox PR, subscribed), writes it on the record
  as **Wake:** `<task id or inbox PR link>`, starts the ready steps and ends its turn.
- Given a wake, when the coordinator runs, then it first reconciles each Running step with
  no report since **Last run:**: a merged PR is its merge report, and a ready PR or a
  completed session with an open PR is a ready report with `Deviation: not declared`, noted
  on the record. Then it applies the reports, starts what is ready, updates **Last run:**
  and ends without waiting.
- Given a wake for a PR that belongs to no Running step, then the run ends in one line.
- Given the coordinator session has been summarised more than once, then on its next run it
  starts a new session with `Run the cascade skill with these arguments: /cascade continue
  #C`, rewrites **Coordinator session:** (and, under the task carrier, repoints the task's
  `persistent_session_id`, or, under the inbox carrier, the new session subscribes and the
  old one unsubscribes), and ends.
- Given `/cascade continue #C` in a new session, then it rewrites **Coordinator session:**
  and takes over **Wake:** before doing anything else.
- Given the usage limit refuses `create_session`, then the resume is one `send_later` into
  the coordinator session at the reset time (Decision 0221-2).
- Given the cascade is done or stopped, then it tears down **Wake:** (deletes the task, or
  unsubscribes, and the `cascade-inbox` workflow closes the inbox PR once State is `done`,
  since an agent may not close a PR) and cancels any pending resume.
- Given a record that still has **Coordinator task:** (#293, #312, #386), then the next run
  replaces it with **Coordinator session:** and **Wake:**, and deletes the old task.
- Given workflow "Build" and the session table, then they describe the coordinator session
  and its wake, not a fresh run per fired task.

Done when: the cascade skill and workflow "Build" say the above; `fire_trigger` from step
sessions and the "fresh run per fired task" text are gone; `ci/github/test_cascade_status.py`
and `ci/followups/test_conventions.py` still pass (and `test_cascade_report.py`, if the
inbox was added).

### Step 4: The ready report, the plan and the fast path
**Needs:** step 3
**Touches:** `.claude/skills/implement-step/SKILL.md`, `.claude/skills/cascade/SKILL.md`,
`docs/process/workflow.md`
**Pattern:** Plan, then execute by exception (Decision 0313-2), with the step's declaration
moved to the first moment it is sure to be awake. Why: the deviation is known only to the
step, and the PR being marked ready is reached in a running turn. Alternatives: report at
the end of the session (#410's failure); infer the deviation from PR facts (misses the
owner's in-session context).
**Priority:** P0
**Commit type:** chore

Scenarios:
- Given a step started with `(cascade #C)`, when its PR is ready, then, in the same turn
  and before `ready_for_review`, it comments on the record:
  `Step <id>: ready — <PR link> — touched outside: <paths or none> — Deviation: <none or what changed>`.
  Only then does it mark the PR ready and subscribe. It sends no `send_message` or
  `fire_trigger`, and it does not wait for the coordinator.
- Given a step that is blocked or failed before it has a ready PR, then it posts
  `Step <id>: blocked | failed — <PR link or none> — Deviation: <what>` and ends. Its
  session ending is the event the coordinator reconciles on its next wake.
- Given `implement-step` "Stop", then it no longer mentions the record or the coordinator
  task.
- Given `/cascade #NNNN`, when it starts, then it writes **Plan:**: every step in run
  order, with its base and what it waits on. Touches overlap and stacking (Decision 0221-3)
  are checked once there. In auto mode, the plan holds the steps picked so far.
- Given a ready report with `Deviation: none`, or a merge report, then the coordinator takes
  the fast path: it ticks the step on and starts the planned steps whose waits are met,
  reading only the record. Stacked dependents start on the ready report, and steps based
  on `main` start on the merge report.
- Given a ready report with a deviation, then the coordinator checks the later planned
  steps against it. It replans if the spec still holds; otherwise it sets State to `paused`
  and lists the question under **Waiting on the owner**. Blocked or failed always pauses.

Done when: implement-step, the cascade skill and workflow "Build" say the above; the record
template has **Plan:** and **Wake:**; the report formats are `ready` (with `Deviation:`),
`merged` and `closed unmerged`; `ci/followups/test_conventions.py`,
`ci/github/test_pr_filing.py` and `ci/github/test_cascade_status.py` still pass.

### Step 5: A trial cascade, end to end
**Needs:** step 4
**Touches:** `specs/0410-cascade-woken-by-github.md` (a "Trial" section), cascade record #386
**Pattern:** Acceptance trial (the built process run once on real work, its trace kept as
evidence), standing in for a showcase. Why: the failure in #410 only shows across several
sessions over days. Alternatives: trust the skills' text (how #410 went unnoticed); a
synthetic cascade of throwaway steps (cheaper, but doesn't test real CI waits).
**Priority:** P1
**Commit type:** docs

Scenarios:
- Given cascade #386 (spec 0341) with steps still to run, when the owner runs
  `/cascade continue #386` after step 4 merges, then the record is migrated (scenario 8 of
  step 3) and the next ready steps start.
- Given those steps, then each posts its ready report before `ready_for_review`. Each merge
  is reported by the workflow, and each wake reaches the coordinator with no one looking
  in.
- Given one step whose ready report is deliberately skipped (the owner says so in that
  step's session), then the next wake reconciles it as `Deviation: not declared`, and the
  cascade goes on.
- Given the trial ends, then the "Trial" section lists each step's report and wake times,
  any stall and how long it lasted, and the coordinator's summaries and hand-offs.

Done when: the "Trial" section shows at least two steps carried from ready to merged with
no manual `/cascade continue`.

## Built

- Step 1: spike picked the inbox PR as the carrier (PR #422).
- Step 3: the coordinator session and its inbox wake: `cascade` skill, workflow "Build", and `cascade-report` comments on the inbox PR.
