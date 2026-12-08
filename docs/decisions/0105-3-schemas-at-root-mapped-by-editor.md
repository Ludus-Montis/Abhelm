# Decision 0105-3: Schemas live in `schema/` at the root, one per file kind, mapped to files by editor settings

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #105
- **Authorised by:** owner (@SSidey), design round on #105
- **Supersedes:** none

## Decision
1. Generated schemas live in `schema/` at the repository root, one per kind of file, named
   `<kind>.schema.json`: `content-file.schema.json` now; `package.schema.json` (for
   `package.json`, Decision 0088-2) and `locale.schema.json` (for `locale/<lang>.json`,
   Decision 0088-3) when those files arrive.
2. Content files don't name their schema. A committed `.vscode/settings.json`
   (`json.schemas`) maps each schema to its files by glob, written so it holds at any
   package depth. Other editors can be added the same way.
3. `$schema` stays allowed in a content file, as an optional string the loader ignores, so a
   modder's editor can use it; our own files don't carry it.

## Rationale
Decision 0088-2 makes every folder under `content/` a package, so `content/schema/` would
read as a package called `schema`. A relative `$schema` path depends on how deep a file
sits, and breaks when content moves to `content/base/` or a modder's package lives
elsewhere. A glob mapping in one file has no path to break.

## Alternatives

| Option | Reason rejected |
|---|---|
| `schema/` at root with a relative `$schema` in every file | The path depends on depth and breaks when content moves |
| `content/.schema/` | Package discovery would need a dot-name exception: a special case |
| `content/schema/` (as #101 built it) | Collides with package folders under Decision 0088-2 |

## Consequences
- `cargo xtask schema` writes to `schema/`; `schema --check` checks every file there.
- An editor without a mapping gets no schema until one is added or the author adds `$schema`
  by hand.
