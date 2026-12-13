---
name: cascade
description: "Run Abhelm spec steps without the owner starting each by hand: a coordinator session, woken by GitHub events on the step PRs, starts one fresh cloud session per ready step (every ready step at once, no cap), keeps one cascade record issue, and runs again each time a step PR is ready or closed. In fully auto mode (only when the owner says so) it pulls from every ready step by Project Priority. Use when asked to cascade a spec, 'run the steps back to back', 'go fully auto', 'keep going on your own', 'pick up cascade #N', 'how is the cascade doing?', or when invoked as /cascade."
argument-hint: "#<spec issue> | auto | continue #<cascade issue> | status #<cascade issue> | stop #<cascade issue>"
---

# Running a cascade

Each step still runs in its own session (`/implement-step`), and the owner still merges
every PR. The coordinator starts sessions and keeps the record. It never builds a step
itself and never merges. Rules: `docs/process/workflow.md` ("Build").

**A coordinator session, woken by GitHub (Decisions 0410-1, 0410-2).** The session that runs
`/cascade #NNNN` is the coordinator: it has the tools (#313). It opens a cascade **inbox PR**
and subscribes to it. When a step PR is marked ready or closed, the `cascade-report` workflow
(`.github/workflows/cascade-report.yml`) comments on the inbox PR, and that wakes the
coordinator. No step session has to remember to wake it. The record issue stays the state, and
every run reconciles from the record and the PR facts, so a repeated or reordered wake changes
nothing. A coordinator summarised more than once hands off to a new session (below). The
spike that picked the inbox carrier is in spec 0410, "Spike result".

**Models.** The coordinator only does bookkeeping, so it runs on Sonnet: the owner picks
Sonnet when starting `/cascade`. Step sessions run on Sonnet too, unless their step says
`**Model:** opus`. Design rounds stay on Opus.

## Modes
- `/cascade #NNNN`: the steps of spec NNNN.
- `/cascade continue #C`: one coordinator run, by the owner, or the first run of a session
  that takes over from a hand-off. It rewrites **Coordinator session:** and takes over
  **Wake:** before doing anything else (see "A woken run").
- `/cascade auto`: **only when the owner has said so in this conversation.** It covers every
  ready step issue across specs, in Project Priority order (ties: spec step order, then
  issue number). It never runs a design round.

## The record
One issue labelled `cascade` (titled `Cascade: spec NNNN` or `Cascade: auto`). The
coordinator is the only writer of its body and edits it in place. Step sessions write only
comments. The body:

```markdown
**State:** running | paused on usage limit until <time> | paused | blocked on <what> | done
**Mode:** spec NNNN | auto
**Coordinator session:** <link of the session that is the coordinator now>
**Wake:** <inbox PR link>
**Plan:** <every step in run order — base — waits on>
**Last run:** <ISO time of the last run's start>
**Standing rules (owner's only):** stop at <step / when only merges remain>; splits allowed
**Ready:** <step — base>
**Running:** <step — session link — check id>
**Done:** <step — PR link — outcome>
**Waiting on the owner:** <merges, questions, design rounds>
**Still to come:** <steps whose needs aren't met>
**Gotchas:** <anything a step session must know>
```

The first word of **State** also sets the record's Project Status
(`.github/workflows/cascade-status.yml`): `running` is In progress, `paused` (including `paused on usage limit`) or `blocked` is
Next, `done` is Done. Keep that word exact.

The record is **blocked by** each step issue it covers: a GitHub issue dependency, so the
record links every step and shows how many are still open. A step issue can't be a sub-issue
of the record as well, because it already has its spec's issue as its parent (Decision
0002-7). Link a step with:

```bash
gh api repos/Ludus-Montis/abhelm/issues/<record>/dependencies/blocked_by -F issue_id=$(gh api repos/Ludus-Montis/abhelm/issues/<step issue> --jq .id)
```

`issue_id` is the step issue's database id, not its number. A link that already exists is
refused; that is fine.

