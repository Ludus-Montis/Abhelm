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
Never built. Folded into [spec 0410](0410-cascade-woken-by-github.md) (#410): its step 3
builds the coordinator session, now woken by GitHub (Decision 0410-1 supersedes 0313-1),
and its step 4 builds the plan and fast path (Decision 0313-2). The step issues #331 and
#332 close when this section loses their headings.
