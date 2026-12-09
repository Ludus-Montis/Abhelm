# Decision 0135-1: The devlog draft is daily, skipped when nothing changed

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #135
- **Authorised by:** owner (@SSidey), in session, 2026-12-09
- **Supersedes:** Decision 0002-15

## Decision
`/devlog` drafts `devlog/YYYY-MM-DD-slug.md` from merged PRs, Decisions, showcase stills and event-log stories since the last entry, including a 'what we learned' section. A scheduled task on the owner's account runs it **daily** in a fresh session and opens a draft PR for the owner to edit. A day with no PR merged since the newest entry gets no draft. Entries also appear on the site's Devlog tab.

## Rationale
New content lands every day; a fortnightly draft would cover too much to edit into a post, and would leave the Devlog tab stale.

## Alternatives

| Option | Reason rejected |
|---|---|
| Fortnightly (Decision 0002-15) | Too much lands in a fortnight at the current pace |
| Weekly | Still several dozen PRs an entry today |
| Daily, even when nothing changed | Empty drafts for the owner to close |

## Consequences
The devlog README, the skill, the workflow doc, the glossary and spec 0003 step 9 say daily. The scheduled task is created with the owner (#135).
