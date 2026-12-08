# Decision 0088-3: Display names live in locale files keyed by namespaced key

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #88
- **Authorised by:** owner (@SSidey), design round on #88
- **Supersedes:** none

## Decision
An entry holds no display name. Each package has locale files,
`content/<namespace>/locale/<lang>.json`, mapping a namespaced key and a field to text:
`"base:grey_wolf.name": "Grey Wolf"`. The loader checks that every entry has a `name` in
`en`, and that every locale key names an entry in that package or in one it depends on. A
package may give names for a dependency's entries (a translation package), and the
dependent package's text wins, as overrides do (Decision 0088-2).

A **display name** is the truth-side name of an entry. What a character perceives a
creature as ("a large canine") is belief, derived through perception and knowledge, and
never read from a display name. Until #79 settles perception, a frontend receives no
display names.

## Rationale
Translation never touches content, so a translator's PR can't change a stat. Keying by
namespaced key keeps locale files readable, unlike entry ids. Keeping names on the truth
side stops a frontend from learning what a thing *is* from its label (Pillar 1: knowledge
is earned).

## Alternatives

| Option | Reason rejected |
|---|---|
| A `name` field on each entry | Translation edits content files; one language only |
| Locale keyed by entry id | Unreadable to translators |
| Defer names | `description` on entries would grow into names; same migration later |

## Consequences
- The checked content holds a name table beside the entries. The sim doesn't read it.
- The glossary separates *display name* (truth) from the perceived name (belief).
