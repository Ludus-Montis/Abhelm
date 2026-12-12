---
spec_type: code
issue: 342
status: draft
---

# Spec 0342: The world shown as believed

The map stops handing the player detail the character doesn't know. Everything drawn has a
belief source in the perceived view: ground is recognised like creatures, a thing's form gets
more specific as the character identifies it, and how distinctly it is sensed limits how much
of it is made out, never how clearly it is drawn. The look is judged from mock stills before an engine is picked, and the
glyph frontend's look becomes a theme. Raised by #342; takes in #279 and the look half of #5.

## Pre-mortem
- **Regret in a month:** all four the owner named: an engine picked on paper; visuals drawn
  before the API could carry them; the glyph look set hard by #341's playable loop; and a
  round too wide to build. This spec answers them in order: mock stills before an engine
  (step 1); the view carries distinctness, spread and perceived ground before any frontend
  draws them (step 2, and spec 0341 step 5 for ground); a theme keyed by belief, not glyph
  tables in code (step 4); and
  3D, travel at scale, fog and light, and the engine spike are all left to their own rounds.
- **Riskiest assumption:** that uncertainty can be drawn on the map itself (tier, how
  distinctly a thing is sensed, an uncertain place), without the player opening the Inspect
  panel.
- **Cheapest test:** step 1. Mock SVG stills drawn from a real perceived view, hand-edited
  with tier, distinctness and spread, in two or three candidate looks, for the owner to judge
  before any engine work.

### Pre-mortem, second round (distance limits detail, 2026-12-12)
Decisions 0342-5 and 0342-6 replaced "distinctness as clarity" after the owner judged the
mock stills. This round settled the detail rule, rewrote steps 5 and 6, and added steps 7
and 8.
- **Regret in a month:** the mocks' placeholder bands built as the rule; `creature` made an
  authored identity or a code case; the map and Inspect disagreeing on what is made out.
  Answered by Decision 0342-7 (a rule from scale, not bands), 0342-8 (`creature` is a
  classification with a positive cue, held as common knowledge), and one made-out set read
  by both (step 7).
- **Riskiest assumption:** that one scale per element (a power-of-2 class) is enough to say
  how far each is made out.
- **Cheapest test:** step 7, a perception test before any frontend work. A grey wolf at 2,
  8 and 14 m is recognised as its kind, a quadruped and unknown, and a snake held only as a
  reptile stays a reptile up close. The owner: the details made out through the senses
  drive what a thing is taken to be, and that one result feeds Inspect and the map, which
  only points at the glyph, sprite or model it wants.

## Context
**The player can now:** see on the map how well their character knows what is around
them. Nothing is faded: a thing far off shows less of what it is. A wolf reads `?` at the
edge of sight, `q` (something four-legged) nearer, and a wolf close by, and Inspect lists
only what is made out at that range. A tile far off shows only its colour, and a near one
its ground. Ground the character doesn't recognise no longer reads as its true kind. A player can also swap
the whole look with a theme file.

- Issue #342 and its triage note. Decisions 0342-1, 0342-2 and 0342-4 to 0342-8 (0342-3
  is superseded by 0342-6). Builds on 0137-2
  (recognition), 0137-3 (percepts; its ground clause superseded by 0342-2), 0341-4 (ground perceived, built by spec 0341 step 5), 0275-5 and
  0297-1 (trust marks), 0078-2 (traits on any holder), and design 01 (techniques 1 and 3).
- The audit on #342: the view handed over every tile's true `GroundId`; positions are exact
  and nothing could carry uncertainty; the map showed nothing of tier or distinctness.
- Runs beside #341 (the playable loop). Both touch `frontends/abhelm-glyph/src/`, so the
  glyph steps here and #341's input steps must not run at the same time.
