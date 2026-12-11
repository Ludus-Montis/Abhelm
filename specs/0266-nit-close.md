---
spec_type: hybrid
issue: 266
status: draft
---

# Spec 0266: Agents close owner-confirmed nit follow-ups

After a triage, the owner closes each confirmed nit follow-up issue by hand (19 on
2026-12-10). This spec gives agents one narrow, checked way to close them: a script that
closes only nit follow-up issues the merge-time job filed, as `not planned`, with the triage
session's link as the record of the owner's confirmation (Decision 0266-1).

## Pre-mortem
- **Regret in a month:** an agent closed a real issue (a doubt, a bug, a nit the owner never
  saw), and nobody noticed because closed issues drop out of view.
- **Riskiest assumption:** that a `tech-debt` label and a nit follow-up marker mean the
  merge-time job filed the issue. Any agent can write the marker or add the label.
- **Cheapest test:** step 1's tests: the script refuses an issue with the marker that
  `github-actions[bot]` did not author, and one whose `tech-debt` label someone else added.

## Context
- Issue #266, from the `/triage` session of 2026-12-10 after PR #264 (the fix for #222).
- Decision 0057-1 (follow-up issues, the follow-up marker), `ci/followups/plan.py`
  (`MARKER`, `TYPE_LABELS`), `ci/followups/run.py` (the merge-time job, which files as
  `github-actions[bot]` with the workflow's `GITHUB_TOKEN`).
- `.claude/hooks/guard_gh_api.py` blocks `state=closed`; its known limit is that a script
  running gh is not seen. The script is that one reviewed path; the hook is not loosened.
- `docs/process/workflow.md` ("Human-only"), `CLAUDE.md` (Non-negotiables),
  `.claude/skills/triage/SKILL.md` steps 3–6.

## Decisions
- [0266-1](../docs/decisions/0266-1-agents-close-confirmed-nits.md): agents close
  owner-confirmed nit follow-ups through `ci/followups/close_nits.py`; the owner closes every
  other issue (supersedes Decision 0002-4).

Qualitative checks (process tooling, no sim code): eligibility is one rule over every issue
(no list of numbers or special cases). Order doesn't matter: each issue is checked and closed
on its own, so the order of the numbers given changes nothing, and a rerun skips issues
already closed. Work is bounded by the numbers given: a few reads and two writes per issue.
No truth/belief surface is involved. Process tooling, so no behaviours block or showcase
scenario.

## Steps

### Step 1: The nit close script
**Needs:** none
**Touches:** `ci/followups/close_nits.py`, `ci/followups/test_close_nits.py`, `ci/followups/README.md`
**Pattern:** Guard clauses over a specification predicate (`eligible(issue, events)` returns
the first rule an issue fails, or none), then a command per eligible issue through a thin
client that shells out to the GitHub CLI (a session has no `GITHUB_TOKEN`; tests inject a
fake, as `ci/github/fake_client.py` does). Why: the rule is one pure, testable
function over fixture JSON, and the writes stay thin. Alternatives: checks in the hook
(network in a hook, a special case there); a workflow on an owner label (as many clicks as
closing).
**Priority:** P3
**Commit type:** feat

Usage: `python3 ci/followups/close_nits.py --session <link> [--dry-run] N [N …]`.

Scenarios:
- Given an open issue authored by `github-actions[bot]`, with a `nit` follow-up marker,
  labelled `tech-debt` by `github-actions[bot]`, with no milestone and no other labels than
  `tech-debt`, `needs-triage`, `area:*`, `horizon:*`, `priority:*` and `raise-when:*`, when
  the script runs with a session link, then it comments `Closed as not planned: a nit the
  owner confirmed in /triage: <link>` and sets `state=closed`, `state_reason=not_planned`.
- Given an issue with the nit marker that another user authored, then it is refused
  (`not filed by the merge-time job`) and nothing is written to it.
- Given an issue whose `tech-debt` label was added by anyone but `github-actions[bot]`
  (its issue events), then it is refused.
- Given an issue with a `doubt` marker, no marker, a `doubt`, `bug`, `question`, `design`
  or `implementation` label, or a milestone, then it is refused, naming the rule it fails.
- Given an issue already closed, then it is skipped and reported as such (a rerun is safe).
- Given no `--session`, or one that is not a `https://claude.ai/code/session_…` link, then
  the script writes nothing and exits non-zero.
- Given `--dry-run`, then it prints each issue's verdict and writes nothing.
- Given several numbers with some refused, then the eligible ones still close, each refusal
  is printed, and the exit code is non-zero.

Done when: `ci/followups/test_close_nits.py` goes red to green, and
`ci/followups/README.md` describes the script.

### Step 2: The rules name the nit close
**Needs:** step 1
**Touches:** `CLAUDE.md`, `docs/process/workflow.md`, `.claude/skills/triage/SKILL.md`, `.claude/hooks/guard_gh_api.py`, `.claude/hooks/test_guard_gh_api.py`
**Pattern:** Single source of truth with pointers: Decision 0266-1 holds the rule; the
other texts state the exception in a line and point to it. The hook's refusal names the
allowed path (an actionable error). Why: one place to change the rule. Alternatives:
copying the eligibility rule into each text (drifts).
**Priority:** P3
**Commit type:** chore

Scenarios:
- Given `CLAUDE.md` and workflow "Human-only", then each says the owner closes issues
  directly except owner-confirmed nit follow-ups, closed through `close_nits.py`
  (Decision 0266-1).
- Given a triage with nit follow-ups routed to close, when the owner confirms the table,
  then step 4 asks with an `AskUserQuestion` multi-select of those nits, and step 5 runs
  `close_nits.py --session <this session's link>` on the ones picked; step 6 lists only
  the other closes for the owner.
- Given an agent's `gh api` that closes an issue, when the hook blocks it, then the
  message names `ci/followups/close_nits.py` for owner-confirmed nits.

Done when: `.claude/hooks/test_guard_gh_api.py` has a red-to-green test for the refusal
message, and the three texts say the above.

## Built
