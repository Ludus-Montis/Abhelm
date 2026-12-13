---
spec_type: code
issue: 297
status: draft
---

# Spec 0297: A fact keeps how it is held; a percept carries its description

A fact the character holds keeps its source method (confirmed, heard) when a likeness or a
category carries it over, and a percept says what it is taken to be, then what is perceived
about it, as data a frontend phrases. Raised by #297 from spec 0275 step 1 (PR #294), where
the step said `heard` and the PR changed it to `assumed` to match the code.

## Pre-mortem
- **Regret in a month:** learning (#140) having to unpick a mark that means both how a fact
  is held and how the kind was identified.
- **Riskiest assumption:** a likeness carries held facts by subject, so a `heard` fact about
  `rat` read on a giant rat implies the stories were about it; the doubt must still show,
  in the description (Decision 0297-2).
- **Cheapest test:** step 1 changes the one golden: the giant rat's `carries_sickness` reads
  `heard`, with the likeness still on the percept.

## Context
- Issue #297. Decisions 0297-1, 0297-2; builds on 0137-2, 0137-5, 0275-5.
- The owner's model of a line: how it is held (seen, heard, read, experienced), how new or
  fading, whether solidified, how far the source is trusted, and the source itself (drill
  down only). This spec does the first axis. Later axes are #140 and #281; parts and
  anatomy are #282; colour and recognition by body form are captured issues.

### Qualitative questions
- **General rule:** one rule over every carried fact: the mark is its held evidence, for
  exact, likeness and category alike. The description is one rule over every percept.
- **Order independence:** descriptors are ordered by class, then by element key; nothing
  depends on creation order.
- **Bounded work:** one pass over a percept's facts and elements per perceive, as today.
- **Truth/belief:** a description holds only what the character perceives and the subject
  it holds; the official kind name (`giant_rat`) never appears unless held.
- **Pillars:** the character reads the world through what it knows and assumes.

## Decisions
- [0297-1](../docs/decisions/0297-1-carried-facts-keep-how-held.md): a fact keeps how it is
  held.
- [0297-2](../docs/decisions/0297-2-percept-description-is-data.md): a percept's
  description is data; a frontend phrases it.

## Behaviours

```json behaviours
[
  {
    "id": "carried-keeps-held",
    "shows": "A fact carried over by a likeness keeps how the character holds it",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "subject": "rat", "likeness": { "differing": ["size"] }, "facts": { "trait:carries_sickness": "heard", "part:head": "confirmed" } }
    }
  },
  {
    "id": "described",
    "shows": "A percept says what it is taken to be, then what is perceived about it",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 18, "y": 3 } } },
      "expect": { "description": { "identified_as": "rat", "descriptors": [{ "size_comparison": "dog" }, { "posture": "standing" }, { "motion": "still" }] } }
    }
  },
  {
    "id": "category-described",
    "shows": "A creature placed only by a classification is described by it, its facts keeping how they are held",
    "check": {
      "moment": "last",
      "select": { "in": "percepts", "where": { "at": { "x": 16, "y": 5 } } },
      "expect": { "tier": "category", "description": { "identified_as": "reptile", "descriptors": [{ "size_comparison": "human" }, { "posture": "standing" }, { "motion": "still" }] } }
    }
  }
]
```

## Steps

### Step 1: Carried facts keep how they are held
**Needs:** none
**Touches:** `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/recognise/trust.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/`, `crates/abhelm-scenario/tests/`, `crates/abhelm-scenario/tests/snapshots/`, `frontends/abhelm-glyph/src/`
**Pattern:** *Single-responsibility value* (Decision 0297-1): the trust rule maps a held
fact's evidence to a mark and nothing else; exact, likeness and category share it.
`TrustMark::Assumed` is removed; the glyph styling and legend drop it. Alternatives: a
per-fact `carried` value (duplicates the percept's tier and likeness); keep `assumed`.
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the giant rat is a likeness of `rat`, when perceived, then `trait:carries_sickness`
  is `heard` and the `rat` parts are `confirmed`.
- Given the snake is placed by the held classification `reptile`, then its carried facts
  show as held (heard), never as a separate mark.
- Given an exact `grey_wolf` match, then its facts are unchanged.

Done when: `crates/abhelm-perception/tests/recognise.rs` is green (the likeness test now
asserts `Heard`), and spec 0137's and 0275's golden frames are updated.

### Step 2: A percept carries its description
**Needs:** step 1
**Touches:** `crates/abhelm-api/src/perceived.rs`, `crates/abhelm-perception/src/present/`, `crates/abhelm-perception/tests/perceived_view.rs`, `docs/reference/glossary.md`
**Pattern:** *Presentation model* (Decisions 0275-5, 0297-2): the percept gains
`description` (an identification, then descriptors in class order). Only size describes
today; colour and other senses add descriptor classes later. Alternatives: perception
builds prose (language in the port); each frontend orders (drifts).
**Priority:** P1
**Commit type:** feat

Scenarios:
- Given the giant rat at (18, 3), then its description is identified as `rat` with the size
  comparison `dog`, and never names `giant_rat`.
- Given the snake at (16, 5), then it is identified as `reptile` with the size comparison
  `human`.
- Given a creature nothing held matches, then it has no identification and only
  descriptors.
- Given the same scene built in the opposite order, then the descriptions are equal.

Done when: `crates/abhelm-perception/tests/description.rs` is green (the shared fixtures moved to `tests/fixtures/perceived_world.rs`, which keeps `perceived_view.rs` under the size limit).

### Step 3: The Inspect panel phrases the description
**Needs:** step 2
**Touches:** `frontends/abhelm-glyph/src/`, `frontends/abhelm-glyph/tests/render.rs`, `frontends/abhelm-glyph/tests/record.rs`, `docs/reference/glossary.md`
**Pattern:** *Passive view* (spec 0137 step 9): the panel's header phrases the description
("A rat the size of a dog"), then lists traits styled by how they are held; parts are left
to #282's anatomy view. The legend drops assumed. Alternatives: the old "like a rat,
differs in size" header (states the doubt but reads as a fact about rats).
**Priority:** P2
**Commit type:** feat

Scenarios:
- Given the giant rat selected, then the header reads "A rat the size of a dog" and
  `carries_sickness` is styled heard.
- Given the snake selected, then the header reads "A reptile the size of a human" (the held kind's own name, not a special word for it).
- Given a likeness percept, then the panel never shows `giant_rat`.

Step 2 left the glyph fixtures (`tests/slice_fixtures/mod.rs`, `capture.rs`) with
`Description::default()`: fill the giant rat's and the snake's with real descriptions
(rat/dog, reptile/human) before asserting the header. Read only `description`, then remove
`Percept.size_comparison`, which `description` makes redundant.

Done when: `frontends/abhelm-glyph/tests/render.rs` is green; the showcase scenario
`know-your-enemy-seen` declares the `0297/carried-keeps-held`, `0297/described` and
`0297/category-described` behaviours, and its capture's review frames show the new header.

## Built
<!-- step, PR, date -->
- Step 1: carried facts keep how they are held; `TrustMark::Assumed` removed (PR pending).
- Step 2: a percept carries its description (identification, then descriptors in class order) (PR pending).
- Step 3: the Inspect panel and the list phrase the description; `Percept.size_comparison` removed (PR pending).
