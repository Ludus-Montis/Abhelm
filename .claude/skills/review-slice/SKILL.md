---
name: review-slice
description: "Review a finished Abhelm slice with the owner: walk its showcase capture against the spec, its declared behaviours, the Decisions it cites and the truth beside them; record what reads well and what doesn't in docs/reviews/; capture each finding the owner keeps as an issue; then triage those issues in the same session. Use when a spec's steps are all built and the owner asks for a review ('let's review the slice', 'review spec 0137'), or when invoked as /review-slice. Not for reviewing a single PR's diff, and not for building code."
argument-hint: "#<spec issue> | <spec number>"
---

# A slice review

You walk the slice with the owner; the owner decides what is a finding. The rules are
Decision 0278-1 and `docs/process/workflow.md` ("Slice review"). Judge the slice, not only
its capture: where the capture can't show something the spec intended, that is a finding
too.

## 0. Gather
- The spec (`specs/NNNN-*.md`): its target view or target behaviour, each step's
  Given/When/Then, its **Built** lines (their "Decided at build" and "Not met" notes), and
  its `json behaviours` block.
- The Decisions the spec cites, by their INDEX lines; open only those the walk touches.
- The latest capture of the slice's showcase scenario: the `<!-- showcase-capture -->`
  comment on the slice's last game PR, and its stills. Release assets download through the
  REST API (`gh api repos/<owner>/<repo>/releases/tags/<tag>` for the asset ids, then
  `gh api -H "Accept: application/octet-stream" repos/<owner>/<repo>/releases/assets/<id>`);
  convert `.webp` to PNG to look at them. Use the clip only if the stills miss something
  that moves.
- The behaviour results and the truth table (spec 0275 steps 2 and 4). Until those exist,
  build the belief-versus-truth table yourself from `content/` and the scenario: per
  percept, what it is, its traits and parts, and which sight reveals.
- The slice's playtest notes (`docs/playtests/`) and its open issues, if any.
- The spec's **The player can now:** line. Once a frontend is playable, play the slice with
  the owner and check that line holds, not only the capture (`specs/README.md`).

## 1. Walk, then tell the owner
One message, short:
- **What reads well:** each behaviour the slice meant to show, and whether a viewer sees it.
- **What doesn't:** numbered findings, each with its evidence (the still, the screen text,
  the content line). Check legibility (do the marks, colours and glyphs read at capture
  size?), gaps between intended and shown (compare the spec's target with the stills, and
  belief with truth), truth/belief (does any screen hint at a key the character doesn't
  hold, even by position?), and time (does anything change over the clip?).
- **What the walk needed** that it didn't have: a finding about the review itself.

## 2. Decide with the owner
`AskUserQuestion`, recommendation first: which findings to keep, and for a design finding,
the options. Settle what the owner settles now; a design question that needs a round
becomes a `question` issue with a **Raise when** line.

## 3. Record
- `docs/reviews/NNNN-slug.md` (NNNN = the spec): what was reviewed (capture, commit), what
  reads well, what doesn't (each finding linked to its issue), what the owner decided, and
  proposed milestone captures for `ci/showcase/milestones.json`, if any.
- One issue per kept finding (`/capture`'s steps), labelled `needs-triage`.
- If the review is part of a design round, its record goes in that round's PR; otherwise
  open a `docs:` PR on `chore/review-<slug>`.

## 4. Triage in the same session
Run `/triage`'s steps 3 to 5 over the issues this review captured: propose one table
(horizon, area, Priority, route), confirm with the owner, then apply the labels and the
route comments. Nothing this review raised is left in `needs-triage`.

## 5. End
Name the next command: `/design-round #N` for what was routed to design, or
`/implement-step` for a build route once its spec step exists.