- Out of scope, each with its own issue: the space going 3D (#213, direction in 0342-1);
  travel at scale and getting lost (#350); fog, light and acuity changing distinctness and
  spread (#79); remembered tiles fading (#139); the engine spike (#5), after step 1's
  look Decision; a browser build and WASM (#344); colour as a percept (#300).

### Qualitative questions
- **General rule:** distinctness is one rule over every percept and tile in sight
  (1 − distance ÷ sight range). What is made out is one rule over every element of every
  thing and tile: its scale class against the sense's resolution (Decision 0342-7).
  Recognition runs on that set for creatures and grounds alike. The ladder comes from
  classification requirements, not from a tree or a case (Decision 0342-8). The no-leak
  check holds for every frontend.
- **Order independence:** distinctness, spread and the made-out set depend only on the
  character and the thing. The form chain is ordered by requirements, then key. Ground recognition depends only on the ground's traits and what the character
  holds. A theme is a lookup. Nothing depends on creation order.
- **Bounded work:** distinctness is one division per percept and tile in sight, already
  bounded by sight range. The made-out filter is one comparison per element of each thing in
  sight. Ranking the form chain is over held classifications, sorted once per percept.
  Ground recognition, once per distinct ground in sight per view, is
  spec 0341 step 5's.
- **Truth/belief:** this slice exists to close the leaks. After spec 0341 step 5 no ground key
  passes through. Step 3's test proves two truths with one belief draw alike. The mock
  renderer reads only a perceived-view fixture.
- **Pillars:** "Everything speaks through the character" now reaches the map, not only the
  Inspect panel. Pillar 1 (knowledge is earned) shows as forms that sharpen as the
  character learns and as things draw near. Misreading a far wolf as a rat is allowed:
  belief can be wrong.

## Decisions
- [0342-1](../docs/decisions/0342-1-space-3d-view-2d.md): the sim's space is headed for
  3D; the view is a 2D projection; new API fields don't assume 2D.
- [0342-2](../docs/decisions/0342-2-a-view-draws-only-belief.md): a view draws only what
  the perceived view carries, ground included (ground is perceived by Decision 0341-4).
- [0342-3](../docs/decisions/0342-3-tier-as-form-distinctness-as-clarity.md): tier as
  form, distinctness as clarity, a spread on each percept; the look is judged before an
  engine. Superseded by 0342-6.
- [0342-4](../docs/decisions/0342-4-frontend-look-as-data.md): a frontend's look is a
  theme.
- [0342-5](../docs/decisions/0342-5-the-h1-look.md): the H1 look: soft tiles, figures as
  bare glyphs, nothing faded, no captions on the map.
- [0342-6](../docs/decisions/0342-6-distance-limits-detail.md): distinctness limits what
  is made out, not how clearly it is drawn.
- [0342-7](../docs/decisions/0342-7-made-out-by-scale.md): what is made out is set by
  scale class against the sense's resolution; naming a kind needs a made-out trait.
- [0342-8](../docs/decisions/0342-8-classification-ladder-and-form-chain.md):
  classifications form a ladder by their requirements; common knowledge; a percept carries
  a form chain.

## Behaviours

The showcase scenario `shown-as-believed` puts the character at (4, 3) with a sight range
of 15 m on 1 m tiles. Three grey wolves stand at (6, 3), (12, 3) and (18, 3): 2 m, 8 m and
14 m away. A giant snake lies at (4, 5), 2 m away. Grass covers the map except a camp tile
at (5, 4). The character holds grass, grey wolf and reptile, plus common knowledge
(Decision 0342-8). They hold nothing about camp ground or giant snakes.

With sight's finest class −5 and span 6 (Decision 0342-7), the smallest class made out is
−5 at 2 m, −2 at 8 m and 0 at 14 m. A grey wolf is class −1: its silhouette is at −1, and
its fur and breathing at −3.

```json behaviours
[
  {
    "id": "near-kind",
    "shows": "A thing close by is made out as its kind",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 6, "y": 3 } } },
      "expect": { "forms": ["grey_wolf", "quadruped", "creature"], "spread": 0.0 }
    }
  },
  {
    "id": "mid-body-form",
    "shows": "The same kind further off is made out only by its silhouette",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 12, "y": 3 } } },
      "expect": { "forms": ["quadruped"] }
    }
  },
  {
    "id": "far-unknown",
    "shows": "Near the edge of sight, nothing is made out beyond size",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "forms": [], "scale_class": -1 }
    }
  },
  {
    "id": "known-as-category",
    "shows": "Knowledge sets how a thing is relayed: a snake held only as a reptile is a reptile up close",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 4, "y": 5 } } },
      "expect": { "forms": ["reptile", "creature"] }
    }
  },
  {
    "id": "ground-near-made-out",
    "shows": "A near tile's ground is made out and recognised",
    "check": {
      "moment": "last",
      "select": { "in": "tiles", "where": { "at": { "x": 4, "y": 2 } } },
      "expect": { "ground": { "forms": ["grass"] } }
    }
  },
  {
    "id": "ground-far-colour-only",
    "shows": "A far tile shows only its colour",
    "check": {
      "moment": "last",
      "select": { "in": "tiles", "where": { "at": { "x": 15, "y": 3 } } },
      "expect": { "ground": { "forms": [], "description": { "descriptors": ["green"] } } }
    }
  },
  {
    "id": "ground-unknown",
    "shows": "A ground the character holds nothing about shows no kind",
    "check": {
      "moment": "last",
      "select": { "in": "tiles", "where": { "at": { "x": 5, "y": 4 } } },
      "expect": { "ground": { "forms": [], "description": { "identified_as": null } } }
    }
  }
]
```

The descriptor and field names follow `abhelm-api` as built by step 2, step 8 and spec
0341 step 5. Rename them in this block if those steps name them differently, and keep the
values.

## Steps

### Step 1: Mock stills of the candidate looks
**Needs:** none
**Touches:** `xtask/src/mock_stills.rs`, `xtask/src/main.rs`, `xtask/tests/mock_stills.rs`, `xtask/tests/fixtures/mock_stills/`, `docs/design/mocks/0342/`
**Pattern:** *Spike / throwaway prototype* behind a *read-only adapter*: an xtask reads a
perceived-view JSON fixture and writes SVG stills, one per candidate look. It is the
cheapest test of the riskiest assumption and is deleted or kept as a tool once the look is
picked. Alternatives: an engine spike now (picks an engine on paper, the owner's first
regret); a published page with sliders (not in the repo or in CI); hand-drawn mock-ups (not
drawn from real belief data).
**Priority:** P1
**Commit type:** feat
**Model:** opus

Scenarios:
- Given a fixture taken from the `know-your-enemy-seen` view at tick 1000, hand-edited to
  include an unknown percept, a percept with distinctness 0.3 and one with a 2 m spread,
  When `cargo xtask mock-stills` runs, Then it writes one SVG per look (`glyph`, `flat`,
  `soft`) into `docs/design/mocks/0342/`, each drawing every tile and percept in the
  fixture and nothing else.
- Given the same fixture, Then no SVG contains a key absent from the fixture (such as
  `giant_rat`).
- Given each look, Then the unknown percept draws as a size-class silhouette, the category
  percept in a generic form, the kind percepts as their kind, distinctness as opacity, and
  a spread as an area.

Done when: `xtask/tests/mock_stills.rs` goes red to green, the SVGs are in the PR, and the
owner has picked a look in review, recorded in the same PR as a Decision draft
(`0342-5-the-h1-look.md`). Until the owner picks, the PR stays a draft.

### Step 2: A percept and a tile carry distinctness; a percept carries a spread
**Needs:** none
**Touches:** `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/distinctness.rs`, `crates/abhelm-perception/tests/fixtures/`, `crates/abhelm-scenario/tests/snapshots/`, `frontends/abhelm-glyph/tests/golden/`, `docs/reference/glossary.md`
**Pattern:** *Presentation model* (Decision 0342-3): presentation computes distinctness as
one rule over everything in sight and puts it, with a spread, on the port's types, so no
frontend computes or invents it. `Distinctness` is a 0–1 newtype in `abhelm-api`; spread is
a `Length` (Decision 0342-1). Alternatives: compute distinctness in each frontend from
positions (frontends would need the sight range and would diverge); reuse a fact's
`Clarity` (a different idea: how well a fact is held).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the character at (4, 3) with a 15 m sight range and creatures 3 m and 9 m away,
  When the view is presented, Then their distinctness is 0.8 and 0.4.
- Given a tile at the edge of sight, Then its distinctness is 0.0, and the character's own
  tile's is 1.0.
- Given anything seen, Then its spread is 0 m.

Done when: `crates/abhelm-perception/tests/distinctness.rs` goes red to green; goldens that
gain the fields are updated.

### Step 3: Two truths with one belief draw alike
**Needs:** step 2, spec 0341 step 5
**Touches:** `crates/abhelm-scenario/tests/no_leak.rs`, `crates/abhelm-scenario/tests/fixtures/no_leak/`, `frontends/abhelm-glyph/Cargo.toml` (dev-dependency only, if needed)
**Pattern:** *Metamorphic test* (Decision 0342-2): it varies truth while keeping belief fixed
and asserts the output doesn't change, which checks the no-leak rule over every field
without listing them. Alternatives: a field-by-field audit (misses the next field added);
the existing "truth key absent" assertion (catches only keys, not shapes or positions).
**Priority:** P1
**Commit type:** test

Scenarios:
- Given two scenarios alike except that one has a `giant_rat` and the other a different
  creature kind with the same perceived elements and size, and a ground under another key
  with the same traits, When both advance to tick 1000, Then their perceived views are
  equal, and the glyph screens rendered from them are byte-identical.
- Given a third scenario where the creature differs in a perceived element, Then the views
  differ (the test can fail).

Done when: `crates/abhelm-scenario/tests/no_leak.rs` goes red to green.

### Step 4: The glyph frontend's look is a theme
**Needs:** spec 0341 step 5
**Touches:** `frontends/abhelm-glyph/src/glyphs.rs`, `frontends/abhelm-glyph/src/theme.rs`, `frontends/abhelm-glyph/src/inspect.rs`, `frontends/abhelm-glyph/src/main.rs`, `frontends/abhelm-glyph/themes/default.json`, `frontends/abhelm-glyph/tests/theme.rs`, `frontends/abhelm-glyph/tests/golden/`, `docs/reference/glossary.md`
**Pattern:** *Data-driven configuration* (Decision 0342-4): a theme maps belief keys (subject,
ground subject, tier, trust mark, distinctness band) to glyphs and styles. The default is
embedded with `include_str!`, and `--theme <file>` overrides it. Alternatives: keep match
tables in code (every colour change is a code change); a theme keyed by truth kinds (leaks).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given the default theme, When the `likened` still is rendered, Then a `heard` fact is
  yellow and a `confirmed` one is not (#333).
- Given a theme file mapping `grey_wolf` to `W`, When run with `--theme`, Then the wolf
  draws as `W`.
- Given a subject key not in the theme, Then it draws as its tier's form, and as `?` if the
  tier has none.
- Given the default theme, Then every screen matches the goldens from before the change,
  except heard's colour.

Done when: `frontends/abhelm-glyph/tests/theme.rs` goes red to green. Closes #333.

### Step 5: The glyph map draws the form chain, made out by distance
**Needs:** step 4, step 8
**Touches:** `frontends/abhelm-glyph/src/map.rs`, `frontends/abhelm-glyph/src/theme.rs`, `frontends/abhelm-glyph/src/inspect.rs`, `frontends/abhelm-glyph/themes/default.json`, `frontends/abhelm-glyph/tests/form_chain_drawn.rs`, `frontends/abhelm-glyph/tests/golden/`
**Pattern:** *Passive view* (spec 0137 step 9) over a *fallback chain* (Decisions 0342-5,
0342-8). The map draws each percept as the first key in its form chain that the theme has a
glyph for, else the theme's unknown form for its scale class. It draws each tile in its
colour descriptor's colour, with its ground's glyph only when the ground's form chain has
one. Nothing is faded, and there are no captions or discs: figures are bare glyphs in the
`@`'s style. Inspect lists the percept's description as given, which is already only what
is made out. Alternatives: the frontend works out tiers from subject and tier (repeats
recognition in every frontend); fade by distinctness (rejected in 0342-5 and 0342-6).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given the default theme (`creature` → `c`, `object` → `o`, `plant` → `p`,
  `quadruped` → `q`, `reptile` → `r`, `grey_wolf` → `w`) and percepts whose forms are
  `[grey_wolf, quadruped, creature]`, `[quadruped]`, `[]` and `[reptile, creature]`,
  When the map is drawn, Then they draw `w`, `q`, `?` and `r`, each in the same style and
  brightness as `@`.
- Given a theme with no glyph for `grey_wolf`, Then the first percept draws `q`.
- Given a tile whose ground forms are `[grass]` and one whose forms are `[]` with the
  descriptor `green`, Then the first draws the grass glyph on green and the second only
  green, at the same brightness.
- Given a percept with a non-zero spread (a fixture), Then the tiles within the spread are
  marked as an area and the percept is not drawn on one exact tile.
- Given any screen, Then no cell's style depends on distinctness.

Done when: `frontends/abhelm-glyph/tests/form_chain_drawn.rs` goes red to green.

### Step 6: Showcase: the world shown as believed
**Needs:** step 5, spec 0341 step 5
**Touches:** `scenarios/shown-as-believed.json`, `crates/abhelm-scenario/tests/shown_as_believed.rs`, `crates/abhelm-scenario/tests/snapshots/`, `ci/showcase/`
**Pattern:** *Showcase scenario* (Decisions 0275-1, 0275-2): a seed and a command script
whose capture checks this spec's declared behaviours. The scenario is static until #341
adds walking, so it shows the ladder in space: one kind at three distances in one still.
Decision 0275-2's "changing over time" comes later with #351, a walk toward the far wolf
as it reads `?`, `q`, then `w`. Alternatives: extend `know-your-enemy-seen` (its distances
don't fall on clear classes, and its stills are already busy); wait for #341 (blocks the
slice on another spec).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given `shown-as-believed` (see Behaviours: the character at (4, 3) with sight 15 m;
  grey wolves at (6, 3), (12, 3) and (18, 3); a giant snake at (4, 5); grass with a camp
  tile at (5, 4); the character holds grass, grey wolf and reptile plus common
  knowledge), When it is captured, Then `0342/near-kind`, `0342/mid-body-form`,
  `0342/far-unknown`, `0342/known-as-category`, `0342/ground-near-made-out`,
  `0342/ground-far-colour-only` and `0342/ground-unknown` report `shown`.
- Given the capture, Then the `last` still shows `w`, `q` and `?` along row 3, `r` below
  the character, grass glyphs near the character and only green far off, and nothing
  faded.
- Given the inspect still for the wolf at (12, 3), Then it lists the silhouette's parts and
  no fur.

Done when: `crates/abhelm-scenario/tests/shown_as_believed.rs` goes red to green and the
capture names the seven behaviours.

### Step 7: What is made out, by scale class
**Needs:** step 2
**Touches:** `content/traits/`, `content/body_plans/`, `content/creatures/`, `content/grounds/`, `crates/abhelm-content/src/`, `crates/abhelm-perception/src/sense/`, `crates/abhelm-perception/src/recognise/`, `crates/abhelm-perception/tests/made_out.rs`, `crates/abhelm-perception/tests/fixtures/`, `crates/abhelm-scenario/tests/snapshots/`, `docs/reference/glossary.md`
**Pattern:** *Pipes and filters* (Decision 0342-7): a made-out stage between sensing and
recognition keeps only the elements whose scale class the sense resolves at the thing's
distinctness. Recognition and description run unchanged on what passes, so Inspect and the
map can't disagree. `ScaleClass` is an `i8` newtype in `abhelm-traits`; a holder's class is
derived from its `Length`; traits and body plans author a `scale` offset. Alternatives: cap
the tier after recognising everything (the map and Inspect would need two rules, and
nothing would be misread at range); filter in the frontend (leaks the unfiltered elements
across the port).
**Priority:** P1
**Commit type:** feat
**Model:** opus

Scenarios:
- Given sizes 1.1 m, 0.25 m, 0.7 m and 1.8 m, When their scale classes are derived, Then
  they are −1, −3, −1 and 0.
- Given sight (finest −5, span 6) and distinctness 0.867, 0.467 and 0.067 (2, 8 and 14 m of
  15 m), Then the smallest class made out is −5, −2 and 0.
- Given a grey wolf (class −1; silhouette offset 0; `furred` and `breathing` offset −2)
  at 2, 8 and 14 m, and a character holding `grey_wolf`, When perceived, Then the made-out
  elements are the silhouette, `furred` and `breathing`; then the silhouette only; then
  nothing beyond size. Recognition gives `Kind` `grey_wolf` (exact), then no kind, then
  `Unknown`.
- Given the wolf at 8 m and a character holding `rat` (sharing the silhouette), Then no
  kind is named: a silhouette alone names no kind.
- Given a wolf whose only made-out trait is `furred` (a fixture with `breathing` at a
  finer offset) and a character holding only `rat`, Then it is a likeness of `rat`
  (a misreading at range).
- Given a giant snake at 2 m and a character holding `reptile` only, Then `scaled` and
  `breathing` are made out and recognition gives `Category` `reptile`.
- Given a percept at 8 m, Then its description lists only made-out elements.
- Given a grass tile 1 m away and one 11 m away, Then the near one's made-out traits
  include `green` and its finer traits and it is recognised as `grass`. The far one's
  made-out traits are `green` only (offset 0) and it is not recognised.

Done when: `crates/abhelm-perception/tests/made_out.rs` goes red to green; snapshots that
lose elements at range are updated.

### Step 8: The classification ladder, common knowledge and the form chain
**Needs:** step 7
**Touches:** `content/classifications/forms.json`, `content/knowledge/common.json`, `content/traits/`, `crates/abhelm-content/src/`, `crates/abhelm-scenario/src/`, `crates/abhelm-perception/src/recognise/`, `crates/abhelm-perception/src/present/`, `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/tests/form_chain.rs`, `crates/abhelm-scenario/tests/snapshots/`, `frontends/abhelm-glyph/tests/golden/`, `docs/reference/glossary.md`
**Pattern:** *Presentation model* with a *total order by specificity* (Decision 0342-8):
presentation lists the identified kind and every held classification the made-out
elements fit, ordered by requirement inclusion, then requirement count, then key, as
`Percept::forms` (and the same on a perceived ground), with the percept's `ScaleClass`.
Common knowledge is content loaded into every mind before a scenario's knowledge
(*shared seed data*, not a code case). Alternatives: parent links on classifications (an
authored taxonomy, against 0137-2); one form key (missing art draws `?`); a `creature`
case in recognition (the owner's regret).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given `creature` (requires `breathing`), `object` (requires `worked`), `plant`
  (requires `leafed`), `quadruped` (requires head, torso, four legs, tail) and `reptile`
  (requires `scaled`, `breathing`), When ranked, Then `reptile` is below `creature` (it
  includes its requirements) and `quadruped` is below `creature` (four entries to one).
- Given any character in any scenario, When spawned, Then they hold `creature`, `object`,
  `plant` and `quadruped` from `content/knowledge/common.json`, and a scenario's own
  knowledge adds to them.
- Given step 7's grey wolf at 2, 8 and 14 m, Then its forms are
  `[grey_wolf, quadruped, creature]`, `[quadruped]` and `[]`, and its scale class is −1.
- Given the giant snake at 2 m held only as a reptile, Then its forms are
  `[reptile, creature]`.
- Given made-out elements `worked` and a quadruped silhouette (a statue fixture), Then the
  forms are `[quadruped, object]`, and never `creature`.
- Given a thing whose only made-out trait is `leafed`, Then its forms are `[plant]`.
- Given a grass tile near and far (step 7), Then its ground forms are `[grass]` and `[]`.
- Given two scenarios that differ only in the order classifications are listed in content,
  Then the forms are equal.

Done when: `crates/abhelm-perception/tests/form_chain.rs` goes red to green; snapshots and
goldens that gain `forms` and `scale_class` are updated.

## Built
<!-- step, PR, date -->
- Step 1: `cargo xtask mock-stills` draws a perceived-view fixture as glyph, flat, soft and detail SVG stills; the owner picked `detail` (Decisions 0342-5, 0342-6) (PR #395, 2026-12-12).
