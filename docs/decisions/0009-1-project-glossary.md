# Decision 0009-1: A shared project glossary governs names

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #9
- **Authorised by:** owner (@SSidey), follow-up to the infrastructure planning interview
- **Supersedes:** none

## Decision
`docs/reference/glossary.md` is the project language: one entry per term, with its definition, the identifier forms it takes in code and data, whether it is truth-side or belief-side, and its source (a design doc section or Decision). Before naming any new type, module, field, function, content key or data file, an agent looks the concept up in the glossary and uses its term. A concept that isn't there is added in the same PR, by the session that introduces it. Synonyms are recorded as 'not' entries pointing at the chosen term. Generic names (`util`, `helper`, `common`, `manager`, `data`, `process`, `handle`, `base`, `info`, `stuff`, `foo`, `bar`) are banned outside a narrow scope.

## Rationale
Abhelm's design depends on fine distinctions (truth or belief, subject, aspect or depth, clarity or trust). Names that drift between sessions blur those distinctions in code. One discrete glossary is cheaper to check than many agents' guesses, and it doubles as reference documentation.

## Alternatives

| Option | Reason rejected |
|---|---|
| Rust naming conventions only | Covers casing, not meaning |
| Glossary written after the fact | Names are already in use by then |

## Consequences
CLAUDE.md, `/implement-step`, `/design-round` and `step-reviewer` check names against the glossary. clippy `disallowed-names` covers the generic list (step 1). `xtask glossary` (spec 0003 step 4) reports public items in `abhelm-api` and `abhelm-perception` whose words aren't in the glossary (advisory).
