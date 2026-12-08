---
spec_type: code
issue: 78
status: ready
---

# Spec 0078: Content composition

## Pre-mortem
- **Regret in a month:** all of these, as the owner named them.
  - Deep template chains that hide where a field comes from, so a change to a base shifts
    many creatures silently.
  - Diamond families (canine *and* pack hunter) that one parent can't express.
  - Conflict rules once several templates set the same field.
  - Templates and traits as two ways to say one thing.
  - Not being able to test, or find, where a particular influence lives.
- **Riskiest assumption:** that authors want inheritance at all.
- **Cheapest test:** already answered. The owner doesn't want it, and named composition as
  the choice. Decision 0078-1 records this.

## Context
This spec settles #78 (composition rather than single-parent templates) and #68 (traits
across templates). It changes spec 0004 steps 8 and 11, and builds on its steps 9 and 10.
PR #65 built single-parent templates and closed unmerged. Steps 9 and 10 merged into its
branch as PRs #70 and #69, so their code exists but isn't on `main`. Spec 0004 records how
to land them again.

Bodies, parts and part-scoped traits are fixed in shape by Decision 0078-3 but are not built
here. Their open questions are in #81, for the anatomy slice. What a modifier is stays open
in #67, which must allow effects in every direction (Decision 0078-2).

## Decisions
Decisions 0078-1 to 0078-3 (`docs/decisions/INDEX.md`):
- 0078-1: content composes by reference, with no templates (supersedes 0004-7's templates);
  provenance comes from `cargo xtask content explain`
- 0078-2: traits are listed on any holder and expanded at spawn; grouping and mechanical
  traits are one kind; effects are queried both ways
- 0078-3: a body plan is a starting graph copied at spawn; forms are derived

## Qualitative answers
- **General rule:** a creature has one way to get a value: its own field, or a trait it
  lists or one of those confers. There are no special cases. Any trait, grouping or not,
  may be gained or lost.
- **Order independence:**
  - Listed traits are a set keyed by id; a repeated id is a load error.
  - Expansion keeps the higher level, which doesn't depend on order.
  - `explain` sorts fields by name and sources by id.
  - Reversed file order gives equal checked content and equal `explain` output.
- **Bounded work:** loading is linear in the content. Expansion is bounded by the
  registry's acyclic closure. Nothing here runs per tick: spawn expands once, and a trait
  gain or loss re-expands one holder.
- **Truth/belief:** traits and their provenance are truth-side and live in `abhelm-content`
  and `xtask`. `explain` is a developer tool and never reaches `abhelm-api`. Forms are
  derived; their belief side waits for #81.

## Steps

### Step 1: Creatures list traits
**Needs:** spec 0004 steps 8, 9
**Touches:** `crates/abhelm-content/src/`, `crates/abhelm-content/tests/creature_traits.rs`, `content/creatures/`, `docs/reference/content-format.md`
**Pattern:** *Composition by reference:* an entry lists trait ids. It keeps the **listed set**,
and the registry expands it on demand. Alternatives considered: storing the expanded set
(loses listed against conferred, and breaks runtime removal); traits merged down a template
chain (#68; there are no templates now). Decisions 0078-1, 0078-2.
**Priority:** P1
**Commit type:** feat

A creature entry gains `traits`: a map of trait id to level, which may be empty. The checked
creature keeps exactly the listed map. `TraitRegistry::expand` gives the closure, for spawn
and for runtime changes. An unknown trait id is a dangling reference at
`$.creatures.<id>.traits.<trait>`.

Scenarios:
- Given `fiendish_wolf` lists `fiendish 1`, which confers `fire_affinity 2` and
  `fire_natural_attacks 1`, when loaded, then the checked creature lists only `fiendish 1`,
  and expanding it gives all three.
- Given a creature lists `fire_affinity 1` and `fiendish`, when expanded, then it holds
  `fire_affinity 2`, whichever file or key order is used.
- Given a creature lists `fendish`, which doesn't exist, then the load reports a dangling
  reference with its file and `$.creatures.<id>.traits.fendish`.
- Given `fiendish` is removed from the listed set, when re-expanded, then `fire_affinity`
  remains only if listed directly.

Done when: `crates/abhelm-content/tests/creature_traits.rs` goes red to green.

### Step 2: Content explain
**Needs:** step 1
**Touches:** `crates/abhelm-content/src/provenance.rs`, `xtask/src/explain.rs`, `xtask/tests/explain.rs`, `xtask/tests/golden/`
**Pattern:** *Provenance kept beside the data:* the loader already knows each value's file
and JSON path, and a report joins them to the checked entry. Alternatives considered:
provenance inside checked types (weighs on sim-facing types); none (the owner's
traceability regret). Decision 0078-1.
**Priority:** P1
**Commit type:** feat

`cargo xtask content explain <creature-id>` loads all content and prints the entry. Each field
is shown with its value, file and JSON path. Each expanded trait is shown with its level and
either `listed` (with its path) or `conferred by <trait>` (with that conferral's path), for
every source. Lines are sorted by field name and trait id. An unknown id fails with the
nearest known ids. A content load that fails prints the collected errors instead.

Scenarios:
- Given `fiendish_wolf`, when explained, then the output matches the golden file. That file
  shows `wind_up` from `content/creatures/wolves.json $.creatures.fiendish_wolf.wind_up`,
  `fiendish 1 listed`, and `fire_affinity 2 conferred by fiendish`.
- Given `fire_affinity` both listed at 1 and conferred at 2, then it shows level 2 with both
  sources.
- Given the content files in reversed order, then the output is byte-identical.
- Given `grey_wolff`, then the command fails, naming `grey_wolf`.

Done when: `xtask/tests/explain.rs` goes red to green.

### Step 3: Showcase: a fiendish wolf, traced
**Needs:** step 2; spec 0004 step 11
**Touches:** `scenarios/content-fiendish-wolf-traced.json`, `tests/content_composition_showcase.rs`, `tests/golden/content-composition/`
**Pattern:** *Golden-run scenario:* a seed plus a command script, with a snapshot of the end
state. Alternatives considered: unit tests only (no showcase for Gate 2).
**Priority:** P1
**Commit type:** feat

**Showcase scenario:**
- `grey_wolf` and `fiendish_wolf` load from content. Neither names a parent.
  `fiendish_wolf` repeats the shorter timings it needs and lists `fiendish`.
- Both spawn. The event log shows each `Spawned` with the listed traits, and the expanded set
  marked listed or conferred.
- `explain` output for both wolves is committed beside the scenario and attached to the
  showcase capture.

Scenarios:
- Given the scenario, when it runs twice, then the digests are equal.
- Given creation order reversed, then the end states agree.
- Given `fiendish` removed from `fiendish_wolf` in content, when the scenario runs, then its
  `Spawned` lists no traits, and the golden diff shows it.

Done when: `tests/content_composition_showcase.rs` goes red to green, and the showcase
capture shows the scenario.

## Built
- Step 1: creatures list traits: `RawCreature::traits` (a `TraitSet`, optional) and `CheckedCreature::traits` keep exactly the listed set; an unregistered id is a dangling reference at `$.creatures.<id>.traits.<trait>`; `TraitRegistry::expand` gives the closure. `content/creatures/wolves.json` gains `fiendish_wolf` listing `fiendish 1`.
