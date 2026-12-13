# Decision 0410-2: GitHub wakes the coordinator, by the carrier a spike picks

- **Status:** accepted
- **Date:** 2026-12-13
- **Issue:** #410
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
Two GitHub events on a step PR wake the coordinator session: the PR being marked ready
for review, and the PR closing. A step session never wakes it. Neither does a scheduled
check. The owner's `/cascade continue #C` or `/cascade status #C` can still wake it by
hand.

The **carrier** of the wake is the first of these two that spec 0410's spike shows works
end to end, preferring the first if both do:

1. **A GitHub-event task.** A Claude task triggered by `pull_request` events on
   `Ludus-Montis/abhelm`, fired into the coordinator session (`persistent_session_id`), so
   the woken session keeps its repository, GitHub access and session tools. A wake for a
   PR that belongs to no running cascade ends in one line.
2. **A cascade inbox PR.** One draft PR per cascade that is never merged. The coordinator
   subscribes to it (`subscribe_pr_activity`), and the `cascade-report` workflow comments
   on it with each ready and merge event, which wakes the coordinator. The record stays the
   issue it is now.

The spike records which carrier works, and the evidence, in spec 0410. A carrier that
works needs no new Decision. If neither works, the spike reports that, and a new Decision
chooses again (for example #226, a GitHub Action as the coordinator).

## Rationale
The owner asked that something on GitHub's side, a merge event, report back and wake the
cascade, so that no stall depends on one session remembering to do it. Both carriers are
unproven. Decision 0313-1 records that tasks fired without a session get no tools, and
that a task's GitHub event can't be narrowed to one issue's comments. Firing into a
persistent session avoids the first problem, and filtering by PR avoids the second, but
neither has been tried. A bot comment on a subscribed PR should wake a session, but that
hasn't been seen either. The owner chose a spike over a guess. Wakes follow PR events, so
each wake carries its report, and order doesn't matter: every run reconciles from the
record and the facts (Decision 0410-1).

## Alternatives

| Option | Reason rejected |
|---|---|
| The step session wakes the coordinator (Decisions 0313-1, 0221-1) | Fails when the session doesn't reach its last job (#410) |
| Pick a carrier now, without a spike | Both are unproven; the owner chose to test |
| The record itself becomes a draft PR | Breaks the record's Project Status, its `blocked_by` links and the `cascade` label workflow; an inbox PR beside the record avoids that |
| A scheduled poll of the record | A fallback check-in, which `CLAUDE.md` forbids, and it costs a wake per interval whether or not anything changed |
| A GitHub Action as the coordinator (#226) | Starting cloud sessions from CI is unproven; kept as the fallback if neither carrier works |
| `watch_url` | It takes only posts signed by the artifact service, so GitHub can't deliver to it |

## Consequences
The cascade skill's start sets up the chosen carrier, and its end or stop tears it down
(deletes the task or closes the inbox PR). The `cascade-report` workflow listens for
`ready_for_review` as well as `closed`. Only the inbox carrier gives it a second comment
target. Under the task carrier, the owner sets up the GitHub event on the task's page
once.
