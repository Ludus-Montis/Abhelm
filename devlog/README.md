# Devlog

A devlog entry is a daily write-up of what happened in Abhelm and what we learned,
drafted by an agent with `/devlog` and edited by the owner into posts and talks. It is
published on the Pages site's Devlog tab once that exists (spec 0003, step 8).

The changelog is a different thing: `CHANGELOG.md` is generated from Conventional Commits
by git-cliff (`cliff.toml`) when a release is cut, and is never hand-edited
(Decision 0002-8).

## Entry format
One file per entry: `devlog/YYYY-MM-DD-<slug>.md`, dated the day it is drafted. The date
of the newest entry is where the next one starts gathering.

```markdown
# <title>

<two-line hook: why this entry matters to the game>

_Since YYYY-MM-DD._

## What changed      grouped by theme, not by PR; each item links its PR
## Decisions         what was decided and why it matters to the game, linked
## Showcase          stills or clips worth showing, linked
## What we learned   playtests, surprises, reversed Decisions, failed approaches
## Next              the upcoming slice
```

`<!-- owner: … -->` markers stand where judgement is needed. The agent never writes the
owner's opinion of the work; the owner fills or deletes the markers before merging.

## How an entry is made
1. A scheduled task (daily, on the owner's account; Decision 0135-1) runs `/devlog`, and
   opens no draft when no PR has merged since the newest entry. It can also
   be run by hand: `/devlog [since YYYY-MM-DD]`.
2. `.claude/skills/devlog/devlog_entry.py` writes the skeleton and cites every source item
   with a link: merged PRs and added Decisions today; showcase captures and event-log
   stories as those sources arrive.
3. The agent regroups the citations by theme, writes the prose and opens a draft PR on
   `chore/devlog-<date>` titled `docs(devlog): <title>`.
4. The owner edits and merges it.
