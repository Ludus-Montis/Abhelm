# Content format

Content is strict JSON under `content/`, loaded by `abhelm-content` (Decision 0004-7).
The generated JSON Schema arrives with spec 0004 step 10; traits with step 9.

## Files
A content file is a JSON object with one section per kind of entry. Each section maps an
entry's id to the entry. Unknown keys are errors, at every level.

```json
{
  "creatures": {
    "beast": { "description": "A beast.", "wind_up": 0.6, "recovery": 0.6 },
    "canine": { "parent": "beast", "description": "A canine.", "wind_up": 0.4 }
  }
}
```

An id is defined once across all files; a second definition is an error in the later file
by path.

## Creatures (`creatures`)

| Key | Type | After checking | Meaning |
|---|---|---|---|
| `parent` | creature id | (resolved) | The template this entry inherits from |
| `description` | string | `String` | A line describing the creature |
| `wind_up` | seconds | `Ticks` | The wind-up of the creature's action |
| `recovery` | seconds | `Ticks` | The recovery after the creature's action |

Every key may be left to the template chain, but each must be given somewhere in it.

## Templates
An entry that names a `parent` takes every field of the parent's flattened entry, then
overrides it with its own. Chains may be any length (`grey_wolf` ← `canine` ← `beast`).
A chain that loops is an error naming the cycle (`a → b → a`); a `parent` that names no
entry is a dangling reference. Every entry, template or not, is a complete creature once
flattened.

## Loading stages
1. **Raw:** each file deserialised (`deny_unknown_fields`).
2. **Flattened:** templates resolved down each `parent` chain.
3. **Checked:** every field present, seconds converted to ticks (`Ticks::try_from_seconds`).

The sim receives only `CheckedContent`. Every error from every stage is reported at once,
each with its file and JSON path (`content/creatures/a.json $.creatures.beast.colour: …`).
The result doesn't depend on the order the files are given in.

A file that fails to parse contributes no entries. An entry elsewhere that names one of its
entries as `parent` is then reported as a dangling reference too, so fix malformed files
first.
