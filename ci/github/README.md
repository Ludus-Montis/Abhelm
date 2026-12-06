# ci/github: GitHub sync, Project status and Priority sync

Stdlib Python, ported from Breach's `ci/github/` (spec 0003 step 5, Decision 0002-7). Tests:
`python3 -m unittest discover -s ci/github -p "test_*.py"` (CI runs them on a PR that
changes this folder).

## github-sync (`sync.py`)
Run by `.github/workflows/github-sync.yml` on a push to `main` that changes `specs/` or the
sync, or by hand. An idempotent reconciler: it creates only what is missing, so a second
run changes nothing, and it never renames or deletes.

| Desired state | Comes from |
|---|---|
| The fixed labels: type, area, horizon, `needs-triage`, `question`, `raise-when:*`, `priority:p0`–`p3`, `handoff`, `cascade` | `labels.FIXED`; a new label is a line there |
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

**The owner's setup:** a GitHub App with Projects read and write on the owner's account,
installed there; repo variables `PROJECT_APP_ID`, `PROJECT_OWNER`, `PROJECT_NUMBER` and the
secret `PROJECT_APP_PRIVATE_KEY`. Until they are set, the job prints a notice and passes.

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
