# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decisions 0004-7,
0078-1, 0078-2).

## Files
A content file is a JSON object with one section per kind of entry. Each section maps an
entry's id to the entry. Unknown keys are errors, at every level.

```json
{
  "creatures": {
    "grey_wolf": { "description": "A grey wolf.", "wind_up": 0.4, "recovery": 0.6 }
  }
}
```

An id is defined once across all files; a second definition is an error in the later file
by path.

## Schema
`schema/content-file.schema.json` is generated from the annotated raw content types
(`abhelm_content::schema`), so editors can complete and check content as it is written.
It describes a **valid** content file, not what the raw parser tolerates (Decision 0105-1):
- every key the loader requires is `required`, and no key is nullable;
- each single-value check the loader makes is a schema constraint too (a duration above
  zero);
- unknown keys are rejected, so a `parent` key fails here as it does in the loader
  (Decision 0078-1).

Checks that need more than one value or a loader setting are the loader's alone:
references (a dangling or cyclic trait conferral), duplicate ids (an entry's, or a trait
given twice in `confers`, which a JSON object can't express), and a duration shorter than
a tick or past the tick range. Definitions are named by glossary terms (`Creature`,
`Trait`, `TraitLevel`, Decision 0105-2).

Editors find the schema through `.vscode/settings.json`, which maps it to
`content/**/*.json` (Decision 0105-3). Our content files don't name it. A file may still
carry a `$schema` string for an editor without a mapping; the loader ignores it.

After changing a content type, run `cargo xtask schema` and commit the result. A required
field needs `#[schemars(required, with = "<type>")]`, and a single-value check needs its
`extend(...)` constraint, or `xtask/tests/schema.rs` (the schema agreement test) fails. CI
runs `cargo xtask schema --check`, which fails naming each stale, missing or extra file in
`schema/`.

## Composition by reference
Entries compose by reference and inherit nothing (Decision 0078-1). An entry has no
`parent`: every field it needs is its own, and a `parent` key is an unknown field. Reuse
comes from naming other entries by id (traits, later body plans), so every checked value
has one written source, a file and a JSON path. A variant repeats the few fields it shares
(`dire_wolf` gives its own timings).

## Creatures (`creatures`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the creature |
| `wind_up` | seconds, above zero | `Ticks` | The wind-up of the creature's action |
| `recovery` | seconds, above zero | `Ticks` | The recovery after the creature's action |
| `traits` | set of trait id → level (optional) | `BTreeMap<TraitId, TraitLevel>` | The traits the creature lists |
| `body_plan` | body plan id (optional) | `Option<BodyPlanId>` | The body plan the creature is made from (Decision 0078-3) |
| `size` | metres, above zero (optional) | `Option<Length>` | The creature's typical size |

`description`, `wind_up` and `recovery` are required; the others may be left out, but not
given as `null`.

```json
{
  "creatures": {
    "fiendish_wolf": {
      "description": "A wolf touched by a fiend.",
      "wind_up": 0.3,
      "recovery": 0.5,
      "body_plan": "quadruped",
      "size": 1.1,
      "traits": { "fiendish": 1 }
    }
  }
}
```

`traits` is a set: the same id twice is an error at `$.creatures.<id>.traits`. Every listed id
must be a registered trait, else a dangling reference at `$.creatures.<id>.traits.<trait>`.
The checked creature keeps exactly the listed set (`fiendish 1`), never the expanded one:
expansion (below) gives `fiendish 1`, `fire_affinity 2` and `fire_natural_attacks 1` at
spawn, and again whenever a trait is gained or lost (Decision 0078-2).

`body_plan` must name a body plan entry, else a dangling reference at
`$.creatures.<id>.body_plan`, naming the plan. A `size` of zero, below zero or not finite is
an error at `$.creatures.<id>.size`.

## Traits (`traits`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the trait |
| `confers` | set of trait id → level (optional) | `BTreeMap<TraitId, TraitLevel>` | The traits held by whatever holds this one |
| `revealed_by` | array of senses (optional) | `BTreeSet<Sense>` | The senses that can reveal the trait; left out, none can (Decision 0137-4) |

```json
{
  "traits": {
    "fiendish": {
      "description": "Touched by a fiend.",
      "confers": { "fire_affinity": 2, "fire_natural_attacks": 1 }
    }
  }
}
```

A level is a whole number. `confers` is a set: the same id twice is an error at
`$.traits.<id>.confers`. A conferred trait is held at the level `confers` gives, whatever
the conferrer's own level. Every conferred id must be a registered trait (else a dangling
reference at `$.traits.<id>.confers.<other>`), and no chain of conferrals may lead back to
its start (else a trait conferral cycle naming it, `a → b → a`, at the cycle's least id).
A trait takes no `parent`.

`revealed_by` lists senses by name; `sight` is the only one so far (#79 adds more). A sense
not yet known fails the load at `$.traits.<id>.revealed_by[<n>]`, naming it. A trait
without `revealed_by` is revealed by no sense: only knowledge can supply it (a wolf's fear
of fire).

Every trait is one kind (Decision 0078-2): a trait may confer others, and will also be able
to carry modifiers once #67 settles what a modifier is; modifiers aren't in the format yet.
Any holder lists traits the same way; creatures are the first.

**Expansion** (`TraitRegistry::expand`) takes the traits a holder lists, each with a level,
and returns every trait it holds: the listed ones and, transitively, what each confers. A
trait that arrives more than once is held at its highest level, so the order doesn't
matter. It serves spawn and runtime alike: gaining or losing any trait, a grouping one
included, is expanding the changed listed set again, and a conferred trait goes with its
conferrer unless it is listed directly or conferred by another trait still held.

## Grounds (`grounds`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the ground; truth-side, never perceived |
| `traits` | array of trait ids, optional | `BTreeSet<TraitId>` | The traits the ground has; each must be registered |

```json
{
  "grounds": {
    "grass": { "description": "Short grass.", "traits": ["foliage_covered", "short", "green"] },
    "tree": { "description": "A tree.", "traits": ["woody", "tall"] }
  }
}
```

A ground is what a tile is made of (Decision 0137-4). Each is an entry, so a new ground
needs no code; `CheckedContent::grounds` holds them by id. The committed ones are in
`content/grounds/`, their traits in `content/traits/grounds.json`. Sight perceives a ground
by the traits it reveals, and recognises it against the grounds the character holds
(Decision 0341-4): a scenario's `knowledge` may name a ground as its subject.

## Body plans (`body_plans`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `parts` | part id → part | `BTreeMap<PartId, CheckedPart>` | The parts a creature made from the plan has |

A part:

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `kind` | part kind | `PartKind` | `head`, `torso`, `leg`, `tail` or `heart` |
| `inside` | part id (optional) | `Option<PartId>` | The part of the same plan this one sits within |
| `revealed_by` | array of senses (optional) | `BTreeSet<Sense>` | The senses that can reveal the part; left out, none can |

```json
{
  "body_plans": {
    "quadruped": {
      "parts": {
        "torso": { "kind": "torso", "revealed_by": ["sight"] },
        "front_left_leg": { "kind": "leg", "revealed_by": ["sight"] },
        "heart": { "kind": "heart", "inside": "torso" }
      }
    }
  }
}
```

A creature names one body plan by reference; the sim copies it at spawn and the creature
owns its body from then on (Decisions 0078-1, 0078-3). A part kind not in the list fails
the load at `$.body_plans.<plan>.parts.<part>.kind`, naming it. An `inside` naming a part
not in the plan is a dangling reference at `$.body_plans.<plan>.parts.<part>.inside`, and
the plan is left out. A heart is inside the torso and revealed by no sense: only knowledge
of the kind supplies it. The committed plans are in `content/body_plans/`.

## Classifications (`classifications`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the classification |
| `traits` | array of trait ids (optional) | `BTreeSet<TraitId>` | The traits a creature must hold, at any level |
| `parts` | part kind → count (optional) | `BTreeMap<PartKind, u32>` | The part kinds a creature's body must have, each with its exact count |

```json
{
  "classifications": {
    "quadruped": { "description": "Walks on four legs.", "parts": { "leg": 4 } },
    "reptile": { "description": "Covered in scales.", "traits": ["scaled"] }
  }
}
```

A classification is a predicate as data, never held by a creature: it is derived from the
creature's traits and parts (Decision 0078-3). `fits(classification, traits, parts)` is
true when every required trait is held and each named part kind appears exactly its count
times; part kinds it doesn't name are free. A trait not registered is a dangling reference
at `$.classifications.<id>.traits[<index>]`, and the classification is left out. The
committed ones are in `content/classifications/`.

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Checked:** every required field present, durations above zero, seconds converted to
   ticks (`Ticks::try_from_seconds`), trait conferrals resolved and acyclic, every trait a
   creature lists registered, every body plan a creature names defined, every part's
   `inside` a part of its plan, every size above zero, every trait a classification
   requires registered.

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.wolf.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries: the parser stops at the first error in
a file, so fix malformed files first.
