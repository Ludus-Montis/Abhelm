# Decision 0071-1: Every PR is filed: labels and a milestone, inherited from its issues

- **Status:** accepted
- **Date:** 2026-12-07
- **Issue:** #71
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
Every PR carries labels and, when it closes an issue in a milestone, that milestone. A
required check, `pr-filing`, sets both and fails a PR it can't file:

- **Inherited:** the type (`bug`, `enhancement`, `design`, `implementation`, `chore`), `area:*`,
  `horizon:*` and `priority:*` labels of every issue the PR closes, and their milestone.
- **Derived:** with no inherited type, the type from the Conventional Commit title (`feat` →
  `enhancement`, `fix` → `bug`, `docs` → `design`, any other type → `chore`). The `area:*`
  labels of the paths the PR changes are always added.
- **Never undone:** the check adds what is missing. It removes no label and leaves a
  milestone someone set.
- **Fails** when no type can be found, or when the closing issues are in two or more
  milestones and the PR has none.

The Project is `project-status`'s job (Decision 0002-7), unchanged.

## Rationale
The Project, the milestones and the changelog are read by label and milestone. A PR without
them is invisible to all three. The issue already carries the triaged answer, so copying it
asks no one to decide anything twice, and deriving the rest from the title and paths keeps
the rule mechanical: no agent and no owner files a PR by hand.

## Alternatives

| Option | Reason rejected |
|---|---|
| Agents label PRs when they open them | Labels and milestones are the owner's and `github-sync`'s writes (workflow.md), and a rule that relies on each session remembering is unenforced |
| Only enforce: fail an unfiled PR and leave the filing to people | It turns copying into review work, and the answer is already on the issue |
| GitHub's own "auto-add" and labeler actions | The labeler action covers paths only, not inheritance or milestones, and it is a third-party action (CI uses GitHub-owned actions only) |

## Consequences
- `.github/workflows/pr-filing.yml` and `ci/github/pr_filing.py`; the owner makes `filing`
  a required check on `main`.
- A PR closing issues from two specs needs its milestone set by hand, or splitting.
- Dependabot's token is read-only, so `.github/dependabot.yml` labels its PRs `chore` and
  `area:infra` itself.
- A new top-level folder needs a line in `AREA_FROM_PATH`, or it counts as `area:infra`.
