# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decisions 0004-7,
0078-1, 0078-2). The generated JSON Schema arrives with spec 0004 step 10.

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
| `wind_up` | seconds | `Ticks` | The wind-up of the creature's action |
| `recovery` | seconds | `Ticks` | The recovery after the creature's action |

Every key is required.

## Traits (`traits`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the trait |
| `confers` | set of trait id → level (optional) | `BTreeMap<TraitId, TraitLevel>` | The traits held by whatever holds this one |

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

Every trait is one kind (Decision 0078-2): a trait may confer others, and will also be able
to carry modifiers once #67 settles what a modifier is; modifiers aren't in the format yet.
Creatures list traits with spec 0078 step 1.

**Expansion** (`TraitRegistry::expand`) takes the traits a holder lists, each with a level,
and returns every trait it holds: the listed ones and, transitively, what each confers. A
trait that arrives more than once is held at its highest level, so the order doesn't
matter. It serves spawn and runtime alike: gaining or losing any trait, a grouping one
included, is expanding the changed listed set again, and a conferred trait goes with its
conferrer unless it is listed directly or conferred by another trait still held.

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Checked:** every required field present, seconds converted to ticks
   (`Ticks::try_from_seconds`), trait conferrals resolved and acyclic. A creature holds no
   references yet.

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.wolf.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries: the parser stops at the first error in
a file, so fix malformed files first.
