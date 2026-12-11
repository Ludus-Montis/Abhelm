---
spec_type: code
issue: 342
status: draft
---

# Spec 0342: The world shown as believed

The map stops handing the player detail the character doesn't know. Everything drawn has a
belief source in the perceived view: ground is recognised like creatures, a thing's form gets
more specific as the character identifies it, and how distinctly it is sensed shows as how
clearly it is drawn. The look is judged from mock stills before an engine is picked, and the
glyph frontend's look becomes a theme. Raised by #342; takes in #279 and the look half of #5.

## Pre-mortem
- **Regret in a month:** all four the owner named: an engine picked on paper; visuals drawn
  before the API could carry them; the glyph look set hard by #341's playable loop; and a
  round too wide to build. This spec answers them in order: mock stills before an engine
  (step 1); the view carries distinctness, spread and perceived ground before any frontend
  draws them (steps 2–3); a theme keyed by belief, not glyph tables in code (step 5); and
  3D, travel at scale, fog and light, and the engine spike are all left to their own rounds.
- **Riskiest assumption:** that uncertainty can be drawn on the map itself (tier, how
  distinctly a thing is sensed, an uncertain place), without the player opening the Inspect
  panel.
- **Cheapest test:** step 1. Mock SVG stills drawn from a real perceived view, hand-edited
  with tier, distinctness and spread, in two or three candidate looks, for the owner to judge
  before any engine work.

## Context
**The player can now:** see on the map how well their character knows what is around
them. Near things are drawn crisp and far ones faint. An unidentified creature is drawn as
a silhouette, a categorised one in its category's form, and a known kind as itself. Ground
the character doesn't recognise no longer reads as its true kind. A player can also swap
the whole look with a theme file.

- Issue #342 and its triage note. Decisions 0342-1 to 0342-4. Builds on 0137-2
  (recognition), 0137-3 (percepts; its ground clause superseded by 0342-2), 0275-5 and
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
  (1 − distance ÷ sight range). Ground is recognised by the same best-overlap rule as
  creatures, not by a ground case. Tier as form and distinctness as clarity apply to
  everything drawn. The no-leak check holds for every frontend.
- **Order independence:** distinctness and spread depend only on the character and the
  thing. Ground recognition depends only on the ground's traits and what the character
  holds. A theme is a lookup. Nothing depends on creation order.
- **Bounded work:** distinctness is one division per percept and tile in sight, already
  bounded by sight range. Ground recognition runs once per distinct ground in sight per view,
  over the character's held ground subjects, then is reused for each tile.
- **Truth/belief:** this slice exists to close the leaks. After step 3 no ground key passes
  through unless held. Step 4's test proves two truths with one belief draw alike. The mock
  renderer reads only a perceived-view fixture.
- **Pillars:** "Everything speaks through the character" now reaches the map, not only the
  Inspect panel. Pillar 1 (knowledge is earned) shows as forms that sharpen as the
  character learns.

## Decisions
- [0342-1](../docs/decisions/0342-1-space-3d-view-2d.md): the sim's space is headed for
  3D; the view is a 2D projection; new API fields don't assume 2D.
- [0342-2](../docs/decisions/0342-2-a-view-draws-only-belief.md): a view draws only what
  the perceived view carries; ground is perceived.
- [0342-3](../docs/decisions/0342-3-tier-as-form-distinctness-as-clarity.md): tier as
  form, distinctness as clarity, a spread on each percept; the look is judged before an
  engine.
- [0342-4](../docs/decisions/0342-4-frontend-look-as-data.md): a frontend's look is a
  theme.

## Behaviours

The showcase scenario `shown-as-believed` puts the character at (4, 3) with a sight range
of 15 m on 1 m tiles. A grey wolf stands at (7, 3), 3 m away, and a giant rat at (13, 3),
9 m away. A camp tile the character holds nothing about lies at (5, 4).

```json behaviours
[
  {
    "id": "near-distinct",
    "shows": "A thing close by is sensed distinctly",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 7, "y": 3 } } },
      "expect": { "subject": "grey_wolf", "distinctness": 0.8, "spread": 0.0 }
    }
  },
  {
    "id": "far-faint",
    "shows": "A thing near the edge of sight is sensed faintly, by the same rule",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 13, "y": 3 } } },
      "expect": { "distinctness": 0.4 }
    }
  },
  {
    "id": "ground-recognised",
    "shows": "A ground the character holds is recognised, not passed through",
    "check": {
      "moment": "last",
      "select": { "in": "tiles", "where": { "at": { "x": 4, "y": 2 } } },
      "expect": { "ground": { "tier": "kind", "subject": "grass" } }
    }
  },
  {
    "id": "ground-unknown",
    "shows": "A ground the character holds nothing about shows no kind",
    "check": {
      "moment": "last",
      "select": { "in": "tiles", "where": { "at": { "x": 5, "y": 4 } } },
      "expect": { "ground": { "tier": "unknown", "subject": null } }
    }
  }
]
```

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

