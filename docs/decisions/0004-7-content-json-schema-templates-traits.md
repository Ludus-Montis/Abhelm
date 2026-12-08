# Decision 0004-7: Content is strict JSON with a generated schema, templates and traits

> Superseded by Decision 0078-1 on 2026-12-07.

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #4
- **Authorised by:** owner (@SSidey), design round 1
- **Supersedes:** none

## Decision
Content (body plans, tissues, materials, creatures, items, traits, subjects) lives in JSON files under `content/`. Every content type derives serde with `deny_unknown_fields`. A JSON Schema is generated from the Rust types (`schemars`) and committed; CI fails if it is stale. Loading has three stages, and the sim sees only the last: **raw** (deserialised), **flattened** (templates resolved: an entry names a parent and overrides fields, e.g. Grey wolf ← Canine ← Beast), and **checked** (references resolved, traits expanded, seconds converted to ticks, ranges and graph invariants checked). All errors are collected, each with its file and JSON path. **Traits** are data in a registry: a trait has an id and a level, and may confer other traits and modifiers (`fiendish` confers `fire affinity 2` and `fire natural attacks`). Expansion is order-independent and rejects cycles. Entities may gain and lose traits at runtime.

## Rationale
Content authors are the owner by hand, AI agents, generators, a designer tool (as in Breach) and later modders. JSON is native to a web designer and to JSON Schema. The schema gives editors autocomplete and inline errors, and lets a designer build forms. `deny_unknown_fields` plus a checked stage makes content strict. Modders add data only; new state kinds ship as Rust.

## Alternatives

| Option | Reason rejected |
|---|---|
| RON | Pleasant by hand, but no schema ecosystem; a designer needs a converter |
| TOML | Poor for nested graphs such as body plans |
| JSON5/JSONC | Comments are nice, but parsers are less universal |
| Serde-only validation | Cross-references and ranges unchecked until runtime |
| References only, no templates | Repetition across creature families |

## Consequences
- `abhelm-content` owns loading; the sim receives checked types only.
- A designer tool is future work, reading and writing the same files against the schema.
- Mods that add state kinds without code would need a new Decision.