## Working out Ready
A step is ready when:
- every step in its **Needs** has an open PR or is merged, at any stacking depth, with at
  most one unmerged (its base is then that PR's branch; otherwise `main`). With two or more
  unmerged needs it is not ready (Decision 0221-3), **and**
- its **Touches** don't overlap a running step's (one path equal to or under the other).
  `README.md`, `docs/index.md` and the spec file don't count.
- In auto mode, also: it doesn't need a design round, and no open question blocks it.

## Starting (`/cascade #NNNN`, `/cascade auto`)
1. Create or read the record. Confirm the standing rules with the owner once, at the start.
   In spec mode, link every step issue of the spec as blocking the record (see "The
   record"). In auto mode, link each step as you start it.
2. Write this session's link on the record as **Coordinator session:**.
3. Set up the wake: push a branch `chore/cascade-inbox-<C>` from `main` with one file,
   `cascade-inbox.md` (a line saying it is a cascade inbox, never merged), and open a draft PR
   titled `chore(cascade): inbox for cascade #C (do not merge)`. Call
   `subscribe_pr_activity` for it **before** anything is posted to it: a comment posted before
   the subscription does not wake the session (spec 0410, "Spike result"). Write its link on
   the record as **Wake:**.
4. Write **Plan:** on the record: every step in run order, each with its base and what it
   waits on. Check Touches overlap and stacking (Decision 0221-3) once, here. In auto mode
   the plan holds the steps picked so far; extending it re-runs the check for the added
   steps.
5. Start the ready steps (below), then end the turn. The wakes carry the rest.
6. A record that still has **Coordinator task:** (#293, #312, #386) is migrated at its next
   run: write **Coordinator session:** and **Wake:** as above, `delete_trigger` the old task,
   and drop the line. Write **Plan:** too.

## Starting the ready steps
For **every** ready step (no cap):
1. Comment `Starting step <id>` on the record, then re-read all its comments (not only those since **Last run:**). Only the run whose
   comment is the earliest `Starting step <id>` goes on; any other run skips the step. This
   makes two runs woken together start each step once.
2. `create_session` with:
   - `source_url` `https://github.com/Ludus-Montis/abhelm` and `source_revision` the step's base
   - `title` `Cascade #C: spec NNNN step <id>`, `tags` `["cascade:<C>"]`
   - `model` `"sonnet"`, or `"opus"` when the step has `**Model:** opus`
   - `prompt` exactly `Run the implement-step skill with these arguments: /implement-step
     #<step issue> (cascade #C)`, or `... /implement-step spec NNNN step <id> (cascade #C)`
     when the step has no issue. `create_session` refuses a prompt that opens with `/`.
     A stacked step adds: `This step is stacked on the unmerged PR #<n> (branch <base>):
     branch from it and target it as the PR base. Never rebase or force-push; update the
     branch only by merging its base in.`
3. Comment `Started step <id>: <session link>` on the record and move the step to Running.

Schedule no fallback or backup check (`send_later`); the one-shot usage-limit resume below is
not one, it is the only scheduled wake besides GitHub's: the owner runs `/cascade status #C`
to look in.

**Pacing on the usage limit (Decision 0221-2).** There is no cap; the cascade backs off
when refused.
- If `create_session` is refused for the **usage limit**, leave the refused steps under
  **Ready**, set State to `paused on usage limit until <time>`, and make one
  `send_later` into the coordinator session at the reset time the refusal names (or five
  hours from now if it names none; Decision 0221-2). Comment the time on the record, then
  end. Schedule the resume once: if State already says paused on usage
  limit, do not create another.
- If it is refused for **any other reason** (a depth limit), set State to `blocked`, post
  `Start a new session with: /cascade continue #C`, tell the owner, and stop. Never retry in a
  loop.
- When the resume fires, the run proceeds as any other run and sets State back to `running`.
- When the cascade is done or stopped, a resume that fires after it finds State `done` and ends at once (a `send_later` needs
  no cancelling).

## Step sessions (the `(cascade #C)` suffix)
They build as `/implement-step` says, and report on the record before marking the PR ready
(Decision 0313-2: plan, then execute by exception). Three formats, each one comment:
- `Step <id>: ready — <PR link> — touched outside: <paths or none> — Deviation: <none or what changed>`
  (by the step session, before `ready_for_review`)
- `Step <id>: merged — <PR link>` and `Step <id>: closed unmerged — <PR link>` (by the
  `cascade-report` workflow)
- `Step <id>: blocked | failed — <PR link or none> — Deviation: <what>` (by the step session,
  when it ends without a ready PR)

They never wake the coordinator and never `send_message` it: the report comment and GitHub's
PR events wake it.

A step that needs the owner (the spec is silent, a design choice, a pillar bent) reports
**blocked** and stops.

## A woken run (a GitHub event on the inbox PR, or `/cascade continue #C`)
A run is a pure function of the record and the PR facts. It never waits, and ends when it has
acted. A wake may arrive twice or out of order; each run reconciles, so that changes nothing.
1. If this session is not the one named under **Coordinator session:** (`/cascade continue
   #C`), rewrite it and take over **Wake:** first: subscribe to the inbox PR, and the old
   session unsubscribes when it next runs or ends.
2. Read the record body and only the comments since **Last run:**. Set **Last run:** to the
   time this run started. If the wake is for a PR that belongs to no Running step, end in one
   line.
3. **Reconcile** each Running step that has no report since **Last run:**, from its PR, not
   from the comments: a merged PR is its merge report; a ready PR, or a completed session
   with an open PR, is a ready report with `Deviation: not declared`, noted on the record. A
   closed-unmerged PR is `closed unmerged`. Then apply the reports (the `Step <id>: ready |
   merged | closed unmerged — <PR>` comments the workflow posts, and a step's own `done |
   blocked | failed` comment). Move each step to Done, adding any paths it touched outside
   its Touches. The workflow's `<id>` is the sync marker's part after the spec number
   (`0410-2` is `2`).
4. **Fast path.** A ready report with `Deviation: none`, or a merge report, needs only the
   record: tick the step on, then start the planned steps whose waits are met. Stacked
   dependents start on the ready report; steps based on `main` start on the merge report.
   **Deviation.** A ready report with a deviation: check the later planned steps against it.
   Replan (rewrite **Plan:**) if the spec still holds; otherwise set State to `paused` and
   list the question under "Waiting on the owner". **Blocked or failed** always sets State to
   `paused`, lists it under "Waiting on the owner", notifies the owner and starts nothing new
   until they answer.
5. Otherwise, work out Ready again (from **Plan:**, without re-reading
   the specs) and start every ready step. Never start a step twice.
   If a cascade PR is conflicting after its base merged or changed, start **one restack
   session** for that stack (unless one is already running; list it under Running as
   `restack <stack> — <session link>`, so later runs see it): it merges each base into the
   branch above it, bottom-up, and never rebases or force-pushes.
6. **Hand off.** If this session has been summarised more than once, `create_session` a new
   coordinator with the prompt `Run the cascade skill with these arguments: /cascade
   continue #C`, rewrite **Coordinator session:** to it, unsubscribe from the inbox PR
   (`unsubscribe_pr_activity`; the new session subscribes), and end.
7. **Stop** when the stop point is reached, or nothing is ready and everything left waits
   on merges, design or the owner. Set State. When the cascade is done or stopped, tear down
   **Wake:** (`unsubscribe_pr_activity`) and cancel any pending resume. Setting State to
   `done` makes the `cascade-inbox` workflow close the inbox PR and delete its branch (an
   agent may not close a PR); on a stop the owner sets State `done` or closes it. Then give the
   owner every PR in order (from Done) and what is waiting on them. List each stack in merge
   order, bottom first, with "merge into `main` in this order; don't merge a PR into its
   base". In auto mode, use a push notification if one is available.
8. A side request made to a run (anything beyond these steps) is declined: say so and name
   a new session for it.

## Status, pause, stop
- `/cascade status #C`: summarise the record in five lines. For a Running step with no
  report, read its session's status (`get_session`); stalled or failed, tell the owner.
- `/cascade stop #C` (owner only): set State to `paused`, start
  nothing more, and tear down **Wake:** as in "A woken run" step 7.
