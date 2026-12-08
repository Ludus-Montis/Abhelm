# Decision 0057-1: One merge-time job raises nits and doubts as follow-up issues

- **Status:** accepted
- **Date:** 2026-12-08
- **Issue:** #57 (and #92, folded into it)
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
Nits and doubts left open on a PR are raised by **one job** when the PR merges: a
`pull_request: closed` workflow guarded by `merged == true`. It is option 1 of #92. A
doubt is not routed into a spec, and there is no separate doubts register.

- **One follow-up issue per item:** one for each open nit and one for each open doubt.
  No per-PR roll-up issue.
- **Two distinct types.** Every follow-up issue gets exactly one type label, and never
  both:
  - A **nit** gets `tech-debt`. A nit is a small finding about the change's own code or
    docs, such as a step-reviewer `nit` row or a Claude review finding.
  - A **doubt** gets `doubt`. A doubt is a concern about later work or an assumption that
    later work must keep, such as an entry in the rubric-judge's `doubts` array.
  - The issue title starts `Nit:` or `Doubt:`, so the type also shows without labels.
- **Tracked against the issue the PR closes.** The triggering issue is the first
  `Closes #N` in the PR body (for a step PR, its step issue).
  - Each follow-up issue becomes a **sub-issue** of the triggering issue, as `github-sync`
    does for step issues.
  - It inherits the triggering issue's milestone (as Decision 0071-1 does for PRs).
  - Its body names the triggering issue, every other issue the PR closes, the PR, and the
    comment, review thread or PR-body block it came from.
  - A PR that closes no issue raises its follow-up issues with no parent, linked to the PR
    only.
- **No duplicates on a rerun:** each follow-up issue carries a hidden marker line naming
  the PR, the type and the item. The job skips an item whose marker already exists.

## Rationale
Nits and doubts come from the same reviews, at the same moment, and are lost the same way
once the PR merges, so one job and one parser cover both. Keeping them as separate types
matters because they are acted on differently. A nit is debt in code that has already
merged and can be fixed on its own. A doubt is guidance or a risk for a later step, which
someone has to read before that step is built. As sub-issues of the triggering issue, both
stay attached to the work that raised them and can be found from the step and its spec.

## Alternatives

| Option | Reason rejected |
|---|---|
| Route each doubt into the spec step it concerns (#92 option 2) | Needs a target for every doubt, and the agent that edits a spec at merge would make edits the owner never reviewed |
| One running register: a doc or a single tracking issue (#92 option 3) | Loses the link to the triggering issue, and a long list is hard to triage or close item by item |
| One label for both (`tech-debt`) | Mixes fixable debt with guidance for later steps; triage and the step builder can't tell them apart |
| One issue per PR listing all its items | An item can't be closed, labelled or prioritised on its own |

## Consequences
- `ci/github/labels.py` gains `tech-debt` and `doubt` in its type labels, so `github-sync`
  creates them.
- A pure parser under `ci/` reads the step-reviewer comment, the Claude review sticky
  comment, unresolved review threads and the `<!-- rubric-judge -->` block. It is tested
  test-first against fixtures, like `ci/review/claude_review.py`. A thin workflow files the
  issues through `ci/github/github_client.py`.
- The rubric-judge's `doubts` entries and the step-reviewer's findings need a stable,
  parseable shape. Changing the agent prompts in `.claude/agents/` is part of building this.
- #57's other open questions are **not** settled here. They are left for the spec that
  builds this:
  - which findings count as nits;
  - how a table row records that it is resolved;
  - whether "kept as the spec says" counts as open;
  - whether a doubt `/implement-step` already answered still counts;
  - whether follow-up issues also get `needs-triage`.
