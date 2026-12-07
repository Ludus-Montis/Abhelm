# Decision 0078-1: Content composes by reference, with no template inheritance

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #78
- **Authorised by:** owner (@SSidey), design round on #78
- **Supersedes:** Decision 0004-7 (its templates only)

## Decision
Content entries have no `parent` and inherit no fields. An entry is composed of its own
fields and of **references** to other entries by id: traits now, a body plan when bodies
reach content (Decision 0078-3). A field that holds one value is written once, on the entry.
A field that holds many (`traits`) is a **set**: it has no order, and the same id listed twice
is a load error. Every value in checked content therefore has one written source, a file
and a JSON path.

Loading has two stages: **raw** (deserialised) and **checked** (references resolved,
seconds converted to ticks, ranges and graph invariants checked). The flattened stage is
gone. The rest of Decision 0004-7 stands: strict JSON with `deny_unknown_fields`, a schema
generated from the Rust types and checked in CI, traits as data in a registry, all errors
collected with file and JSON path, and order-independent loading.

**Provenance** is the loader's job. `cargo xtask content explain <id>` prints each checked
field of an entry with the file and JSON path it came from, and each of its traits as
*listed* (with its path) or *conferred by* another trait (with that trait's path). Sim types
carry no provenance.

## Rationale
The owner's pre-mortem named five regrets: deep chains that hide where a value comes from;
diamond families that a single parent can't express; conflict rules once several templates
set one field; templates and traits as two ways to say the same thing; and no way to test
or find where an influence lives. The riskiest assumption in Decision 0004-7 was that authors
want inheritance; the owner doesn't. Composing by reference removes chains, diamonds and
conflicts by construction. Cross-family variety (a fiendish anything, a draconic leg) is
traits, the one mechanism for it.

## Alternatives

| Option | Reason rejected |
|---|---|
| Single-parent templates (Decision 0004-7, as built in PR #65) | Deep chains hide sources; no diamonds; overlaps traits |
| Multiple templates (mixins) with a conflict error or priority | Keeps field inheritance and adds conflict churn |
| Typed slots plus a depth-1 `parent` for defaults | Two mechanisms for reuse, the overlap the owner named |
| Provenance in checked types | Doubles the size of sim-facing types for a tooling need |

## Consequences
- Spec 0004 step 8 loads raw and checked stages with no templates. PR #65, which built
  templates, closed unmerged.
- Variants repeat a few fields and references (`fiendish_wolf` repeats `grey_wolf`'s timings
  and lists `fiendish`). Reuse of anatomy comes from body plans (Decision 0078-3), not
  from creature entries.
- `docs/design/05` and `09`'s talk of templates with overrides is replaced by references.
- From Decision 0004-7 there remain the JSON format, the schema, the registry, collected
  errors and order independence.
