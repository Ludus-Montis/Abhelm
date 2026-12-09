# Decision 0192-1: A devlog entry is a short record of design thinking, lessons and visible progress

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #192
- **Authorised by:** owner (@SSidey), design round on #192; merging this PR authorises it
- **Supersedes:** Decision 0002-15

## Decision
A devlog entry is written for the owner: a record of the project, and raw material for talks and blog posts. It is not a log of events. An entry is prose of 300 to 600 words on one to three topics, giving its space to design thinking (why the game is shaped this way, trade-offs, what was reversed), what was learned (surprises, failed approaches, building with agents) and visible progress (what can now be seen or played). CI, tooling and dependency churn appear only when they changed how the game is made. The tone is plain: it reports, and doesn't praise the work.

PRs and Decisions are linked inline, only where they back a point; an entry has no list of sources (`CHANGELOG.md` lists every PR). Pictures are showcase stills or clips of the period's PRs, linked from the release assets where they are stored, never copied into the repo.

Entries are drafted with `/devlog` (Decision 0192-2) and live in `devlog/YYYY-MM-DD-slug.md`, shown on the site's Devlog tab.

## Rationale
The pre-mortem's regrets were drafts too dry to post, a pile of unedited drafts, the agent's voice standing in for the owner's, and no pictures. The first draft (PR #185) listed every PR and Decision; its prose rewrite was the right kind of thing but over-detailed and aggrandising. Short entries on few topics are cheap to finish and combine later into longer posts.

## Alternatives

| Option | Reason rejected |
|---|---|
| A log of everything merged (Decision 0002-15's draft) | Reads as a changelog; the changelog already exists |
| Inline links plus a Sources list | The list repeats the changelog and doubles the length |
| Written for players or other developers | The owner chose a personal record and talk material; public posts are cut from it |
| Stills committed under `devlog/` | Copies of assets the showcase already stores |

## Consequences
Spec 0192: the devlog's gathering, its README and skill change. PR #185's draft is redone through the interview.
