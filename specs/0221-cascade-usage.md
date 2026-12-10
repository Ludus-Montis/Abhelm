---
spec_type: policy
issue: 221
status: draft
---

# Spec 0221: A cascade that spends usage on steps, not on waiting

A cascade keeps producing work while the owner is away, but stops paying for a coordinator
that never forgets. Each coordinator run is fresh and reads only the record (Decision
0221-1). The cascade paces itself on the usage limit instead of failing (Decision 0221-2).
It stacks freely, but never rebases, and is merged bottom-up (Decision 0221-3).

## Pre-mortem
- **Regret in a month:** the cascade lost its hands-off speed; rules nobody follows
  (soft thresholds that sessions ignore); over-engineering (building a CI coordinator before
  knowing whether CI can start sessions).
- **Riskiest assumption:** that the cascade record alone holds everything a fresh
  coordinator run needs to resume correctly.
- **Cheapest test:** the next cascade, `/cascade continue #187`, run under these rules once
  step 3 merges. Every wake is then a fresh run that reads only the record. The run notes
  on #187 its cost and any misstep (a step started twice, a missed report, a resume that
  didn't fire). Compare with cascade #137 (about $8.8) and #58 (about $16).

## Context
- Issue #221, from the usage review of 2026-12-10. PR #223 (#220) already moved coordinators
  and steps to Sonnet, cut CI wakes, and dropped fallback check-ins.
- Decision 0002-19 (cascade, no parallelism cap), `.claude/skills/cascade/SKILL.md`,
  `docs/process/workflow.md` ("Build").
- The repository already has `delete_branch_on_merge` on, so merging a base retargets the
  PR above it to `main`.
- A GitHub Action coordinator was deferred: #226.

## Decisions
- [0221-1](../docs/decisions/0221-1-stateless-cascade-coordinator.md): a stateless
  coordinator, run by a fired task.
- [0221-2](../docs/decisions/0221-2-cascade-paces-on-usage-limit.md): pace on the usage
  limit instead of a cap.
- [0221-3](../docs/decisions/0221-3-free-stacking-merged-bottom-up.md): free stacking,
  updated by merge, merged bottom-up.

Qualitative checks (process, no sim code): every rule applies to every step and every
cascade, with no special cases. Start order doesn't matter, because a start is claimed by
the earliest `Starting step` comment, so two runs fired together start each step once.
Work is bounded: a run handles the reports since the last run and starts at most the
ready steps. No truth/belief surface is involved.

## Steps

### Step 1: Coordinator runs from a fired task
**Needs:** none
**Touches:** `.claude/skills/cascade/SKILL.md`, `.claude/skills/implement-step/SKILL.md`, `docs/process/workflow.md`
**Pattern:** Stateless worker over an external store (the record issue is the state; each
run is a pure function of it), woken by an event (a step's report fires the task). Why:
context cost no longer grows with the cascade's length, and nothing nests. Alternatives: a
long-lived coordinator with a hand-off threshold (context still grows); a session-started
chain (depth limit); a CI coordinator (deferred).
**Priority:** P1
**Commit type:** chore

Scenarios:
- Given `/cascade #NNNN`, when it starts, then it creates a scheduled task with no
  schedule, `create_new_session_on_fire` on and the prompt `Run the cascade skill with these
  arguments: /cascade continue #C`, writes **Coordinator task:** `<trigger id>` on the
  record, starts the ready steps and ends.
- Given a step session ending in a cascade, when it reports, then it comments on the record
  and fires the coordinator task (no `send_message`). If firing fails, it says so in the
  comment, for the owner to run `/cascade continue #C`.
- Given a fired run, when it starts, then it reads the record body and the comments since
  **Last run:**, applies the reports, starts the ready steps, updates **Last run:** and ends
  without waiting.
- Given two runs at once, when both would start step X, then each comments `Starting step X`
  before `create_session` and re-reads, and only the run with the earliest such comment
  starts it.
- Given a side request to a coordinator run, then the run declines it and names a new
  session for it.
- Given the cascade is done or stopped, then the run deletes the coordinator task.

Done when: the cascade and implement-step skills and workflow "Build" say the above, the
"summarised more than once" hand-over and the coordinator `send_message` are gone, and
`ci/followups/test_conventions.py` and `ci/github/test_pr_filing.py` still pass.

### Step 2: Pacing on the usage limit
**Needs:** step 1
**Touches:** `.claude/skills/cascade/SKILL.md`, `docs/process/workflow.md`
**Pattern:** Backoff to a known reset time (a single scheduled resume driven by the
refusal), instead of admission control (a cap). Why: uses all of the window while the owner
is away and resumes unattended. Alternatives: a fixed or owner-set cap (leaves capacity
unused); a cap by time of day (needs the window known in advance).
**Priority:** P1
**Commit type:** chore

Scenarios:
- Given ready steps, when a run starts them, then it starts all of them (no cap).
- Given `create_session` is refused for the usage limit, then the refused steps stay under
  **Ready**, State becomes `paused on usage limit until <time>`, and one one-shot task fires
  the coordinator task at the reset time the refusal names, or five hours later.
- Given a refusal for any other reason (a depth limit), then the run sets State to `blocked`
  and tells the owner, as today. It never retries in a loop.
- Given the resume fires, then the run proceeds as any other run and sets State back to
  `running`.

Done when: the cascade skill and workflow "Build" say the above, and the record's State
still begins with a word `ci/github/cascade_status.py` maps.

### Step 3: Free stacking, merged bottom-up
**Needs:** step 2
**Touches:** `.claude/skills/cascade/SKILL.md`, `.claude/skills/implement-step/SKILL.md`, `docs/process/workflow.md`
**Pattern:** Stacked branches updated by merge-forward only (an append-only history per
branch), with a single restack pass owned by one session. Why: history above a branch is
never rewritten, so PRs above don't change or wake, and bottom-up merges let GitHub
retarget to `main` so `Closes #N` fires. Alternatives: no stacking or one deep (stalls on
merges); a restacking CLI (rebases, so it wakes every PR above).
**Priority:** P1
**Commit type:** chore

Scenarios:
- Given a step whose one unmerged need has an open PR at any depth, then it is ready, with
  that PR's branch as its base. With two or more unmerged needs, it is not ready.
- Given a stacked step session, then it never rebases or force-pushes. It updates its branch
  only by merging its base in.
- Given a run that finds a cascade PR conflicting after its base merged or changed, then it
  starts one restack session for that stack (bottom-up merge of each base), unless one is
  already running.
- Given the run that ends a cascade, then its message to the owner lists each stack in merge
  order, bottom first, with "merge into `main` in this order; don't merge a PR into its
  base".
- The default standing rules drop "stacking allowed on one unmerged need".

Done when: the cascade and implement-step skills and workflow "Build" (and "Branches,
commits, PRs") say the above.

## Built
- Step 3: free stacking, merged bottom-up (cascade and implement-step skills, workflow "Build" and "Branches, commits, PRs").
