# ci/followups: follow-up issues for review findings left open at merge

Spec 0057, Decisions 0057-1 and 0057-2. When a PR merges, each review finding still open
becomes a follow-up issue. This directory is built a step at a time; so far it holds the
parser.

| File | What |
|---|---|
| `findings.py` | `parse_findings(pr_body, comments, threads)`: every review finding on a PR, as sorted `Finding` records. Pure: no I/O |
| `fixtures/` | Step reviews and PR bodies copied verbatim from merged PRs (#16, #56, #61, #87), and two Claude review comments written from `.github/claude-review-prompt.md` |

## What `parse_findings` reads

| Source | Where | Id | Type |
|---|---|---|---|
| Step review | each `### Step review (round <n>)` table row | `S<n>.<#>` | `must`, `nit`: nit; `doubt`: doubt |
| Claude review | the `<!-- claude-review -->` comment's `### Findings` bullets, except "None." | `C<n>` | nit |
| Rubric-judge | the JSON `doubts` between `<!-- rubric-judge -->` markers in the PR body (a ```` ```json ```` fence is allowed) | `D<n>` | doubt |
| Review thread | each thread passed in with `isResolved` false (`id`, `isResolved`, `body`, `url`) | none: known by its `link` | nit |

A step-review table may end in `Suggested fix` (`Finding.fix`) or, as on PR #56, in the
session's `Response` (`Finding.response`). A row with a missing cell or an unknown
Severity, a table without the needed columns, a Claude review without `### Findings`, or
rubric-judge markers around anything but JSON with a list of string `doubts` becomes one
`Finding` with `unreadable` set and the raw text in `raw`; it is never an exception. The
result is sorted by source, then id, so the order of `comments` and `threads` doesn't
matter.

Ids come from position (Decision 0057-2), so two comments with the same step-review
round, or two Claude review comments, give the same id. Neither happens in the current flow
(each round is posted once, and the Claude review is one sticky comment), so a finding is
keyed on its id plus its `link`, which differs between comments.

Tests: `python3 -m unittest discover -s ci/followups -p "test_*.py"`.
