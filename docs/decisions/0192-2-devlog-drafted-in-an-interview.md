# Decision 0192-2: An entry is drafted in an interview with the owner

- **Status:** accepted
- **Date:** 2026-12-09
- **Issue:** #192
- **Authorised by:** owner (@SSidey), design round on #192; merging this PR authorises it
- **Supersedes:** none

## Decision
`/devlog` runs with the owner, in three moves:
1. **Outline.** From the material since the newest entry (merged PRs, Decisions added, spec milestones closed, showcase captures), the agent proposes two or three candidate topics, each in a line with its evidence. The owner picks and reacts.
2. **Ask.** Two to four short questions on the chosen topics: what mattered, what surprised, what the owner thinks.
3. **Write.** The agent writes the entry from the answers and the evidence and shows it for one last pass; it opens a PR the owner merges.

An entry states the owner's opinions only as the owner gave them in the interview, and holds no `<!-- owner: … -->` markers: the draft is near-final when the PR opens.

## Rationale
The riskiest assumption is that the owner will edit drafts regularly. A few minutes of answering is cheaper than editing, and it puts the owner's voice in from the start instead of leaving gaps to fill.

## Alternatives

| Option | Reason rejected |
|---|---|
| Draft with owner markers to fill (as before) | Depends on regular editing, the riskiest assumption |
| Publishable unattended, voice optional | Entries in the agent's voice; the owner's view missing |
| Open questions first, then draft | Harder to answer than reacting to candidate topics |
| Draft first, then ask | The owner edits instead of answering |

## Consequences
A draft can't be made unattended, so the schedule nudges instead of drafting (Decision 0192-3). Spec 0192 rewrites the skill and turns the skeleton into a briefing of candidate material.
