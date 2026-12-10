# ci/followups: follow-up issues for review findings left open at merge

Spec 0057, Decisions 0057-1 and 0057-2. When a PR merges, each review finding still open
becomes a follow-up issue. `run.py` is the merge-time job; the other modules are its pure,
functional core.

| File | What |
|---|---|
| `findings.py` | `parse_findings(pr_body, comments, threads)`: every review finding on a PR, as sorted `Finding` records. Pure: no I/O |
| `replies.py` | `open_findings(found, comments)`: the findings still open once every reply is folded in. Pure: no I/O |
| `plan.py` | `plan_follow_ups(pr, found, existing_markers)`: the follow-up issues still to create, sorted by marker. Pure: no I/O |
| `run.py` | The merge-time job: reads a merged PR, runs the three above, and files the plan (below) |
| `test_conventions.py` | Parses the fenced examples in `.claude/agents/step-reviewer.md` (a step review) and the implement-step skill (a `### Replies` table), so a prompt edit that breaks their shape fails a test |
| `fixtures/` | Step reviews and PR bodies copied verbatim from merged PRs (#16, #56, #61, #87), and two Claude review comments written from `.github/claude-review-prompt.md` |

## What `parse_findings` reads

| Source | Where | Id | Type |
|---|---|---|---|
| Step review | each row of the table under a `### Step review (round <n>)` heading, before the next heading (a review written as prose has none) | `S<n>.<#>` | `must`, `nit`: nit; `doubt`: doubt |
| Claude review | the `<!-- claude-review -->` comment's `### Findings` bullets, except "None." | `C<n>` | nit |
| Rubric-judge | the JSON `doubts` between `<!-- rubric-judge -->` markers in the PR body (a ```` ```json ```` fence is allowed, and prose after it is ignored; an empty block or `N/A: …` holds none) | `D<n>` | doubt |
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

## What `open_findings` keeps open

Every reply to a finding id is folded in time order, and the latest decides (Decision
0057-2). A reply is a row of a `### Replies` table (`| Id | Response |`), timed by its
comment's `created_at`, or a step-review row's own `Response` cell (PR #56), timed by the
comment's `updated_at`. Replies at the same time are ordered by comment id (GitHub numbers
comments as they are posted), then the row's place, so the later-posted reply is accepted
and the order of `comments` doesn't matter. `reply_ties(found, comments)` lists each finding
whose deciding replies tie and disagree (`ReplyTie`: the accepted reply and the others), so
the merge job can show both in its run output; a tie files nothing on its own.

| Response starts with | The finding is |
|---|---|
| `Fixed` (with or without `in <sha>`), `Kept`, `Recorded in` | closed |
| `Later`, or there is no reply | open |
| anything else | open, as an unreadable finding quoting the reply |

A step-review row whose suggested fix is "None needed" starts closed (as `Kept`); a later
reply can reopen it. Replies to an id no review has (a step review posted as prose, or a
rubric-judge block that couldn't be read) are folded the same way: a closing reply files
nothing, `Later` is an open finding quoting its Response (a doubt for `D<n>`, else a nit),
and anything else is an unreadable finding. A finding whose latest reply is unreadable
comes back as an unreadable nit with the same id, whatever its type was: an unreadable
item is always filed as a nit (`findings.unreadable`). Threads and unreadable findings are
always open.

## What `plan_follow_ups` files

One follow-up issue per open finding (Decision 0057-1). `pr` is a dict as
`ci/github/pr_filing.py` reads one (`number`, `html_url`, `closing` in `Closes #N` order,
each with `number` and `milestone`); the first closing issue is the triggering issue.

| Field | Value |
|---|---|
| title | `Nit: ` or `Doubt: ` and the finding's first sentence, cut to 80 characters with `…`; an unreadable finding says it could not be read |
| body | the PR, the triggering issue, every other issue the PR closes, the source link (the PR itself for rubric-judge doubts), the id, where and suggested fix, the finding quoted (or the raw text fenced, if unreadable), and the follow-up marker |
| labels | `tech-debt` for a nit or `doubt` for a doubt, never both, and `needs-triage` |
| parent, milestone | the triggering issue and its milestone number, or none if the PR closes nothing |

The follow-up marker is `<!-- review-followup: pr <P> <nit|doubt> <item> -->`. The item is
the finding id, a thread's URL fragment (`discussion_r…`), or for an unreadable finding its
id or source plus a digest of its raw text. Findings that would share a marker get `-2`,
`-3`, … in sorted order, so none is dropped and a rerun gives each the same marker. `existing_markers` holds the text inside such
lines; a finding whose marker is in it is not planned again. The plan is the same whatever
the order of the findings.

## What the merge-time job does

`.github/workflows/review-followups.yml` runs `run.py` on `pull_request: closed`, guarded by
`github.event.pull_request.merged == true`, with `issues: write` and `pull-requests: read`.
`run.py`:
1. reads the PR's body and issue comments (REST), and its closing issues and review threads
   (GraphQL, `ProjectClient.pull_request_review`; a thread is its first comment);
2. reads the follow-up markers on every issue labelled `tech-debt` or `doubt`, open or closed;
3. runs `parse_findings`, `open_findings` and `plan_follow_ups`, and prints each reply tie;
4. creates each planned issue with its labels and milestone, adds it as a sub-issue of the
   triggering issue, and writes one line per created issue to the job summary.

A rerun finds the markers it filed and creates nothing. A follow-up issue that loses both
`tech-debt` and `doubt` in triage is no longer read, so a rerun would file it again.
Creating an issue and making it a sub-issue are two writes: if the second fails, the issue
already carries its marker, so a rerun leaves it without a parent. The job fails loudly
then, and the owner adds the parent by hand.

    python3 ci/followups/run.py --dry-run --pr 61   # GITHUB_TOKEN set: print the plan, write nothing

`tech-debt` and `doubt` are in `labels.FIXED`, so `github-sync` creates them.

Tests: `python3 -m unittest discover -s ci/followups -p "test_*.py"`; `test_run.py` runs the
job end to end against `ci/github/fake_client.py`.
