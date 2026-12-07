# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decision 0004-7).

## Files
A content file is a JSON object with one section per kind of entry. Each section maps an
entry's id to the entry. Unknown keys are errors, at every level.

```json
{
  "$schema": "../schema/content-file.schema.json",
  "creatures": {
    "beast": { "description": "A beast.", "wind_up": 0.6, "recovery": 0.6 },
    "canine": { "parent": "beast", "description": "A canine.", "wind_up": 0.4 }
  }
}
```

An id is defined once across all files; a second definition is an error in the later file
by path.

## Schema
`content/schema/content-file.schema.json` is generated from the raw content types
(`abhelm_content::schema`), so editors can complete and check content as it is written.
Every content file names it in `$schema`, relative to the file; the loader ignores that key.
The schema rejects what the loader rejects at the raw stage (unknown keys, wrong types);
references, templates and conversions are checked only by the loader.

After changing a content type, run `cargo xtask schema` and commit the result. CI runs
`cargo xtask schema --check`, which fails naming each stale schema file.

## Creatures (`creatures`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `parent` | creature id | (resolved) | The template this entry inherits from |
| `description` | string | `String` | A line describing the creature |
| `wind_up` | seconds | `Ticks` | The wind-up of the creature's action |
| `recovery` | seconds | `Ticks` | The recovery after the creature's action |

Every key may be left to the template chain, but each must be given somewhere in it.

## Traits (`traits`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `description` | string | `String` | A line describing the trait |
| `confers` | map of trait id → level (optional) | `BTreeMap<TraitId, TraitLevel>` | The traits held by whatever holds this one |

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

A level is a whole number. A conferred trait is held at the level `confers` gives,
whatever the conferrer's own level. Every conferred id must be a registered trait (else a
dangling reference at `$.traits.<id>.confers.<other>`), and no chain of conferrals may lead
back to its start (else a trait conferral cycle naming it, `a → b → a`, at the cycle's
least id). Traits take no `parent`. Modifiers in `confers` are not in the format yet.

**Expansion** (`TraitRegistry::expand`) takes the traits an entity lists, each with a
level, and returns every trait it holds: the listed ones and, transitively, what each
confers. A trait that arrives more than once is held at its highest level, so the order
doesn't matter. Gaining or losing a trait at runtime is expanding the changed list again:
a conferred trait goes with its conferrer unless it is listed or conferred another way.

## Templates
An entry that names a `parent` takes every field of the parent's flattened entry, then
overrides it with its own. Chains may be any length (`grey_wolf` ← `canine` ← `beast`).
A chain that loops is an error naming the cycle (`a → b → a`); a `parent` that names no
entry is a dangling reference. Every entry, template or not, is a complete creature once
flattened.

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Flattened:** templates resolved down each `parent` chain.
3. **Checked:** every field present, seconds converted to ticks (`Ticks::try_from_seconds`),
   trait conferrals resolved and acyclic.

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.beast.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries. An entry elsewhere that names one of its
entries as `parent` is then reported as a dangling reference too, so fix malformed files
first.
