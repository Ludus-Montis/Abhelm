# Decision 0105-2: Schema definitions are named by glossary terms, not Rust type names

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #105
- **Authorised by:** owner (@SSidey), design round on #105
- **Supersedes:** none

## Decision
Every raw content type that appears in a schema carries `#[schemars(rename = "<Term>")]`,
where `<Term>` is its glossary term in PascalCase (`RawCreature` becomes `Creature`,
`RawTrait` becomes `Trait`). A test fails if any `$defs` name, or the schema `title`,
starts with `Raw` or isn't a glossary term.

## Rationale
Editors show `$defs` names in hovers and errors, so they are what authors and modders read.
They should be the project's language (Decision 0009-1), and a Rust rename or refactor must
not change a published schema.

## Alternatives

| Option | Reason rejected |
|---|---|
| A transform that strips the `Raw` prefix | The name still follows the Rust name; a Rust rename still changes the schema |
| Leave the Rust names | `RawCreature` in editors, and refactors change the schema |

## Consequences
- A new content type needs a glossary term before it can appear in a schema.
