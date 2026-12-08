# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decisions 0004-7,
0078-1). Traits arrive with spec 0004 step 9.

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
references, duplicate ids, and a duration shorter than a tick or past the tick range.
Definitions are named by glossary terms (`Creature`, Decision 0105-2).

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

Every key is required.

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Checked:** every required field present, durations above zero, seconds converted to
   ticks (`Ticks::try_from_seconds`). References are resolved here too once an entry holds one
   (traits, from spec 0004 step 9); a creature holds none yet.

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.wolf.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries: the parser stops at the first error in
a file, so fix malformed files first.
