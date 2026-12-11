# Specs

A spec is what a design round hands to implementation: one feature or one H1 slice, broken
into steps that each become one PR. Specs are files; `github-sync` (infrastructure step 5)
turns each into a milestone, a parent issue and a sub-issue per step (Decision 0002-7).

## Naming
`specs/NNNN-slug.md`, where NNNN is the number of the spec's parent issue (Decision
0002-6). Create the issue first (`/capture` or `/design-round`), then the file.

## Shape

```markdown
---
spec_type: code | policy | hybrid
issue: NNNN
status: draft | ready | building | built
---

# Spec NNNN: <title>

## Pre-mortem
- **Regret in a month:** …
- **Riskiest assumption:** …
- **Cheapest test:** … (scheduled as step 1, or already answered by …)

## Context
**The player can now:** <what the player can newly do or see when the slice is built>

<why; links to Decisions and docs/design/ sections it builds on>

## Decisions
<links to the Decisions this round records>

## Behaviours
<a fenced `json behaviours` block: a list of { "id", "shows", "check" } (Decision 0275-1);
scenarios name them as "NNNN/id" in `shows`. The capture checks each (`ci/showcase/behaviours.py`):
at `moment`, a record `in` a collection of `views.json` whose fields match `where` must match
`expect` as a subset (objects by subset, lists and scalars by equality). The result is
`shown`, `not_shown`, or `unknown` for an id or spec not found>

## Steps

### Step 1: <behaviour, as a noun phrase>
**Needs:** none | step N, …
**Touches:** <files and folders it changes>
**Pattern:** <architectural pattern, why, alternatives considered>
**Priority:** P0–P3 (reflected from the Project by priority-sync)
**Commit type:** feat | fix | chore | …
**Model:** opus (optional; only for a step that needs it. Steps run on Sonnet otherwise)

Scenarios:
- Given … When … Then …

Done when: <the test file that goes red to green; the showcase scenario, if any>

## Built
<filled in as steps merge: step, PR, date>
```

## Rules
- **spec_type:** `code` changes behaviour, so it is test-first. `policy` is docs or
  process only, with no tests. `hybrid` is a policy plus the tooling that enforces it; the
  tooling is test-first.
- **Step size:** one behaviour, one test file from red to green, a PR reviewable in one
  sitting (about 15 files or 400 changed lines, not counting tests and docs). A larger step
  is split before the spec merges. A step found too large during the build is split then
  and signposted: `Step 3a`/`3b`, each with a `**Split at build:**` line.
- **Needs and Touches decide parallelism.** Two steps can run side by side when neither
  needs the other and their Touches don't overlap (one path equal to or under the other).
  Files every step edits (`README.md`, `docs/index.md`, the spec itself) don't count.
- **Every slice gives the player something new to do or see,** named in its Context's
  **The player can now:** line: a new action, a new thing to target or inspect, or a new
  thing the view shows. Refining how an existing view reads is a step inside such a slice,
  or a fix, not a slice of its own. The slice review plays the slice, once a frontend is
  playable, as well as walking its capture (#341).
- **Every slice ends in a showcase scenario** that demonstrates its behaviour (a seed plus a
  command script), once the runner exists. It names the spec's declared behaviours in
  `shows`, and the capture checks them (advisory; Decision 0275-1).
- **Qualitative questions answered in the spec:** is every new behaviour a general rule,
  not a special case? Would any outcome change if things were created in the opposite
  order? What bounds each per-tick check? Does anything leak truth to a frontend?
- **Implementation builds what the spec settles.** Where the spec is silent, the session
  asks, and the answer goes back into the spec or a Decision.
