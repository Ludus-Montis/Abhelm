---
spec_type: code
issue: 137
status: draft
---

# Spec 0137: Know your enemy, seen

The first H1 slice (Decision 0137-1). A controlled character with authored knowledge
stands near camp and looks at three creatures. What each is shown as, and what the
character holds about it, comes from its knowledge, never from truth.

## Pre-mortem
- **Regret in a month:** building blind (weeks of anatomy, combat, journal and decay with
  nothing visible); a space model chosen hastily; tuning numbers before anyone has played.
- **Riskiest assumption:** the knowledge gap is fun, not frustrating. Its sharper form
  for this slice: what the character knows about what it can see, shown to the player,
  makes a known creature, a half-known one and an unknown one read differently and
  intriguingly. A glyph view is enough to judge it. Identification comes from knowledge
  and what the character can see, not from distance.
- **Cheapest test:** a predicted glyph view, judged by the owner in the design round
  (#137): answered, with changes folded into this spec. The sim then has to produce the
  same beliefs. Step 10 is its showcase.

## Context
- `docs/design/01-perception-and-presentation.md`: the renderer is the character's
  mind; identification tiers (§1); gated inspect panels with `?` slots (§6).
- `docs/design/02-knowledge-and-learning.md`: subjects, aspects and facts; names
  apart from recognition; "UI: the view just changes" (trust as colour).
- Decision 0039-1 (the api is the port, perception its adapter); Decision 0078-3 (body
  plans copied, classifications derived); Decision 0088-1 (entries by UUID and
  namespaced key).
- Out of scope, each with its own issue: forgetting (#139), learning through combat
  (#140), senses beyond sight and line of sight (#79), knowledge packs as backgrounds
  (#142), the interconnected world and its affordances (#141), creature forms and
  part-scoped traits (#81).

### The target view (from the round)
The character holds Recognition, traits and anatomy of `grey_wolf`; heard and seen facts
about `rat` (never spawned); `dog` as a size reference; the classification `reptile` and
nothing else about reptiles.

```
┌ Near camp ──────────────────────────────┐┌ You see ──────────────────────────────┐
│ " " . . . . . . . . . ♣ . . . . . . . . ││ w  a grey wolf                        │
│ " " " . . . . . . . . . . . . w . . . . ││ r  like a rat, about the size of a    │
│ " . . . . . . . . . . . . . . . . . . . ││    dog                                │
│ . . . . . . . @ . . . . . . . . . r . . ││ R  a reptile, about the size of a man │
│ . . ^ . . . . . . . . . . . . . . . . . ││                                       │
│ . . . . . . . . . . . . . . . . R . . . ││                                       │
└─────────────────────────────────────────┘└───────────────────────────────────────┘
```

One inspect panel shows the selected percept's elements, not prose: its traits and body
parts, each confirmed, heard, visible or `?`. For the wolf that includes the traits the
character holds even though sight can't reveal them (fears fire). The rat's body is
carried over from what the character knows of rats. The snake has no reference at all. No
panel says "nothing more".

| On screen | Truth (stays in the sim) | Belief (in `PerceivedView`) |
|---|---|---|
| `w` | `grey_wolf` | tier Kind, `grey_wolf`, facts confirmed and heard |
| `r` | `giant_rat`: bold, doesn't flee | tier Kind as likeness of `rat`, differs in size; rat facts carried over, keeping how held (some wrong in truth) |
| `R` | `giant_snake` | tier Category, `reptile`; parts and traits open |

### Qualitative questions
- **General rule:** recognition is one rule over every perceived creature and every
  held subject (Decision 0137-2). Sight is one rule over every tile and entity in range
  (0137-4). There are no special cases.
- **Order independence:** match ties go to the subject key; percept ids are minted in
  order of believed tile, then subject key; indistinguishable things give identical views
  whichever id they get. Every step with a rule has a test that reverses spawn and load
  order and compares.
- **Bounded work:** perception runs when an advance returns, not each tick. Sensing
  visits only tiles in sight range, through the occupancy index. Matching is bounded by
  held subjects × perceived elements.
- **Truth/belief:** frontends see only `PerceivedView`. A key the character doesn't hold
  never appears in it (step 10 asserts that `giant_rat` and `giant_snake` are absent).

## Decisions
- [0137-1](../docs/decisions/0137-1-h1-thin-slices.md): H1 as thin slices, this one first
- [0137-2](../docs/decisions/0137-2-recognition-by-best-overlap.md): recognition by best overlap
- [0137-3](../docs/decisions/0137-3-percepts-in-the-perceived-view.md): percepts, never entity ids
- [0137-4](../docs/decisions/0137-4-detail-map-tile-grid.md): a tile-grid detail map; sight is a range
- [0137-5](../docs/decisions/0137-5-seeded-knowledge-and-trusts.md): seeded knowledge, four trust marks

## Behaviours
Added in the design round on #278 and #275 (Decision 0275-1), after the slice was built:
what `know-your-enemy-seen` shows, as checks over its recorded perceived view.

```json behaviours
[
  {
    "id": "recognised",
    "shows": "A creature the character knows is recognised as its exact kind, with what is held about it",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 15, "y": 1 } } },
      "expect": { "tier": "kind", "subject": "grey_wolf", "likeness": null, "facts": { "trait:fears_fire": "confirmed" } }
    }
  },
  {
    "id": "likened",
    "shows": "A creature like one the character knows is likened to it, with how it differs and what is carried over",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "tier": "kind", "subject": "rat", "likeness": { "differing": ["size"] }, "description": { "descriptors": [{ "size_comparison": "dog" }, { "posture": "standing" }, { "motion": "still" }] }, "facts": { "trait:carries_sickness": "heard" } }
    }
  },
  {
    "id": "categorised",
    "shows": "A creature of a kind the character doesn't know is placed only by a classification it holds",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 16, "y": 5 } } },
      "expect": { "tier": "category", "subject": "reptile", "description": { "descriptors": [{ "size_comparison": "human" }, { "posture": "standing" }, { "motion": "still" }] } }
    }
  }
]
```

## Steps

### Step 1: Ground kinds and senses in content
**Needs:** none
**Touches:** `crates/abhelm-content/src/`, `schema/`, `content/grounds/`, `docs/reference/content-format.md`
**Pattern:** *Data-driven content* (strict JSON, a generated schema, entries by UUID and
key; Decisions 0078-1, 0088-1, 0105-1). A ground kind (`grass`, `brush`, `tree`, `camp`) is
an entry, so new ground needs no code. A trait gains `revealed_by`: the senses that can
reveal it (`sight` only, for now). Alternatives: hard-coded ground enum (a new ground is a
code change); a visibility flag on traits (can't grow into #79's open set of senses).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a `grounds` file with `grass` and `tree`, when content loads, then both are in the
  ground registry by key.
- Given a trait with `"revealed_by": ["sight"]`, when it loads, then sight reveals it; a
  trait without `revealed_by` is revealed by no sense.
- Given `"revealed_by": ["smell"]` for a sense not yet known, then load fails naming the
  entry and the sense.

Done when: `crates/abhelm-content/tests/grounds_and_senses.rs` is green.

### Step 2: Body plans and size in content
**Needs:** step 1
**Touches:** `crates/abhelm-content/src/`, `schema/`, `content/body_plans/`, `content/creatures/`, `docs/reference/content-format.md`
**Pattern:** *Composition by reference* (Decision 0078-1). A creature names one body plan;
a body plan is a list of parts, each with a part kind (`head`, `torso`, `leg`, `tail`,
`heart`), what it is inside of, and `revealed_by` (a heart is inside the torso and revealed
by no sense). A creature gains `size` (a `Length`). Alternatives: parts listed on each
creature (repeated for every quadruped); a full graph of connections (#81's subject).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a `quadruped` plan and `grey_wolf` naming it, when content loads, then the wolf
  has four `leg` parts and a `heart` inside its `torso`.
- Given a creature naming a missing plan, then load fails naming both.
- Given a part `inside` a part not in the plan, then load fails.
- Given `"size": 1.1`, then the wolf's size is 1.1 m.

Done when: `crates/abhelm-content/tests/body_plans.rs` is green.

Built as (PR #189): `body_plan` and `size` are optional on a creature (left out, never
`null`), so steps 3 and 7 handle a creature with no plan or no size; the anatomy slice
(#81) may make them required. A part's `inside` must name a part of its plan but is not
checked for cycles, so a walk up `inside` must bound itself.

### Step 3: Classifications in content
**Needs:** step 2
**Touches:** `crates/abhelm-content/src/`, `schema/`, `content/classifications/`, `docs/reference/content-format.md`
**Pattern:** *Specification* (a predicate as data). A classification lists required traits
and required part kinds with counts (`reptile`: trait `scaled`; `quadruped`: 4 `leg`),
and `abhelm-content` exposes `fits(classification, traits, parts)`. This is a first cut of
#81 question 3; near misses stay with #81. Alternatives: classification rules in code (not
data-driven); classifications as traits (0078-3 says they are derived, never held).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given `quadruped` requiring 4 `leg`, then the wolf's plan fits it and a two-legged plan
  doesn't.
- Given `reptile` requiring `scaled`, then a creature with `scaled` fits it whatever its
  parts.
- Given a classification requiring an unknown trait, then load fails.

Done when: `crates/abhelm-content/tests/classifications.rs` is green.

Built as: a part count is exact (`quadruped` needs exactly 4 `leg`; a six-legged plan
doesn't fit), required traits are held at any level, and part kinds a classification
doesn't name are free. `fits` takes the expanded traits and any part kinds, so a plan,
a copied body or (step 7) perceived parts all go through it. A count of 0 means none of
that kind. "At least" counts and near misses are #81's. Step 7 must say how a partly
perceived creature (some traits or parts unseen) maps to the Category tier: `fits` on
only what is perceived answers false, not "maybe".

### Step 4: Detail map and positions behind the space module
**Needs:** step 1
**Touches:** `crates/abhelm-sim/src/space/`, `crates/abhelm-sim/src/sim/`, `crates/abhelm-scenario/src/`, `docs/reference/scenario-format.md`
**Pattern:** *Facade* over a *uniform grid* with an occupancy index (Decision 0137-4). Only
`space` knows positions are tiles. It answers `position`, `distance` (a `Length`) and
`within(position, range)`, and keeps tile → entities current on spawn, despawn and move.
The scenario gains `map` (rows of ground keys, and a tile size) and a `position` per
actor. Alternatives: positions as a plain component that callers scan (unbounded and spread
everywhere); a spatial library (more than a grid needs).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a 24×10 map and an actor at (7, 3), when `within((7,3), 5 m)` is asked, then it
  returns the entities within 5 m, and visits only tiles in that range.
- Given two actors spawned in either order, then `within` returns the same set.
- Given an actor placed off the map, then the scenario fails to load, naming the actor.
- Given a snapshot taken and restored, then positions and the occupancy index agree.

Done when: `crates/abhelm-sim/tests/space.rs` is green.

### Step 5: Held knowledge seeded from the scenario
**Needs:** steps 3, 4
**Touches:** `crates/abhelm-sim/src/mind/`, `crates/abhelm-scenario/src/`, `docs/reference/scenario-format.md`
**Pattern:** *Component as state* (Decision 0004-1). The controlled character's held facts
are a `Knowledge` component of its entity, its mind, and are snapshotted like any
component. The scenario's `knowledge` lists facts: subject key, what the fact is about
(`recognition`, a trait key, a part kind), and evidence (`seen`, `heard`) (Decision
0137-5). Alternatives: knowledge kept in perception (lost from snapshots; NPC minds would
need it again); knowledge packs in content (#142).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a scenario seeding `grey_wolf` recognition (seen) and `rat` trait
  `carries_sickness` (heard), when it loads, then the character's `Knowledge` holds both
  with their evidence.
- Given a fact naming an unknown subject, then the scenario fails to load, naming it.
- Given a snapshot round trip, then the knowledge is unchanged.

Done when: `crates/abhelm-sim/tests/knowledge_seed.rs` is green.

### Step 6a: Bodies copied at spawn, and the character's tile
**Split at build:** step 6 needed each creature's parts and size in the sim, which no step
put there, and the character's tile (the owner, on #150). The owner chose to split it: 6a
puts them in the sim, 6b senses from them.
**Needs:** steps 2, 4
**Touches:** `crates/abhelm-sim/src/body/`, `crates/abhelm-sim/src/sim/`, `crates/abhelm-sim/src/snapshot/`, `crates/abhelm-scenario/src/`, `crates/abhelm-content/src/body_plans.rs`, `docs/reference/scenario-format.md`
**Pattern:** *Prototype* (copy on spawn, Decision 0078-3) into a *component as state*
(Decision 0004-1). The scenario copies a creature's body plan and size into a `Body`
component of its entity; from then on the creature owns it and nothing points back at the
plan. The scenario gains a required top-level `character: { position }`, and the
controlled character is placed there. Alternatives: perception reads bodies from content
through the launcher (perception would read content, not truth, and a changed body would
be missed); the plan kept by reference (0078-3 rejects it).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given `grey_wolf` naming `quadruped` and `"size": 1.1`, when the scenario builds, then
  the wolf's body has four `leg` parts, a `heart` inside its `torso` revealed by no sense,
  a `head` revealed by sight, and size 1.1 m.
- Given a snapshot round trip, then every body is unchanged.
- Given the actors spawned in reverse order, then the bodies by tile are equal.
- Given `character.position` (2, 0), then the controlled character stands on (2, 0).
- Given no `position`, or one off the map, then the scenario fails to load, naming it.

Done when: `crates/abhelm-scenario/tests/body_copied.rs` is green.

### Step 6b: Sensing by sight in range
**Split at build:** the second half of step 6 (see 6a). It senses from the controlled
character's tile and reads each entity's `Body` (parts, `revealed_by`, size).
A part's `inside` chain may loop (content doesn't check it), so any walk up it bounds
itself.
**Needs:** step 6a
**Touches:** `crates/abhelm-perception/src/sense/`
**Pattern:** *Pipes and filters*, stage 1 of perception (sense → recognise → present). A
pure function of sim state and the controlled character: the tiles in sight range and, for
each entity on them, its tile, size, and the traits and parts sight reveals (Decision
0137-4). Its output is perception-internal and never crosses the port. Alternatives: one
function from sim state to `PerceivedView` (untestable stages; truth and belief mixed in
one place).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a wolf 4 m away and a sight range of 10 m, then it is sensed with `furred` (sight)
  and its legs, head and tail, but not `fears_fire` or its heart.
- Given a creature 12 m away, then it is not sensed.
- Given the same world spawned in reverse order, then the sensed set is equal.

Done when: `crates/abhelm-perception/tests/sense_sight.rs` is green.

### Step 7: Recognition by best overlap
**Needs:** steps 5, 6b
**From step 6b:** `Sensed::things` is ordered by what is sensed (tile, traits, parts,
size), never by id or spawn order; recognition still treats it as a set and never lets
that order decide an outcome.
**Touches:** `crates/abhelm-perception/src/recognise/`
**Pattern:** *Pipes and filters*, stage 2; the match is a *rule over all candidates*
(Decision 0137-2): exact kind, then likeness, then category, then unknown, with ties by
subject key. It yields the tier, the matched subject, the differing elements, the size
comparison, and each fact with its trust mark (confirmed, heard, visible, open).
Alternatives: an authored taxonomy; exact matches only; a weighted score (all rejected in
0137-2).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given held `grey_wolf` recognition and a sensed grey wolf, then tier is Kind, subject
  `grey_wolf`, its held trait `fears_fire` confirmed, and its unheld aspects open.
- Given held `rat` and a sensed giant rat that differs only in size, then tier is Kind as
  a likeness of `rat`, the difference is size, and rat facts keep how they are held (Decision 0297-1).
- Given held classification `reptile` only and a sensed giant snake, then tier is
  Category, subject `reptile`, and its parts and traits are open.
- Given nothing held that matches, then tier is Unknown.
- Given two held kinds sharing as many elements, then the lower subject key wins.
- Given held `dog` (0.6 m) and `human` (1.7 m), then a 0.7 m creature reads "about the
  size of a dog".

Done when: `crates/abhelm-perception/tests/recognise.rs` is green.

Note from step 5: held part facts name their kind as `PartKindId`, content's `PartKind`
key as a string, because the sim doesn't depend on content; the launcher checks it at
load. Comparing them with perceived parts needs the same key on both sides: either
perceived parts carry `PartKindId`, or `PartKind` moves to a crate the sim and content
share (as `Sense` did in step 1). Decide that here.

**Decided at build:** perceived parts carry `PartKindId` (step 6a already put it in `Body`),
so held part facts, sensed parts and subjects compare by the same key; `PartKind` stays in
content. Also settled at build, for the owner to confirm on the PR: a subject's elements
come from content through a `Subjects` input the launcher builds (like the trait
registry), since open aspects and typical sizes are not held facts; parts compare as a
count per kind; sizes are equal only when equal (a tolerance waits for playtesting); the
size comparison is among held Recognition kinds.

### Step 8: Percepts in the perceived view
**Needs:** step 7
**From step 6b:** `sense::by_sight` takes `sight_range` as an argument, and nothing in
the sim holds it yet; this step supplies it from one place (the 15 m of step 10).
**Touches:** `crates/abhelm-api/src/`, `crates/abhelm-perception/src/sim_port.rs`, `crates/abhelm-perception/src/present/`
**Pattern:** *Anti-corruption layer* at the port (Decision 0039-1) with an *identity map*
from percept id to what it last matched (Decision 0137-3). `PerceivedView` gains the
tiles in sight and the percepts. Ids are minted in order of believed tile then subject
key, and kept while a percept stays matched. Alternatives: entity ids (leak truth); list
positions (selection jumps).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given three creatures in sight, when the port advances, then the view holds three
  percepts with tiles, tiers, subject keys and facts, and the tiles in sight.
- Given the next advance with nothing moved, then each percept keeps its id.
- Given a creature that leaves sight and returns, then it gets a new id.
- Given any view, then no `EntityId` and no unheld subject key is reachable from it.
- Given the world spawned in reverse order, then the views are equal.

Done when: `crates/abhelm-perception/tests/perceived_view.rs` is green.

Note from step 7: `recognise` takes `Subjects` (each subject's traits and body, or a
classification's requirements), and only a launcher can build it from content. This step
passes it to the sim port alongside the trait registry, and builds it from
`CheckedContent` (creatures with their plans, and classifications).

**Decided at build**, for the owner to confirm on the PR: a percept keeps its id while
everything believed about it (tile, subject, tier, likeness, size comparison, facts) is the
same from one view to the next; a thing that moves gets a new id until tracking motion is
designed (nothing moves yet). The scenario gives the character's sight range as
`character.sight_range` in metres (left out, 0), so step 10 only writes it. The port has
its own key and mark types mirroring perception's, since `abhelm-api` depends on no truth
crate. `SimPort::new` takes the perception inputs (`Perception`), and `SimPort::sim_mut`
lets a launcher or test change truth between advances.

### Step 9: Glyph view: map, list and inspect panel
**Needs:** step 8
**Touches:** `frontends/abhelm-glyph/src/`
**Pattern:** *Passive view* (presentation model): a pure render from `PerceivedView` plus a
frontend-side selection to a ratatui buffer. Glyphs are the frontend's own table from
subject key, then classification, then `?`. Trust marks show as styles (confirmed bold,
heard plain, visible green, open `?`). For a replay, the glyph frontend renders the map frame
and then one inspect frame per percept in list order. Alternatives: glyphs in content (ties
content to one frontend); prose descriptions (the owner asked for elements, not prose).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the slice's view, when rendered at 80×24 on ratatui's test backend, then the
  buffer matches the golden frame, with `w`, `r`, `R`, `@` and the ground.
- Given the rat's percept selected, then the panel lists rat traits and parts marked
  as held (carried over, Decision 0297-1) and size "about the size of a dog", and has no "nothing more" line.
- Given an unknown subject key, then its glyph is `?`.

Done when: `frontends/abhelm-glyph/tests/render.rs` is green.

**Decided at build**, for the owner to confirm on the PR: the view gained `character_at`
(the character's own tile, so `@` can be drawn; step 8 left it out). A size comparison shows
only when the percept is not an exact kind (the wolf's size goes without saying). An open
fact shows as a bare `?`, not its key; a row with no facts shows one `?`. Facts are named
by their keys in words (`carries sickness`), since content has no display names yet. The
inspect screens of a replay come after the clock's screens, as `inspect<NN>.ppm`. The glyph
table (`abhelm-glyph`'s `glyphs`) holds the slice's subjects and grounds; content that adds a
subject or ground adds its glyph there, or it draws `?`.

Note from step 8: a percept keeps its id only while everything believed about it is
unchanged, so a selection drops when a belief about the selected thing changes (a fact
learned, a move). Percept ids are not in the snapshot: after a load they are minted
afresh, so a frontend holds no id across a load.

### Step 10: Showcase: three creatures, three kinds of knowing
**Needs:** steps 8, 9; spec 0003 step 7
**Touches:** `scenarios/know-your-enemy-seen.json`, `content/creatures/`, `content/traits/`, `content/body_plans/`, `crates/abhelm-scenario/tests/know_your_enemy_seen.rs`
**Pattern:** *Golden-run scenario* (a seed plus a command script, with a snapshot of the
end state and its digest). Alternatives: unit tests only (no showcase for Gate 2).
**Priority:** P1
**Commit type:** feat

**Showcase scenario:**
- Content: `grey_wolf`, `rat`, `giant_rat` (a rat's traits and plan, size 0.7 m),
  `giant_snake` (`scaled`, a serpent plan), `dog` and `human` (size references), traits
  `furred`, `scaled`, `fears_fire`, `carries_sickness`, `flees_when_cornered`.
- Map: 24×10 near camp, with brush, a lone tree and a camp tile. The character is at
  (7, 3) with a 15 m sight range. The wolf, giant rat and snake are in sight.
- Seeded knowledge: `grey_wolf` recognition, traits and anatomy (seen); `rat` recognition
  and anatomy (seen) and `carries_sickness`, `flees_when_cornered` (heard); `dog` and
  `human` recognition (seen); classification `reptile` (heard).
- Script: one `Wait`, so the replay renders the map, then each percept's inspect panel.
- Then: the view matches the target view in this spec; `giant_rat` and `giant_snake` keys
  appear nowhere in any view; reversed spawn order gives the same digest.

Done when: `tests/know_your_enemy_seen.rs` is green and the capture shows the replay.

Note from step 7: best overlap tries every held kind before any classification, so a giant
snake sharing a visible part kind (a `head`, a `tail`) or a size with `grey_wolf`, `rat` or
`dog` reads as a likeness of that kind, not as "a reptile". The content here must keep the
snake's visible elements apart from the held kinds', or the owner settles the order in a
new Decision.

### Step 11: Inspect screens in the showcase clip and stills
**Raised by:** #249 (triage 2026-12-10). The capture writes `inspect<NN>.ppm` (step 9), but
`ci/showcase/capture.sh` encodes only `screen*.ppm`, so no clip or still shows the inspect
panel, and step 10's "the capture shows the replay" is met without the knowledge gap.
**Needs:** step 10
**Touches:** `ci/showcase/capture.sh`, `ci/showcase/entry.py`, `ci/showcase/test_entry.py`, `ci/showcase/README.md`, `docs/reference/glossary.md`
**Pattern:** *Pipes and filters* in the capture pipeline: `entry.py` decides which screens
the clip holds, and in what order, from `capture.json` (a pure function, tested), and
`capture.sh` only feeds that list to ffmpeg. The inspect screens follow the clock screens,
each held for a fixed time, and each gets a capture moment of its own (`inspect01`, …).
The replay and the glyph frontend are unchanged. Alternatives: the clock screens cycle the
selection (changes the replay, which the owner turned down at triage); stills of the inspect
screens only, with no clip time (the clip is what a reviewer watches).
**Priority:** P2
**Commit type:** fix

Scenarios:
- Given a `capture.json` with N clock screens and `inspect_screens` 3, when the clip's
  frames are listed, then the N clock screens come first, in order, then each inspect screen
  repeated for its hold time, in percept order.
- Given `inspect_screens` 3, when the stills are listed, then they are `first`, `key`,
  `midpoint`, `last`, then `inspect00`, `inspect01`, `inspect02`, each cut at its inspect
  screen.
- Given `inspect_screens` 0 or absent, then the clip and the stills are as before.

Done when: `ci/showcase/test_entry.py` is green, and the PR's showcase capture for
`know-your-enemy-seen` shows the wolf, the rat and the snake each in the inspect panel. The
glossary's Capture moment names the `inspect<NN>` moments.

### Step 12: The grey wolf fears fire
**Raised by:** #250 (triage 2026-12-10), step 10's "Not met": the wolf's `fears_fire` is
seeded as knowledge, but `grey_wolf` has no such trait, so the view doesn't show it. The
owner decided to add the trait and accept the golden change.
**Needs:** step 10
**Touches:** `content/creatures/wolves.json`, `crates/abhelm-scenario/tests/snapshots/`, `crates/abhelm-scenario/tests/know_your_enemy_seen.rs`
**Pattern:** *Data-driven content* (Decision 0078-3's prototypes): the trait is data on the
creature, so no code changes. The golden snapshots that change are reviewed and accepted
in the same PR. Alternatives: drop `fears_fire` from the seeded knowledge (the showcase then
shows no held trait on the wolf); a showcase-only wolf kind (two wolves to keep in step).
**Priority:** P2
**Commit type:** fix

Scenarios:
- Given the showcase, when the view is built, then the wolf's percept lists `fears_fire`
  marked confirmed.
- Given `core-tech-two-wolves`, when it runs, then it matches its updated golden snapshot,
  and the change is only the wolf's traits (no change in the fight's outcome, or the PR says
  why).

Done when: `crates/abhelm-scenario/tests/know_your_enemy_seen.rs` and `golden.rs` are green
with the updated snapshots.

## Built
- Step 1: grounds as content entries (`content/grounds/`, `CheckedContent::grounds`) and `revealed_by` senses on traits (`Sense::Sight`).
- Step 2: body plans as content entries (`content/body_plans/`, `CheckedContent::body_plans`; parts with `PartKind`, `inside` and `revealed_by`); `body_plan` and `size` (a `Length`) on creatures, both optional for now.
- Step 3: classifications as content entries (`content/classifications/`, `CheckedContent::classifications`; required `traits` and exact `parts` counts) and `fits(classification, traits, parts)`; the `scaled` trait (`content/traits/coverings.json`).
- Step 4: a tile-grid detail map behind `abhelm_sim::space` (`DetailMap`, `TilePosition`, an occupancy index; `Sim::place`, `position`, `distance`, `within`), distances as `Length`, the map in the snapshot (save version 3) and a scenario's `map` and actor `position`.
- Step 5: held facts as the `Knowledge` component in `abhelm_sim::mind` (`HeldFact`: `SubjectId`, `Aspect::{Recognition, Trait, Part}`, `Evidence::{Heard, Seen}`; a fact held twice keeps its stronger evidence), seeded from a scenario's optional `knowledge` and checked against content (`abhelm_scenario::build` exposes the unrun sim); the `knowledge` component in the snapshot (save version 4).
- Step 6a: a creature's body as the `Body` component in `abhelm_sim::body` (`Part`: `PartKindId`, `inside`, `revealed_by`; `size`), copied from its plan at spawn by the scenario (`PartKind::key`); `PartKindId` moved from `mind` to `body` (re-exported); the `body` component in the snapshot (save version 5); a scenario's required `character.position`, where the controlled character is placed.
- Step 6b: sensing by sight as stage 1 of perception (`abhelm_perception::sense::by_sight`, `Sensed`, `SensedThing`): the tiles within the sight range of the controlled character's tile and, for each other entity on them, its tile, size and the expanded traits and body parts that list `sight`; no entity ids; `Sense` and `CheckedTrait` re-exported from `abhelm_sim::traits`.
- Step 7: recognition as stage 2 of perception (`abhelm_perception::recognise::recognise`, `Recognised`): exact kind, then likeness (most shared visible elements: traits, part counts per kind, size), then a fitting classification, then unknown, ties by subject key; `Likeness` with its differing `PerceivedElement`s, a `SizeComparison` to the nearest held kind, and each aspect of the matched subject with a `TrustMark`; subjects as content describes them come in as `Subjects` (`Subject::{Kind, Classification}`).
- Step 8: the perceived view (`abhelm_api::PerceivedView`: `tiles` as `TileInSight`, `percepts` as `Percept` with a `PerceptId`, the port's own mirrored keys and marks), built by stage 3 of perception (`abhelm_perception::present::view`) with the `PerceptIds` identity map; `SimPort::new(sim, Perception)` runs sense → recognise → present when an advance returns; the launcher builds `Perception` from content (subjects from creatures and classifications) and the scenario's optional `character.sight_range`.
- Step 9: the glyph view (`abhelm-glyph`, now a library behind its binary): `screen::draw` lays out a status line, the map of the tiles in sight (`map`, two cells a tile, `@` at the view's new `character_at`, cropped around the character), the list of percepts (`percept_list`) and the inspect panel for a frontend-side selection (`inspect`, trust marks as styles); glyphs from the frontend's own table (`glyphs`); a capture ends with one `inspect<NN>.ppm` per percept, counted as `inspect_screens` in `capture.json`.
- Step 10: the showcase `scenarios/know-your-enemy-seen.json` (24×10 near camp, character at (7, 3), 15 m sight) with content for `rat`, `giant_rat`, `giant_snake`, `dog`, `human`, the `serpent` plan (parts not revealed by sight, so the snake shares no visible element with a held kind) and traits `furred`, `fears_fire`, `carries_sickness`, `flees_when_cornered`; `crates/abhelm-scenario/tests/know_your_enemy_seen.rs` asserts tiers, the target view's likeness, size comparisons and trust marks, absent keys, and that reversed spawn order gives the same view (not the same run digest: entity ids follow spawn order). Not met: the wolf's `fears_fire` is seeded as knowledge but `grey_wolf` has no such trait in content (adding it changes the core-tech golden), so the view does not show it; the owner decides.
- Step 11: the showcase clip holds the clock's screens, then each `inspect<NN>.ppm` for 3 s (`entry.py frames`, `HOLD_FRAMES`), and each inspect screen gets a still, the capture moment `inspect<NN>` (`entry.py stills` now gives each still's screen file); the PR comment shows every still in order. Decided at build: the inspect moments count from 00, like their files (the step's scenario said `inspect01`); the site's Showcase tab still shows only the clock stills.
- Step 12: `grey_wolf` holds `fears_fire` in content (`content/creatures/wolves.json`), so the showcase shows the wolf's held trait confirmed and step 10's "Not met" is met; the `core-tech-two-wolves` and `know-your-enemy-seen` golden snapshots change only in the wolf's traits; the wolf's checks moved to their own test, `the_wolf_reads_as_its_kind_with_its_held_trait_confirmed`.
