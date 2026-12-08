# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decisions 0004-7,
0078-1). Traits arrive with spec 0004 step 9.

## Files
A content file is a JSON object with one section per kind of entry. Each section maps an
entry's id to the entry. Unknown keys are errors, at every level.

```json
{
  "$schema": "../schema/content-file.schema.json",
  "creatures": {
    "grey_wolf": { "description": "A grey wolf.", "wind_up": 0.4, "recovery": 0.6 }
  }
}
```

An id is defined once across all files; a second definition is an error in the later file
by path.

## Schema
`content/schema/content-file.schema.json` is generated from the raw content types
(`abhelm_content::schema`), so editors can complete and check content as it is written.
Every content file names it in `$schema`, relative to the file; the loader ignores that key.
The schema describes entries as they compose by reference (Decision 0078-1): an entry's
own fields and nothing else, so a `parent` key is rejected as an unknown field here too.
It rejects what the raw stage rejects (unknown keys, wrong types); required fields,
references and conversions are checked only by the loader.

After changing a content type, run `cargo xtask schema` and commit the result. CI runs
`cargo xtask schema --check`, which fails naming each stale schema file.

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

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Checked:** every required field present, seconds converted to ticks
   (`Ticks::try_from_seconds`). References are resolved here too once an entry holds one
   (traits, from spec 0004 step 9); a creature holds none yet.

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.wolf.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries: the parser stops at the first error in
a file, so fix malformed files first.
