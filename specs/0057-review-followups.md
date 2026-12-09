---
spec_type: hybrid
issue: 57
status: ready
---

# Spec 0057: Review follow-ups at merge

## Pre-mortem
- **Regret in a month:** an issue flood. The job files many low-value follow-up issues
  (fixed items, "None needed" nits, decisions kept on purpose), so `tech-debt` and `doubt`
  become noise nobody triages.
- **Riskiest assumption:** that the step-reviewer, the rubric-judge, the Claude review and
  the implementing session write findings, and replies to them, in one stable, parseable
  shape.
- **Cheapest test:** step 1. The finding parser is built test-first against fixtures
  copied verbatim from merged PRs (#16, #56, #61, #87). If it can't read real reviews, the
  shape is fixed in step 3 before any issue is filed. (#56 already shows one variant: the
  session wrote its replies into a `Response` column of the review table itself.)

## Context
Nits and doubts raised on a PR live only in its comments and body, and are lost once it
merges (#57, #92). Decision 0057-1 settled the shape: one job, on merge, files one
follow-up issue per open nit (`tech-debt`) or doubt (`doubt`), as a sub-issue of the
triggering issue, with a marker so a rerun files nothing twice. Decision 0057-2 settles
which findings count, how the reply table records that one is resolved, and the labels.

It reuses `ci/github/github_client.py` (`create_issue`, `add_sub_issue`,
`list_issue_records`) and `ci/github/graphql_client.py`, and the marker idea of
`github-sync` (`ci/github/README.md`). The parsers are stdlib Python, tested like
`ci/review/claude_review.py`.

## Decisions
- 0057-1: one merge-time job; one follow-up issue per item; `tech-debt` or `doubt`, never
  both; a sub-issue of the triggering issue, in its milestone; a marker per item.
- 0057-2: all three sources plus rubric-judge doubts count, any severity. Finding ids come
  from position (`S<round>.<n>`, `C<n>`, `D<n>`). A `### Replies` table closes a finding
  with `Fixed in`, `Kept:` or `Recorded in`. A finding with `Later:`, or with no reply, is
  open. The step-reviewer gains a `doubt` severity. Follow-ups also get `needs-triage`. An
  unreadable finding or reply is filed, never dropped.

## Qualitative answers
- **General rule:** every finding, from every source, goes through one path: parse, then
  resolve against replies, then plan, then file. The type comes from one rule per source
  (Decision 0057-2). There is no special case per PR or per reviewer.
- **Order independence:** the set of follow-up issues doesn't depend on the order of
  comments or threads in the API response. "Latest reply wins" means by comment
  `created_at`, not list position. A finding id comes from its place inside its own
  review (the reviewer's `#` column, or its bullet or array index), which the reviewer
  fixed when writing it. Planned issues are emitted sorted by marker.
- **Bounded work:** one run per merged PR, linear in its comments, threads and existing
  follow-up markers, read with `per_page=100` pages. Nothing runs per tick, and no sim
  code is touched.
- **Truth/belief:** n/a. This is repository tooling, and nothing reaches a frontend.
- **Pillars:** n/a. It serves the process (`docs/process/workflow.md`, Review and
  Rework), not gameplay.

## Steps

### Step 1: Finding parser over merged reviews
**Needs:** none
**Touches:** `ci/followups/findings.py`, `ci/followups/test_findings.py`, `ci/followups/fixtures/`, `ci/followups/README.md`
**Pattern:** *Pure parser behind a thin shell (functional core, imperative shell):* text
in, a list of `Finding` records out (source, finding id, type, text, link, raw), with no
I/O. It is tested against fixtures copied from real PRs. Alternatives considered: asking
an agent to extract the findings at merge (not deterministic, can't be tested); having
the reviewers write JSON (changes four prompts before we know the tables fail).
**Priority:** P2
**Commit type:** feat

`parse_findings(pr_body, comments, threads)` reads:
- every `### Step review (round <n>)` table, giving one finding per row, with id
  `S<n>.<#>` and type from Severity (`must`/`nit` give a nit, `doubt` gives a doubt);
- the `<!-- claude-review -->` comment's `### Findings` bullets (`C<n>`, nit), skipping
  "None.";
- the JSON between `<!-- rubric-judge -->` markers (`D<n>`, doubt);
- the threads passed in (already reduced from GraphQL to id, `isResolved`, first comment
  body and URL), keeping the unresolved ones (nit).

A row or block it can't read becomes a `Finding` marked unreadable, carrying the raw text.

Scenarios:
- Given the step review comment from PR #61 (fixture, verbatim), when parsed, then it
  yields three nits `S1.1`–`S1.3` with their Where, Finding and Suggested fix text.
- Given a step-review row with Severity `doubt`, then that finding's type is doubt.
- Given a Claude review comment whose Findings are "None.", then it yields no findings.
  Given one with two bullets, then it yields nits `C1` and `C2`.
- Given a PR body whose rubric-judge JSON has two `doubts`, then it yields doubts `D1` and
  `D2`. Given empty markers (`<!-- rubric-judge --><!-- /rubric-judge -->`), then none.
- Given one resolved and one unresolved thread, then only the unresolved one is a finding,
  linked to its URL.
- Given a table row with a missing cell, or rubric-judge markers around invalid JSON,
  then one unreadable finding quoting the raw text, and no exception.
- Given the same comments in reversed order, then the same findings.
- Given PR #16's two step reviews (fixture), then round 1 and round 2 rows get distinct
  ids (`S1.<n>`, `S2.<n>`).
- Given the step review and the PR body from each of #56 and #87 (fixtures), then every
  row parses and none is unreadable, including #56's table, whose last column is
  `Response` rather than `Suggested fix`.
- The Claude review fixture is written from `.github/claude-review-prompt.md`'s
  `review.md` shape, since no merged PR carries a `<!-- claude-review -->` comment yet.

Done when: `ci/followups/test_findings.py` goes red to green.

### Step 2: Reply table and open findings
**Needs:** step 1
**Touches:** `ci/followups/replies.py`, `ci/followups/test_replies.py`, `ci/followups/fixtures/`
**Pattern:** *Pure fold over events:* replies are folded per finding id in `created_at`
order, and the latest response decides the state. Alternatives considered: checkbox edits
(no reason, edits lost); review-thread resolution only (needs every finding as a thread).
Decision 0057-2.
**Priority:** P2
**Commit type:** feat

`open_findings(findings, comments)` reads every `### Replies` table (`| Id | Response |`)
in the comments, and also a `Response` column in a step-review table itself (as on PR
#56), which counts as a reply to that row from the comment's `updated_at`. It returns the findings that are still open:
- `Fixed in <sha>`, `Kept: <reason>` and `Recorded in <where>` close a finding.
- `Later: <reason>`, or no reply at all, leaves it open.
- A step-reviewer row whose suggested fix is "None needed" counts as `Kept`.
- Threads are open by construction; step 1 already dropped the resolved ones.
- An unreadable finding is always open.
- A reply to an unknown id, or a Response that starts with none of the four words,
  becomes an unreadable finding.

Scenarios:
- Given nits `S1.1`, `S1.2` and `S1.3` and replies `Fixed in abc1234`, `Kept: spec 0004
  step 1 says so` and `Later: needs the scheduler`, then only `S1.3` is open.
- Given doubt `D1` replied `Recorded in spec 0004 step 4`, then it is closed. Given `D2`
  with no reply, then it is open.
- Given `S1.2` whose suggested fix is "None needed" and no reply, then it is closed.
- Given two replies to `C1`, `Later:` and then a later `Fixed in`, then `C1` is closed.
  The same two in reversed list order, with the same `created_at`s, give the same result.
- Given a reply to `S9.9`, which no review has, or a Response `Done`, then an unreadable
  finding quoting it.
- Given PR #61's comments (fixture), which have no `### Replies` table, then the two
  "None needed" rows are closed and `S1.1` is open.
- Given PR #56's step review (fixture), whose rows carry `Fixed in 8199093: …` in a
  `Response` column, then those rows are closed.

Ties (owner, on PR #119): replies to one id at the same time are ordered by comment id,
so the later-posted reply is accepted. `reply_ties` reports each tie whose replies disagree,
with the accepted reply and the others; step 5 prints them in its run output. A tie files
no issue on its own.

Done when: `ci/followups/test_replies.py` goes red to green.

### Step 3: Reviewer and reply conventions
**Needs:** steps 1, 2
**Touches:** `.claude/agents/step-reviewer.md`, `.claude/skills/implement-step/SKILL.md`, `ci/followups/test_conventions.py`
**Pattern:** *Executable documentation:* the examples in the agent prompt and the skill
are the parser's fixtures, so a prompt edit that breaks the shape fails a test.
Alternatives considered: a PR-time lint of every review comment (more CI for drift a
fixture test already catches); prose rules only (drift goes unnoticed, which is the
riskiest assumption).
**Priority:** P2
**Commit type:** chore

The step-reviewer's Severity becomes `must`, `nit` or `doubt` (a concern about later work,
or an assumption later work must keep), and its report keeps the `#` column.
`/implement-step` step 7 says to answer every finding (step review, Claude review and
rubric-judge doubts) in one `### Replies` comment, using the ids and the four responses
from Decision 0057-2, and gives an example. Each file has a fenced example that the test
extracts.

Scenarios:
- Given the report example in `step-reviewer.md`, when parsed by `parse_findings`, then
  it yields at least one finding of each type and nothing unreadable.
- Given the `### Replies` example in the implement-step skill, when folded by
  `open_findings` with the reviewer example's findings, then it closes and opens exactly
  the findings the example says it does.

Done when: `ci/followups/test_conventions.py` goes red to green.

### Step 4: Follow-up issue plan
**Needs:** step 2
**Touches:** `ci/followups/plan.py`, `ci/followups/test_plan.py`
**Pattern:** *Idempotent reconciler, planning half:* the desired follow-up issues are
computed from the open findings and diffed against existing markers. Writing is left to
step 5, as `ci/github/sync.py` does. Alternatives considered: create-then-dedupe (races,
and cleanup is needed); one roll-up issue per PR (rejected in Decision 0057-1).
**Priority:** P2
**Commit type:** feat

`plan_follow_ups(pr, open_findings, existing_markers)` returns the issues to create, each
with:
- a title: `Nit: ` or `Doubt: ` and the finding's first sentence, at most 80 characters;
- a body naming the PR, the triggering issue, every other issue the PR closes, the source
  link and the finding text, with the marker
  `<!-- review-followup: pr <P> <nit|doubt> <id or thread id> -->`;
- labels: one type label (`tech-debt` or `doubt`) and `needs-triage`;
- a parent: the triggering issue, or none;
- a milestone: the triggering issue's milestone.

The plan is sorted by marker.

Settled by the owner on PR #124 (unreadable findings, which have no sentence or stable id
of their own):
- An unreadable finding's title is `Nit: A review finding on PR #<P> could not be read`.
- Every planned finding has its own marker. An unreadable finding's item is its id (or its
  source) plus a 10-hex digest of its source, link and raw text. Findings that would still
  share a marker get `-2`, `-3`, … in sorted order, so none is dropped. Markers stay
  deterministic, not random, so a rerun still files nothing twice (Decision 0057-1).

Scenarios:
- Given PR 61 closing #34 (milestone 2) with open nit `S1.1`, then one issue titled
  `Nit: …`, labelled `tech-debt` and `needs-triage`, parent #34, milestone 2, whose body
  holds the marker and links PR #61 and the comment.
- Given an open doubt `D2`, then its issue is labelled `doubt` and `needs-triage`, never
  `tech-debt`.
- Given a PR that closes #34 and #35, then the parent is #34 and the body names #35.
- Given a PR that closes nothing, then no parent and no milestone.
- Given an existing marker for `S1.1` on PR 61, then `S1.1` is not planned again.
- Given an unreadable finding, then a nit whose body says it couldn't be read and quotes
  the raw text.
- Given the same open findings in reversed order, then the same plan.

Done when: `ci/followups/test_plan.py` goes red to green.

### Step 5: The merge-time job
**Needs:** steps 3, 4
**Touches:** `ci/followups/run.py`, `ci/followups/test_run.py`, `ci/github/labels.py`, `ci/github/github_client.py`, `ci/github/graphql_client.py`, `ci/github/fake_client.py`, `ci/github/README.md`, `.github/workflows/review-followups.yml`, `ci/followups/README.md`
**Pattern:** *Event-driven batch job over the functional core:* a `pull_request: closed`
workflow guarded by `merged == true` reads the PR, runs steps 1, 2 and 4, and files the
plan through the REST client. It is tested end to end against `fake_client.py`.
Alternatives considered: a nightly sweep of merged PRs (late, and it must remember what it
saw); a step inside `/implement-step` (misses human PRs and merges done outside a
session). Decision 0057-1.
**Priority:** P2
**Commit type:** feat

`labels.FIXED` gains `tech-debt` ("A nit left open at merge (review follow-up)") and
`doubt` ("A concern for later work, raised in review (review follow-up)"), so
`github-sync` creates them. The workflow has `issues: write` and `pull-requests: read`.
`run.py` does the following:
1. Reads the PR body, its issue comments, and its review threads and closing issues
   (GraphQL).
2. Reads the existing follow-up markers from issues labelled `tech-debt` or `doubt`.
3. Creates each planned issue, adds it as a sub-issue of the triggering issue, and sets
   the milestone.
4. Writes one line per created issue to the job summary.

`--dry-run --pr <P>` prints the plan and writes nothing.

Scenarios:
- Given a merged PR in the fake client with one open nit, one closed nit and one open
  doubt, when the job runs, then exactly two issues exist, each a sub-issue of the
  triggering issue in its milestone, with the labels of step 4.
- Given the same PR, when the job runs a second time, then no new issue is created.
- Given a PR closed without merging, then the workflow's guard skips the job (asserted on
  the workflow file's `if:`).
- Given `labels.FIXED`, then it holds `tech-debt` and `doubt`, and a sync against the fake
  client creates both.
- Given `--dry-run`, then the plan is printed and the fake client records no writes.

Showcase scenario: `python3 ci/followups/run.py --dry-run --pr 61` against the live repo
prints one `Nit:` follow-up for `S1.1` (the untested `gather` order) under #34. The two
"None needed" rows are not filed. The output is pasted in the PR as the slice's showcase.

Done when: `ci/followups/test_run.py` goes red to green, and the showcase output is in
the PR.

## Built
- Step 1: finding parser over merged reviews (`ci/followups/findings.py`).
- Step 2: reply table and open findings (`ci/followups/replies.py`).
- Step 3: reviewer and reply conventions (`.claude/agents/step-reviewer.md`, `/implement-step` step 7, `ci/followups/test_conventions.py`).
- Step 4: follow-up issue plan (`ci/followups/plan.py`).
- Step 5: the merge-time job (`ci/followups/run.py`, `.github/workflows/review-followups.yml`).
