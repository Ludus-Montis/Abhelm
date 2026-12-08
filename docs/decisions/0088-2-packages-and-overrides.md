# Decision 0088-2: Packages declare dependencies; overrides replace whole entries of a dependency

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #88
- **Authorised by:** owner (@SSidey), design round on #88
- **Supersedes:** none

## Decision
**Packages.** Content is grouped into packages. A package is a folder `content/<namespace>/`
holding a manifest, `package.json`, which declares `namespace`, `version` and `depends_on`
(a set of namespaces). Every entry in the package's files belongs to that namespace. H1
ships one package, `base`.

**Load order is derived, never declared.** A package loads after the packages it depends
on. A dependency cycle, a missing dependency, or two packages with one namespace is a load
error. There is no load-order list, and no file order or package order decides an outcome.

**Overrides.** A package replaces another package's entry only explicitly and only whole.
It writes a top-level `overrides` section, mapping a kind and a target entry id to a
complete entry body. The replacement keeps the target's entry id and namespaced key, so
references, saves and display names are unchanged. A package may override only entries of
packages it depends on, directly or transitively. When two packages override one entry:
- if one depends on the other, the dependent package's override wins, and `explain` lists
  the shadowed definitions;
- if neither depends on the other, it is a load error that names both overrides.

An override that names an unknown entry id, or an entry of a package it doesn't depend on,
is a load error.

## Rationale
The owner wants overrides that are explicit and deterministic. Deriving order from
dependencies gives one answer for any set of packages with no tie-break rule, and nothing to
maintain until a player has mods to rank. Whole-entry replacement keeps Decision 0078-1's
single written source for every value: field patching would bring templates back.
Unrelated packages that disagree are reported, never resolved silently, because silent
shadowing hides where a value comes from.

## Alternatives

| Option | Reason rejected |
|---|---|
| A declared load-order list; the later package wins silently | A list to maintain; outcomes decided by its order for unrelated packages |
| Dependencies plus a player's list ranking unrelated packages | Builds a mod-list feature before any mod exists; can be added later |
| Silent "last loaded wins" | Hides where a value comes from (0078-1); order would decide outcomes (0004-7) |
| An `"override": true` flag on a normal entry | Looks like a definition at a glance; its key could disagree with the target's |
| Field-level patches | Templates by another name (0078-1) |

## Consequences
- `content/` moves under `content/base/` with a manifest (spec 0088 step 2).
- `explain` shows, per entry, the package it came from and any shadowed definitions.
- Whether overrides need a stated reason or a list shown to players is open in a separate
  issue; until then `explain` is the only report.
