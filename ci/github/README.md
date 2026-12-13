# ci/github: GitHub sync, Project status, PR filing, milestones and Priority sync

Stdlib Python, ported from Breach's `ci/github/` (spec 0003 step 5, Decision 0002-7). Tests:
`python3 -m unittest discover -s ci/github -p "test_*.py"` (CI runs them on a PR that
changes this folder).

## github-sync (`sync.py`)
Run by `.github/workflows/github-sync.yml` on a push to `main` that changes `specs/` or the
sync, or by hand. An idempotent reconciler: it creates only what is missing, so a second
run changes nothing, and it never renames or deletes.

| Desired state | Comes from |
|---|---|
| The fixed labels: type, area, horizon, `needs-triage`, `question`, `raise-when:*`, `priority:p0`–`p3`, `handoff`, `cascade`, `tech-debt`, `doubt` | `labels.FIXED`; a new label is a line there |
| A `raise-when:spec-NNNN` label and a milestone `Spec NNNN: <title>` per spec | each `specs/NNNN-*.md` |
| A step issue per `### Step <id>` heading, a sub-issue of the spec's own issue, in the milestone, labelled `implementation` | the spec's front matter `issue:` (else its number) |
| A step issue whose heading is gone: closed as not planned, with a comment naming the spec's steps now | |

A step issue is known by its sync marker, `<!-- github-sync: step NNNN-<id> -->`, in its
body; the sync closes only issues carrying one. A step heading is a contract: renaming it
closes its issue and opens another. Writes are paced a second apart (GitHub's secondary
rate limit).

## project-status (`project_status.py`)
Run by `.github/workflows/project-status.yml` when a PR is opened, reopened, marked ready,
turned back into a draft, or gains or loses `handoff`. It sets the PR's Status on the
owner's Project, and the same Status on each issue the PR closes: a draft labelled
`handoff` is Next, another draft In progress, a ready PR In review. Merged or closed is
left to the Project's built-in workflows (Done). Option names ignore case.

## cascade-status (`cascade_status.py`)
Run by `.github/workflows/cascade-status.yml` when an issue labelled `cascade` (a cascade
record) is opened, edited, reopened or labelled. It sets the record's Status from the first
word of its `**State:**` line: `running` is In progress, `paused` or `blocked` is Next,
`done` is Done. Any other State leaves the Status as it is. It uses the same App as
project-status.

**The owner's setup:** a GitHub App with Projects read and write on the owner's account,
installed there; repo variables `PROJECT_APP_ID`, `PROJECT_OWNER`, `PROJECT_NUMBER` and the
secret `PROJECT_APP_PRIVATE_KEY`. Until they are set, the job prints a notice and passes.

## cascade-report (`cascade_report.py`)
Run by `.github/workflows/cascade-report.yml` when a PR is closed (spec 0410 step 2, Decision
0410-1). For each step issue the PR closes (`Closes #N`, the issue carrying a sync marker) and
each open `cascade` record that step issue blocks, it comments `Step <id>: merged — <PR>` or
`Step <id>: closed unmerged — <PR>`. A PR closing no step issue, or a step issue blocking no
open record, posts nothing; a rerun posts nothing twice. It uses the workflow's own token.

## pr-filing (`pr_filing.py`)
Run by `.github/workflows/pr-filing.yml` when a PR is opened, edited, reopened, pushed to or
marked ready (Decision 0071-1). It files the PR: the type, `area:*`, `horizon:*` and
`priority:*` labels and the milestone of each issue it closes; with no inherited type, a
type from the Conventional Commit title (`feat` → `enhancement`, `fix` → `bug`, `docs` →
`design`, others → `chore`); and the `area:*` of each changed path (`AREA_FROM_PATH`; a path
matching none is `area:infra`, a root `*.md` is `area:docs`). It only adds: no label is
removed and a milestone someone set stays. It fails when there is no type, when the closing
issues are in two milestones and the PR has none, or when its token can't write (a fork's;
Dependabot's labels come from `.github/dependabot.yml` so it writes nothing). The owner makes
`filing` a required check.

## review-followups (`ci/followups/run.py`)
Run by `.github/workflows/review-followups.yml` when a PR merges (spec 0057 step 5, Decision
0057-1). It files each review finding still open as a follow-up issue labelled `tech-debt`
or `doubt` and `needs-triage`, a sub-issue of the PR's triggering issue in its milestone,
known by `<!-- review-followup: pr <P> <nit|doubt> <item> -->`. It uses `github_client`
(the PR, its comments, `issues_labelled`, `create_issue`, `add_sub_issue`) and
`graphql_client` (`pull_request_review`). See `ci/followups/README.md`.

## milestones (`milestones.py`)
Run by `.github/workflows/milestones.yml` when an issue closes, reopens, or joins or leaves a
milestone, when a milestone closes, and by hand (Decision 0076-1). A `Spec NNNN: ...`
milestone closes when it holds issues and none is open, and reopens when one is. A milestone
the owner closed early stays closed, and a run by hand never reopens one. When a spec's
milestone closes and the spec has a `**Showcase scenario:**`, one issue labelled `playtest`
opens with the scenario, the `cargo run -p abhelm-headless -- <scenario>` lines and the
prompts, known by `<!-- playtest: spec NNNN -->`. Other milestones (a release's) are left
alone; `release.yml` cuts a release only from a version-titled milestone (Decision 0076-2).

## priority-sync (`priority_sync.py`)
Run by `.github/workflows/priority-sync.yml` daily and by hand (spec 0003 step 11,
Decision 0002-20). The Project is the source of truth for Priority: an idempotent
reconciler makes each issue's `priority:pN` label match its Project Priority (`P0`–`P3`),
and rewrites the `**Priority:**` line of each step whose issue carries the sync marker. An
issue with no Priority, or not on the Project, is left alone.

Spec changes go on the branch `chore/priority-sync` as a data-only PR. Its check
(`priority_sync.py check <pr>`) fails unless every changed line is a `**Priority:**` line
in `specs/`; only then does the workflow merge it. A failing PR stays open for the owner.

**The owner's setup:** the same App and variables as project-status, plus a single-select
`Priority` field with options `P0`–`P3` on the Project. If `main`'s branch protection
requires reviews or checks, `github-actions` needs to bypass them for this PR to merge.
