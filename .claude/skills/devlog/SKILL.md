---
name: devlog
description: "Draft an Abhelm devlog entry (devlog/YYYY-MM-DD-slug.md) from what happened since the last entry: merged PRs, new Decisions, showcase captures, playtest notes and event-log stories, with a 'what we learned' section, and open it as a draft PR for the owner to edit. Use when asked for a devlog, a progress write-up or blog material, when the fortnightly scheduled task fires, or when invoked as /devlog."
argument-hint: "[since YYYY-MM-DD]"
---

# Drafting a devlog entry

The owner edits drafts into posts and talks. You gather and draft; the voice and the
verdicts are theirs.

1. **Since when:** the date of the newest file in `devlog/` (or the argument). With none,
   use the first commit.
2. **Gather**, reading summaries, not diffs:
   - merged PRs: `gh api -X GET search/issues -f q='repo:Ludus-Montis/abhelm is:pr is:merged merged:>=<date>' --jq '.items[] | "\(.number) \(.title) \(.html_url)"'`
   - new or superseded Decisions (`git log --since=<date> --name-status -- docs/decisions/`)
   - showcase captures and metrics history from the site's data, once they exist
   - `docs/playtests/` notes, and notable event-log stories from showcase runs
3. **Draft** `devlog/YYYY-MM-DD-<slug>.md`:
   - a title and a two-line hook
   - **What changed:** grouped by theme, not by PR; each item links its PR
   - **Decisions:** what was decided and why it matters to the game, linked
   - **Showcase:** stills or clips worth showing, linked
   - **What we learned:** from playtests, surprises, reversed Decisions, failed approaches
   - **Next:** what the upcoming slice is
   - `<!-- owner: voice, opinions and verdicts go here -->` where judgement is needed. Never
     invent the owner's opinion of the work.
4. **Open it** on `chore/devlog-<date>` as a draft PR titled `docs(devlog): <title>`, and stop.
