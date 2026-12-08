# Decision 0105-1: The content schema describes the valid authored shape, held to the loader by an agreement test

> Superseded by Decision 0105-4 on 2026-12-08.

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #105
- **Authorised by:** owner (@SSidey), design round on #105
- **Supersedes:** none (refines the schema clause of Decision 0004-7, which Decision 0078-1 kept)

## Decision
1. **What it describes.** The content schema describes what a valid content file is, not
   what the raw parser tolerates. A field the checked stage requires is `required` in the
   schema, a field is never typed nullable, and every check the loader makes on a single
   value in isolation (a duration above zero, later a key's grammar) is a schema
   constraint too.
2. **How it is produced.** It is still generated from the raw content types, which stay the
   single source. The raw types keep `Option` fields, so serde still parses a missing field
   as `None` and the checked stage still reports each one at its own JSON path. The schema
   gets the valid shape from:
   - generator settings: `Option` adds no `null` type (`option_add_null_type = false`);
   - `#[schemars(required)]` on each field the checked stage requires;
   - `#[schemars(extend(...))]` for value constraints (`exclusiveMinimum: 0` on durations);
   - one transform over the whole schema that removes `format` values that aren't JSON
     Schema formats (`double`, `float`, `int32`, ...).
3. **Agreement test.** One test runs a fixture set through a JSON Schema validator and
   through the loader and asserts the verdicts agree:
   - every fixture the loader accepts, the schema accepts (an editor never shows a false
     error);
   - every fixture the schema rejects, the loader rejects;
   - a **field sweep**: for every field of every entry in the valid fixtures, removing it
     and setting it to `null` gives the same verdict from both. A required field without
     `#[schemars(required)]` fails the sweep, whoever adds it.
   - Checks the schema can't express (references across entries or files, a duration that
     rounds to zero ticks) are loader-only fixtures: the schema accepts them, the loader
     rejects them, and each names the reason the schema can't.

## Rationale
The schema's job is to catch mistakes in an editor before a load. A schema derived from the
loose raw stage accepts `{"creatures": {"x": {}}}` and `"wind_up": null`, the commonest
mistakes. The owner's pre-mortem named drift between schema and loader as the regret, and
annotations working without breaking per-path errors as the riskiest assumption. The
agreement test answers both: it proves the annotations, and it fails on drift for good.

## Alternatives

| Option | Reason rejected |
|---|---|
| Separate authored-shape types for the schema | A second definition of every content type that can drift |
| Post-process the generated JSON (strip null, add required) | The rewrite rules are a hidden second source, applied by name |
| Keep the raw shape and document it | Editors miss the mistakes they should catch |
| Snapshot assertions on the schema text | Checks the text, not the behaviour; doesn't catch an unannotated new field |

## Consequences
- A JSON Schema validator (`jsonschema`) becomes a dev-dependency of `xtask`.
- Adding a required field to a raw type means adding `#[schemars(required)]`, or the field
  sweep fails. Adding a single-value check to the loader means adding its schema
  constraint, or a fixture for it fails.
- The checked stage's errors are unchanged.
