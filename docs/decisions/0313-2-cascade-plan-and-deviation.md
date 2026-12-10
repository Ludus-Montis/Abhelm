# Decision 0313-2: A cascade is planned at the start; a report without deviation takes the fast path

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #313
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
When a cascade starts, the coordinator writes the **cascade plan** on the record: every step
in run order, with its base and what it waits on. In auto mode, the plan covers the steps
it has picked so far.

Each step report carries a **Deviation:** line, `none` or what changed. A step has a
deviation when it is blocked or failed, or when someone (usually the owner) stepped into the
step session and gave context that changes the direction the spec or plan expected. Only the
step session knows that happened, so the step declares it.

A report with `Deviation: none` takes the **fast path**. The coordinator ticks the step off
and starts the next steps the plan lists whose waits are now met, without working out Ready
again or reading more than the record. A report with a deviation leaves the fast path. The
coordinator checks the later steps of the plan against it and replans them if the spec
still holds. If it doesn't, it sets State to `paused` and lists the question under
**Waiting on the owner**.

## Rationale
The coordinator now keeps one session (Decision 0313-1), so the cost of each run adds up.
Most reports simply confirm the plan, so a fast path keeps those runs to a few lines. The
owner's concern is direction they give inside a step session that the cascade never hears
about. Making the step declare it turns that unseen change into a reason to stop and look.

## Alternatives

| Option | Reason rejected |
|---|---|
| Work out Ready again on every report (spec 0221) | Every run reads the whole spec and record; dearer now that runs share one session |
| The coordinator detects deviation itself (Touches, PR count, splits) | Misses what matters: context the owner gave in a step session, which only that session saw |
| No plan; start the next spec step in order | Loses the stacking bases and the claims the record already holds |

## Consequences
The record gains the plan, and step reports gain **Deviation:**. Touches overlap and
stacking (Decision 0221-3) are checked once, when the plan is written, and again only on a
deviation. A step session records the owner's in-session context in its **Deviation:** line,
briefly, for the coordinator to act on.
