# Decision 0088-1: Content entries are identified by a minted UUID and named by a namespaced key

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #88
- **Authorised by:** owner (@SSidey), design round on #88
- **Supersedes:** none

## Decision
Every content entry has two names:
1. **Entry id:** a random UUID (v4), written in the entry as `"id"`. It is minted once,
   when the entry is created, by `cargo xtask content new <kind> <key>`, and never at load.
   It doesn't derive from the key, so a rename keeps it. **Every reference between entries
   is written as an entry id**, in files as well as in checked content, saves and event logs.
   The loader accepts entry ids only and does no key resolution.
2. **Entry key:** the readable name (`grey_wolf`), the entry's map key in its section. It is
   unique within its package's namespace. The **namespaced key** (`base:grey_wolf`) is
   derived from the package manifest (Decision 0088-2) and never written in an entry, so it
   can't drift.

Errors and `cargo xtask content explain` always print both: `base:grey_wolf (9b2e4c1a)`.
`cargo xtask content id <ns:key>` prints an entry's full id for pasting into a reference.

These stay load errors, and each reports **every** definition with its file and JSON path:
an entry id defined twice outside an override, and an entry key repeated within one
namespace. An unknown entry id in a reference reports the reference's path and, when one
exists, the known id it nearly matches, with that entry's namespaced key.

Only entries get ids. Parts nested inside an entry (the parts of a body plan) use local keys
unless something outside the entry references them; #81 settles that.

## Rationale
The owner wants uniqueness guaranteed across packages and mods, and renames that don't
break references. Resolving keys at load (with rename aliases or key+id pairs) would need a
large amount of scaffolding: alias lists, agreement checks and a formatter. UUIDs in the
files need three small tools instead: `new`, `id`, and errors that name keys. The
pre-mortem's riskiest assumption is that people and agents can write and review UUID
references with only those tools. Spec 0088 step 1 tests it first.

## Alternatives

| Option | Reason rejected |
|---|---|
| Readable keys only, with namespaces | A rename breaks every reference, mods included |
| Keys in files, resolved to UUIDs at load, with `former_keys` aliases on rename | Alias scaffolding, and a second way to name one entry |
| Key+UUID pairs in references (`base:fiendish#9b2e4c1a`), checked for agreement | Noisier files and an extra disagreement error; still needs a formatter |
| UUIDs generated at load | Not stable across runs or saves; breaks determinism |
| UUIDs derived from the key (v5) | A rename changes the id |

## Consequences
- Existing content gains an `id` per entry, and trait references become entry ids
  (spec 0088 step 1). The `*Id` types in `abhelm-content` wrap a UUID, not a string.
- The current `DuplicateId` error, which names only the later file, becomes two errors
  (duplicate entry id, duplicate entry key) that name every definition. This settles the
  doubt raised on PR #87.
- Diffs of references show UUIDs. Reviewers read them through `explain` and the error text.
  Whether a designer tool replaces the xtask commands is open in a separate issue.
