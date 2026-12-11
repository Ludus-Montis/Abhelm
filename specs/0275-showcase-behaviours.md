---
spec_type: code
issue: 275
status: draft
---

# Spec 0275: Showcase behaviours, seen

A showcase names what it shows, checks it, and shows truth beside belief for review. The
inspect panel shows what the character can see but doesn't know. Designed with the slice
review skill (#278) in one round, whose first review was spec 0137's
(`docs/reviews/0137-know-your-enemy-seen.md`).

## Pre-mortem
- **Regret in a month:** reviewing the capture, not the slice (answered by truth beside
  belief, Decision 0275-3); a review that only makes issues (answered by triage in the same
  session, Decision 0278-1).
- **Riskiest assumption:** a spec can declare, up front, the behaviours its showcase shows,
  as data a capture can check.
- **Cheapest test:** spec 0137's review, by hand, in the round: answered. It found that
  0137's behaviours can be stated as checks over the perceived view (spec 0137's
  `behaviours` block, written in the round). Step 1 records the view a check reads, and
  step 2 runs 0137's block against it.

## Context
- Issues: #275 (naming behaviour over time), #276 (retire the two-wolves capture), #277
  (milestone captures), #271 (the Showcase tab's stills), #274 (the selection marker),
  #279 (creature colour, first half), #280 (list order and layout).