### Step 3: Ground is perceived
**Needs:** none
**Touches:** `content/grounds/near_camp.json`, `content/traits/`, `schema/`, `crates/abhelm-content/src/`, `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/recognise/`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/perceived_ground.rs`, `scenarios/know-your-enemy-seen.json`, `crates/abhelm-scenario/tests/snapshots/`, `frontends/abhelm-glyph/src/glyphs.rs`, `frontends/abhelm-glyph/src/map.rs`, `frontends/abhelm-glyph/tests/golden/`, `docs/reference/glossary.md`, `docs/reference/scenario-format.md`
**Pattern:** *Reuse of an existing rule* (Decisions 0342-2, 0137-2, 0078-2): grounds carry
traits; recognition by best overlap runs over held ground subjects, once per distinct ground
per view (*memoised per view*), and a tile carries a `PerceivedGround` (tier and subject),
never the `GroundId`. Alternatives: pass the ground key through when held (still a special
case, and an unheld key leaks); ground by appearance only (a second recognition mechanism
later).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given a character who holds `grass` (seen) and a grass tile in sight, When the view is
  presented, Then the tile's ground is `{ tier: kind, subject: grass }`.
- Given a `camp` tile the character holds nothing about, Then its ground is
  `{ tier: unknown, subject: none }`, and `camp` appears nowhere in the view.
- Given a view with many tiles of two ground kinds, Then recognition runs twice, not once per
  tile (counted by a test probe).
- Given `know-your-enemy-seen`, which seeds grass, brush and tree, Then its existing
  behaviours still show.

Done when: `crates/abhelm-perception/tests/perceived_ground.rs` goes red to green; the
glyph map draws a ground by its recognised subject, `?` when unknown, with goldens updated.

### Step 4: Two truths with one belief draw alike
**Needs:** step 2, step 3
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

### Step 5: The glyph frontend's look is a theme
**Needs:** step 3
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

### Step 6: The glyph map draws tier as form and distinctness as clarity
**Needs:** step 2, step 5
**Touches:** `frontends/abhelm-glyph/src/map.rs`, `frontends/abhelm-glyph/src/theme.rs`, `frontends/abhelm-glyph/themes/default.json`, `frontends/abhelm-glyph/tests/form_and_clarity.rs`, `frontends/abhelm-glyph/tests/golden/`
**Pattern:** *Passive view* (spec 0137 step 9): the map maps tier to the theme's form and
distinctness to the theme's band (bright, dim, faint), and draws nothing the view doesn't
carry. Glyph-mode clarity is colour intensity, since a cell has no opacity. Step 1's chosen
look may refine the bands. Alternatives: hide indistinct things (hides what the character
does sense); blink or animate (doesn't show in stills).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given an unknown percept, a category percept and a kind percept, When the map is drawn,
  Then each uses its tier's form from the theme.
- Given percepts at distinctness 0.8 and 0.4, Then they draw in the theme's bright and dim
  bands, and tiles likewise.
- Given a percept with a non-zero spread (a fixture), Then the tiles within the spread are
  marked and the percept is not drawn on one exact tile.

Done when: `frontends/abhelm-glyph/tests/form_and_clarity.rs` goes red to green.

### Step 7: Showcase: the world shown as believed
**Needs:** step 3, step 6
**Touches:** `scenarios/shown-as-believed.json`, `crates/abhelm-scenario/tests/shown_as_believed.rs`, `crates/abhelm-scenario/tests/snapshots/`, `ci/showcase/`
**Pattern:** *Showcase scenario* (Decisions 0275-1, 0275-2): a seed and a command script
whose capture checks this spec's declared behaviours. The scenario is static: nothing in it
moves until #341 adds walking. Decision 0275-2's "changing over time" is met later by #351,
a walk toward the far creature. Alternatives: extend `know-your-enemy-seen` (its creatures'
distances give inexact distinctness values, and its stills are already busy).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given `shown-as-believed` (character at (4, 3), sight 15 m; a grey wolf at (7, 3); a
  giant rat at (13, 3); a camp tile at (5, 4); the character holds grass, grey wolf and
  rat), When it is captured, Then `0342/near-distinct`, `0342/far-faint`,
  `0342/ground-recognised` and `0342/ground-unknown` report `shown`.
- Given the capture, Then the `last` still shows the wolf bright, the rat dim, and the camp
  tile as an unknown ground.

Done when: `crates/abhelm-scenario/tests/shown_as_believed.rs` goes red to green and the
capture names the four behaviours.

## Built
