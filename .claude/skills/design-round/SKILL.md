---
name: design-round
description: "Run an Abhelm design round with the owner: open with a pre-mortem, discuss options one subject at a time, then write Decision drafts and a buildable spec (steps with Needs, Touches, Pattern, Priority, Given/When/Then and a showcase scenario) and open a docs: PR. Use when asked to design, decide, or plan a feature, H1 slice or open question ('design round on combat feedback', 'let's settle #4', 'plan the next slice'), or when invoked as /design-round. Not for building code."
argument-hint: "#<issue> | <subject>"
---

# A design round

You discuss and decide; you don't write code. The rules are `docs/process/workflow.md`
("Design round") and `specs/README.md`.

## 0. Frame the round
- Start from the issue (`#N`). If there is none, create one first (`/capture`): its number
  will name the spec and the Decisions.
- Rounds for H1 are **vertical slices**: settle just enough across `docs/design/01`–`07` for
  one playable behaviour that a showcase scenario can show.
- Read: the issue, the `docs/design/` sections it touches (by heading; don't read every
  doc), `docs/decisions/INDEX.md` and the Decisions it names, and open `question` issues
  whose **Raise when** matches.
- If you need lore or stats, attach `Ludus-Montis/world-building` or `Ludus-Montis/Abbrew`
  read-only (Decision 0002-18).

## 1. Pre-mortem (before any options)
Ask the owner three questions, and agree the answers:
1. What will we regret in a month?
2. What is the riskiest assumption?
3. What is the cheapest test of it? Schedule it as step 1, or name what already answered it.

## 2. Options, one subject at a time
For each open question: two to four options, your recommendation first, with the
trade-offs. Ask with `AskUserQuestion`; don't ask open-ended. For each design, check and
state:
- **General rule:** is each behaviour a rule over everything of its kind? A special case
  needs the owner's reason, recorded.
- **Order independence:** would any outcome change if things were created in the opposite
  order?
- **Bounded work:** what bounds each per-tick check, and what queues it when things change?
- **Truth/belief:** what does the character perceive, and does anything leak truth to a
  frontend?
- **Pillars:** does it serve `docs/pitch.md`'s pillars and principles? Say so when it bends
  one.

Questions left open go to issues (`/capture`) with a **Raise when** line.

## 3. Write the round
- Decisions: `docs/decisions/NNNN-k-slug.md` from the template in
  `docs/decisions/README.md` (NNNN = this issue), plus their `INDEX.md` lines.
- The spec: `specs/NNNN-slug.md` in the `specs/README.md` shape. It has the pre-mortem, and
  steps sized to one behaviour and one test file, each with Needs, Touches, Pattern,
  Priority and scenarios. The last step adds the slice's **showcase scenario**.
- The spec's `json behaviours` block declares what the slice adds, each with a check
  (Decision 0275-1), and the showcase scenario's `shows` names them. Where the behaviour
  unfolds, the showcase must show it changing over time, not one still (Decision 0275-2).
- Read `docs/reviews/` for the last slice's review before the pre-mortem.
- New concepts the round names go into `docs/reference/glossary.md` (term, meaning,
  proposed identifier form, truth or belief side, source). Use glossary terms in the spec.
- Update the status lines in `docs/README.md` and the `docs/design/` docs this settles.

## 4. Open the PR
Branch `chore/design-<slug>` from `main`. The commits and the PR title are `docs: …`. The
PR body uses the template. Its Architecture section names the patterns the spec chooses.
It has `Closes #N` for each question it settles. Then stop: don't merge.

## 5. End
Name the next command: `/implement-step` for the first ready step (its issue appears once
`github-sync` runs after the merge; until then, `spec NNNN step 1`), or `/cascade #NNNN`
to run the spec. When the session has grown long, end it; the spec and issues are its
memory.