- `ci/showcase/README.md`: the capture pipeline, `capture.json`, moments and stills.
- Decision 0137-3 (percepts, never entity ids), 0137-5 (trust marks), 0075-2 (showcase
  categories), 0002-10 (Gate 2 is the owner's review).
- Out of scope: a frontend's look as data (#279), knowledge sources (#281), unexplained
  anatomy and an anatomy pane (#282), movement for 0137's showcase (next slices change
  over time instead, Decision 0275-2).

### Qualitative questions
- **General rule:** a scenario is captured when it declares behaviours (no per-scenario
  flag); every capture's duplicate clock stills are dropped; milestones are the first and
  latest showing of each behaviour, plus the owner's list; the visible mark applies to
  every perceived element without a held fact.
- **Order independence:** checks are a subset match over records, so the order of a
  block's entries and of a scenario's `shows` changes nothing. Milestones are computed from
  all records by commit date, whatever order the records are read in. The reading-order
  list (step 8) has an order-reversal test.
- **Bounded work:** all of this is capture time, not tick time, except the visible mark,
  which perception computes when an advance returns, bounded by perceived elements per
  percept.
- **Truth/belief:** checks read the recorded perceived view only. The truth sidecar is
  behind `showcase-truth`, enabled only by the scenario runner's capture command; step 4
  asserts that no frontend and not the api enable it.

## Decisions
- [0275-1](../docs/decisions/0275-1-behaviours-declared-and-checked.md): behaviours declared in the spec, checked by the capture
- [0275-2](../docs/decisions/0275-2-what-a-showcase-captures.md): what a showcase captures; named stills
- [0275-3](../docs/decisions/0275-3-truth-sidecar.md): the truth sidecar
- [0275-4](../docs/decisions/0275-4-milestone-captures.md): milestone captures and the fold
- [0275-5](../docs/decisions/0275-5-perceived-element-marks.md): the visible mark; `?` narrowed; marks by colour and style
- [0278-1](../docs/decisions/0278-1-slice-review.md): the slice review

## Behaviours

```json behaviours
[
  {
    "id": "seen-not-known",
    "shows": "What the character sees but holds nothing about is marked visible: the giant rat's fur",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "facts": { "trait:furred": "visible" } }
    }
  },
  {
    "id": "category-evidence",
    "shows": "The snake's scales, seen, are shown as why it reads as a reptile",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 16, "y": 5 } } },
      "expect": { "tier": "category", "subject": "reptile", "facts": { "trait:scaled": "visible" } }
    }
  }
]
```

## Steps

### Step 1: The capture records the perceived view at each moment
**Needs:** none
**Touches:** `frontends/abhelm-glyph/src/capture.rs`, `frontends/abhelm-glyph/src/record.rs`, `frontends/abhelm-glyph/tests/record.rs`, `ci/showcase/README.md`
**Pattern:** *Memento* of what a frontend was shown: `abhelm-glyph capture` writes
`views.json`, the perceived view at each capture moment (`first`, `key`, `midpoint`,
`last`), as plain JSON the frontend maps from `PerceivedView` itself (the api stays free of
serde). A percept is `{ "at", "tier", "subject", "likeness": { "differing" },
"size_comparison", "facts": { "trait:<key>" | "part:<kind>": <mark> } }`, keys and marks
in snake case. Alternatives: serde on the api types (couples the port to one encoding); the
last screen's text (not checkable).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given `know-your-enemy-seen`, when it is captured, then `views.json` has a `last` entry
  whose percept at (18, 3) has tier `kind`, subject `rat`, `likeness.differing` `["size"]`
  and `trait:carries_sickness` `heard` (carried over by the likeness, keeping how it is held; spec 0137 asserts the same; Decision 0297-1).
- Given any capture, then no key the character doesn't hold (`giant_rat`, `giant_snake`)
  appears in `views.json`.
- Given two runs of the same scenario, then `views.json` is byte-identical.

Done when: `frontends/abhelm-glyph/tests/record.rs` is green.

### Step 2: Behaviours declared in a spec and checked by the capture
**Needs:** step 1
**Touches:** `ci/showcase/behaviours.py`, `ci/showcase/test_behaviours.py`, `ci/showcase/capture.sh`, `ci/showcase/entry.py`, `ci/showcase/test_entry.py`, `scenarios/know-your-enemy-seen.json`, `crates/abhelm-scenario/src/`, `docs/reference/scenario-format.md`, `specs/README.md`, `ci/showcase/README.md`
**Pattern:** *Specification* (a predicate as data; Decision 0275-1). `behaviours.py` reads
the fenced `json behaviours` block of `specs/NNNN-*.md` for each id a scenario `shows`, and
evaluates each check: at `moment`, select the records `in` a recorded collection whose
fields match `where`, then pass when one of them matches `expect` as a subset (nested
objects by subset, lists and scalars by equality). The results (`shown`, `not_shown`, or
`unknown` for an id or spec that isn't found) go into the scenario's entry. The scenario
format gains optional `shows` (a list of `NNNN/id`), which the runner accepts and ignores.
Alternatives: checks as Rust tests (the showcase is advisory and in Python already); a
query language such as JSONPath (more than subset matching needs).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given spec 0137's block and step 1's `views.json` for `know-your-enemy-seen`, when its
  `shows` lists `0137/recognised`, `0137/likened` and `0137/categorised`, then all three are
  `shown`.
- Given a check whose `expect` names a mark the record lacks, then it is `not_shown`, and
  the capture still succeeds.
- Given `shows` naming `0999/none`, then it is `unknown`, naming the spec and the id.
- Given a block's entries, or a scenario's `shows`, in reverse order, then the results are
  the same.
- Given a scenario with `shows`, when the runner loads it, then it runs as before.

Done when: `ci/showcase/test_behaviours.py` is green, and `know-your-enemy-seen`'s PR
capture lists its three behaviours as shown.

### Step 3: Named stills, and only scenarios that show behaviours
**Raised by:** #276, #275.
**Needs:** step 2
**Touches:** `ci/showcase/entry.py`, `ci/showcase/test_entry.py`, `ci/showcase/capture.sh`, `ci/showcase/comment.py`, `ci/showcase/test_comment.py`, `ci/showcase/README.md`, `docs/reference/glossary.md`
**Pattern:** *Pipes and filters* (spec 0137 step 11): `entry.py` decides the stills from
`capture.json` and the behaviour results, as pure functions. A clock still whose screen
equals the one before it, apart from the status line's tick, is dropped (`capture.json`
gains each screen's digest without the status line). A behaviour whose check selected a
percept names that percept's inspect still (`likened`) and captions it with its `shows`
sentence and result; an inspect still with no behaviour keeps `inspect<NN>`. `capture.sh`
skips a scenario without `shows` (Decision 0275-2).
Alternatives: a `showcase: false` field (a second switch); stills named by tier (perception
only).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given `know-your-enemy-seen`, when its stills are listed, then they are `first`,
  `recognised`, `likened` and `categorised`, each captioned, and no `key`, `midpoint` or
  `last` (each equal to `first`).
- Given `core-tech-two-wolves` (no `shows`), then it is not captured, and
  `crates/abhelm-scenario/tests/golden.rs` still plays it.
- Given the PR comment, then each still has its caption and a shown or not-shown mark.

Done when: `ci/showcase/test_entry.py` and `ci/showcase/test_comment.py` are green.

### Step 4: The truth sidecar
**Needs:** step 1
**Touches:** `crates/abhelm-perception/src/`, `crates/abhelm-perception/Cargo.toml`, `crates/abhelm-scenario/src/`, `crates/abhelm-scenario/tests/truth_sidecar.rs`, `ci/showcase/capture.sh`, `ci/showcase/comment.py`, `ci/showcase/test_comment.py`, `xtask/`
**Pattern:** *Debug adapter behind a feature flag* (Decision 0275-3). Perception gains
`truth_of(percept_id)` behind the cargo feature `showcase-truth`, through the identity map
it already keeps. The scenario runner's `truth` command enables the feature and writes
`truth.json` (per moment, per percept: kind key, traits, parts, size, and which sight
reveals). The PR comment shows a collapsed belief-versus-truth table per scenario. An
`xtask` check (run in CI's lint job) asserts that `cargo tree -e features` for
`abhelm-glyph`, `abhelm-headless` and `abhelm-api` never includes `showcase-truth`.
Alternatives: truth screens in the glyph frontend (truth in a render path); the review
reading content files (by hand).
**Priority:** P2
**Commit type:** feat
**Model:** opus

Scenarios:
- Given `know-your-enemy-seen`, when its truth is written, then the percept at (18, 3) is
  `giant_rat` with traits `furred` and `carries_sickness`, and `furred` revealed by sight.
- Given the frontends' and the api's dependency trees, then none enables `showcase-truth`.
- Given reversed spawn order, then `truth.json` is identical.

Done when: `crates/abhelm-scenario/tests/truth_sidecar.rs` and the xtask check are green.

### Step 5: Milestone captures
**Raised by:** #277.
**Needs:** step 2
**Touches:** `ci/showcase/manifest.py`, `ci/showcase/test_manifest.py`, `ci/showcase/milestones.json`, `ci/showcase/README.md`
**Pattern:** *Derived view* over the records (Decision 0275-4): `manifest.merge` marks each
capture `shown` when it first shows a behaviour, is the latest to show one, or is listed
in `milestones.json` (`{"add": [<sha7>…], "remove": [<sha7>…]}`), and `folded` otherwise.
Assets are kept for folded captures. Seed `milestones.json` with `5eeaf9b`, `f910973`,
`d3cf8f0` and `21e4676`. Alternatives: a PR label (history outside the repo); the list
alone (nothing automatic).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given captures A, B and C each showing `0137/likened`, in date order, then A and C are
  shown and B is folded; given only A and B, then both are shown.
- Given a capture listed in `remove`, then it is folded even if it first shows a behaviour.
- Given the records read in reverse order, then the same captures are shown.

Done when: `ci/showcase/test_manifest.py` is green.

### Step 6: The Showcase tab shows named stills and folds history
**Raised by:** #271, #277.
**Needs:** steps 3, 5
**Touches:** `tools/site/showcase_tab.py`, `tools/site/test_showcase.py`
**Pattern:** *Template view*: one still-and-caption renderer shared with the PR comment
(`comment.py`'s, moved to a module both import, or the tab's own if imports across folders
are refused). Shown captures are listed; folded ones are in a `<details>` history under
their milestone.
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given a manifest with a shown and a folded capture, then the page lists the shown one
  with each named still, its caption and its result, and the folded one inside `<details>`.
- Given a capture with inspect stills, then they appear on the tab (#271).

Done when: `tools/site/test_showcase.py` is green.

Note (from step 3): behaviours that select the same percept share one still; show every caption of a still, not only the first.

### Step 7: The visible mark, and `?` narrowed
**Needs:** none
**Touches:** `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/src/recognise/`, `crates/abhelm-perception/tests/`, `crates/abhelm-scenario/tests/know_your_enemy_seen.rs`, `crates/abhelm-scenario/tests/snapshots/`
**Pattern:** *Presentation model* (Decision 0275-5): a percept's facts are its matched
subject's held and carried-over aspects, plus each element perceived on it now that has no fact
(`TrustMark::Visible`). An aspect neither held nor perceived is left out. `Open` stays in
the api for what is seen but not understood (#282) and is produced by nothing yet.
Alternatives: perceived elements as confirmed (blurs held and seen); a separate list of
perceived elements (two places for one element).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the showcase, then the rat's facts include `trait:furred` visible and no open
  aspect, and the wolf's include no `part:heart`.
- Given the snake, then its facts are `trait:scaled` visible and nothing else.
- Given the character holds the fact a perceived element would show, then it shows with the
  held mark, not visible.
- Given reversed spawn order, then the view is the same.

Perceived elements are traits and part kinds, so a creature with perceived parts shows each as
visible (steps 8 and 9 render them).

Done when: `crates/abhelm-scenario/tests/know_your_enemy_seen.rs` is green with its updated
expectations.

### Step 8: Glyph marks, creature colour, the selection marker and reading order
**Raised by:** #274, #279 (its first half), #280.
**Needs:** step 7
**Touches:** `frontends/abhelm-glyph/src/`, `frontends/abhelm-glyph/tests/render.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/`
**Pattern:** *Passive view* (spec 0137 step 9). Marks by colour and style: confirmed bold
and bright, heard plain, visible green, open `?`; a legend in the
Inspect panel's title. Creature glyphs have their own colour apart from ground. The
selected percept's tile is shown in reverse video. Percepts are minted and listed in reading
order (row, then column, then subject key). The map is scaled to fill its panel and list
lines wrap only when they must.
Alternatives: weight only (unreadable at capture size); tags in text (noisy).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given the slice's view, when rendered, then the golden frame has the list in order `w`,
  `r`, `R`, the creature glyphs in their colour and the legend.
- Given the rat selected, then its map tile is in reverse video and `furred` is green.
- Given spawn order reversed, then the list order is the same.

Done when: `frontends/abhelm-glyph/tests/render.rs` is green.

### Step 9: Showcase: know your enemy, named
**Needs:** steps 3, 4, 8
**Touches:** `scenarios/know-your-enemy-seen.json`
**Pattern:** *Golden-run scenario*. The showcase scenario stays `know-your-enemy-seen`; its
`shows` lists spec 0137's three behaviours and this spec's two.

**Showcase scenario:**
- `know-your-enemy-seen` with `"shows": ["0137/recognised", "0137/likened",
  "0137/categorised", "0275/seen-not-known", "0275/category-evidence"]`.
- Then the PR comment shows `first` and the named inspect stills, each captioned and
  shown, with the truth table, and the Showcase tab shows the same.

Done when: the PR's capture shows all five behaviours as shown.

### Step 10: One still lists every behaviour it shows
**Raised by:** #324, #306 (triage 2026-12-11). Step 3 gives each inspect still to the first
behaviour in name order (`_behaviour_stills`, `setdefault`), so `0275/seen-not-known` and
`0275/category-evidence` lose their captions behind `0137/likened` and `0137/categorised`,
and step 9's "all five behaviours shown" is not met on the PR comment. A malformed behaviour
block or a missing `views.json` also fails the capture, although checks are advisory
(Decision 0275-1).
**Needs:** step 9
**Touches:** `ci/showcase/entry.py`, `ci/showcase/test_entry.py`, `ci/showcase/behaviours.py`, `ci/showcase/test_behaviours.py`, `ci/showcase/comment.py`, `ci/showcase/test_comment.py`, `tools/site/showcase_tab.py`, `tools/site/test_showcase.py`, `ci/showcase/README.md`, `docs/reference/glossary.md`
**Pattern:** *Group by key* in the pipes and filters of step 3. A behaviour is not a percept
(the owner, on #324): behaviours are grouped by the screen their checks evaluated on, and
each screen that shows any behaviour is one still. The still is named after its one
behaviour when it shows one, and `screenshot<NN>` (its inspect index) when it shows
several. Its caption is a list: every behaviour on that screen, in name order, each with
its `shows` sentence and its shown or not-shown mark. The PR comment and the Showcase tab
render that list the same way. `behaviours.py` reports `unknown` with a reason for a
malformed block, a duplicate id or a missing `views.json`, and the capture carries on.
Alternatives: one still per behaviour (duplicate frames in the clip and on the site); a
still per percept named by the first behaviour (today's behaviour, which hides the rest).
**Priority:** P1
**Commit type:** fix

Scenarios:
- Given `know-your-enemy-seen`'s five behaviours, when its stills are listed, then the
  rat's inspect still is `screenshot01` and its caption lists `likened` and
  `seen-not-known`, the snake's is `screenshot02` and lists `categorised` and
  `category-evidence`, and the wolf's is `recognised` with one caption line.
- Given the PR comment and the Showcase tab for that capture, then all five behaviours
  appear, each with its `shows` sentence and its mark.
- Given a still showing one behaviour, then it is named after the behaviour, as before.
- Given a spec whose `json behaviours` block is not valid JSON, or a capture with no
  `views.json`, then each named behaviour is `unknown` with the reason, and the capture
  and the comment still succeed.
- Given the behaviours in reverse order, then the stills, names and captions are the same.

Done when: `ci/showcase/test_entry.py`, `ci/showcase/test_behaviours.py`,
`ci/showcase/test_comment.py` and `tools/site/test_showcase.py` are green, and the PR's
capture comment lists all five of `know-your-enemy-seen`'s behaviours as shown.

## Built
- Step 2: `ci/showcase/behaviours.py` checks a scenario's `shows` against `views.json`; `know-your-enemy-seen` shows 0137's three behaviours.
- Step 3: `entry.py` leaves out a clock still equal to the one before it, names a behaviour's inspect still after it and captions it; `capture.sh` captures only scenarios that `shows`; `core-tech-two-wolves` leaves the showcase.
- Step 4: `abhelm-truth` (behind `showcase-truth`) writes `truth.json` beside each capture; the PR comment shows belief beside truth; `cargo xtask truth-feature` keeps the feature out of the frontends and the api.
- Step 5: `manifest.merge` marks each capture `display` `shown` or `folded`; `milestones.json` seeds the four early captures.
- Step 6: the Showcase tab draws every named still (clock moments, then inspect stills) with each caption and result, a shared still showing all its captions, and folds `folded` captures into a `<details>` history under their milestone. The tests are in `tools/site/test_showcase.py`.
- Step 9: `know-your-enemy-seen` shows 0137's three behaviours and this spec's `seen-not-known` and `category-evidence`.
- Step 10: a still is one screen and lists every behaviour it shows (named after its one behaviour, else `screenshot<NN>`); the comment and the Showcase tab list them all; a bad block, a duplicate id or no `views.json` is `unknown`, not a failed capture.
