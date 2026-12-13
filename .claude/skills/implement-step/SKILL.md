---
name: implement-step
description: "Build one Abhelm spec step end to end: a Conventional Branch from main, test-first red to green, fast local checks, a PR from the template with its Architecture and Documentation sections, step-reviewer and rubric-judge, PR activity subscription, then stop and name the next command. Use when asked to implement, build or do a spec step or step issue ('implement step 2 of spec 3', 'do #14', 'build the next step'), when started by a cascade as `/implement-step #N`, or when invoked as /implement-step."
argument-hint: "#<step issue> | spec <NNNN> step <id>"
---

# Implementing one spec step

The rules behind this are `docs/process/workflow.md` and `docs/process/quality-gates.md`.
One step per session, one PR per step. **Never merge.**

## 0. Find the step
- From `#N`: read the issue (`gh api repos/Ludus-Montis/abhelm/issues/N --jq '.title,.body'`).
  Its body names the spec and step.
- From `spec NNNN step <id>`: open `specs/NNNN-*.md`, read only that step's section, plus
  the spec's Pre-mortem and Context.
- Read the Decisions the step cites (`docs/decisions/INDEX.md`, then the files). Check open
  `question` issues whose **Raise when** matches this work.
- Check **Needs**: every step it needs is merged, or exactly one is unmerged and you branch
  from that one, at any stacking depth. With two or more unmerged needs, stop and say what
  it waits for. A stacked branch is updated only by merging its base in: never rebase or
  force-push it (Decision 0221-3).
- If the spec is silent or ambiguous on something the step needs, ask the owner (a cascade step posts the
  blocked report from step 7.3 and ends). Record the
  answer in the spec (or a Decision draft) in this PR.

## 1. Branch
```bash
git fetch origin main && git checkout -b <feature|fix|chore>/<kebab-description> origin/main
```
The prefix follows the step's `**Commit type:**` (`feat` → `feature/`, `fix` → `fix/`,
anything else → `chore/`). Never commit on `main` or on an assigned `claude/…` branch.

## 2. Test first
**Names first:** for every new type, module, field, function or content key, look the
concept up in `docs/reference/glossary.md` and use its term and form. Add a missing term
(or confirm a *proposed* form) in the glossary in this PR.

For each Given/When/Then scenario in the step:
1. Write the test. Run only it: `cargo test -p <crate> <test_name>`.
2. **See it fail for the right reason** (missing behaviour, not a typo or setup error).
   Keep the one-line failure for the PR.
3. Implement the minimum to pass. Run it again: green.
4. Refactor with the test as a net. Follow `docs/process/sim-rules.md` for sim crates.

A `policy` step (docs or process only) has no tests. In a `hybrid` step, the tooling half
is test-first.

Stay inside the step's **Touches**. If you must change a path outside it, note it for the
PR ("Touched outside the step: …"). If the step proves too large (about 15 files or 400
lines, not counting tests and docs), split it as `specs/README.md` says and build only the
first part.

## 3. Commit as you go
Conventional Commits, with the type matching the diff. End each message with the session's
attribution lines.

## 4. Fast checks (local)
`cargo fmt --check`, `cargo clippy -p <crate> --all-targets -- -D warnings`, and the tests
you wrote (a rule gets `proptest` properties too). `pre-commit` runs the rest of the fast
checks on commit (typos, taplo, ruff, commit message). The Stop hook won't let you finish
with fmt or clippy red. Nothing else: the full suite, coverage, golden runs and digests run in CI (the
hook blocks them here).

## 5. Documentation
Classify the change (`docs/process/documentation.md`) and update the README section,
`docs/` page or reference it needs. Never hand-edit `CHANGELOG.md`; it is generated. If the
spec's `## Built` section exists, add this step's line.

## 6. Open the PR
```bash
git push -u origin <branch>
```
Write the body from `.github/pull_request_template.md` to a scratch file. Fill in:
- **Summary**, and **Spec** with a link to the step
- **Architecture:** the pattern adopted (as the step's `**Pattern:**` line, refined by what
  you built), why it fits, and the alternatives considered
- **Tests:** each scenario's test, with its red line and its green result
- **Documentation:** each line filled, or N/A with a reason
- `Closes #<step issue>`, plus `Closes #N` for each question it settles (never close one
  yourself)

Open it with:
`gh api repos/Ludus-Montis/abhelm/pulls -f title='<type>(<scope>): <summary>' -f head=<branch> -f base=main -F draft=true -F body=@<file>`.
The title is a Conventional Commit: it becomes the squash commit and the changelog line.

## 7. Review
1. Start the `step-reviewer` agent with the PR number, the step issue (or spec and step)
   and `round: 1`. Post its report as one PR comment. On `changes-needed`, fix it (test
   first), push, answer the findings (below), and re-run with the next round. At most 3
   rounds; if round 3 still says `changes-needed`, stop and ask the owner.
2. Once approved, start the `rubric-judge` agent with the PR number. Put its JSON in the
   PR body between `<!-- rubric-judge -->` and `<!-- /rubric-judge -->`
   (`gh api -X PATCH .../pulls/<n> -F body=@<file>`). On `fail`, fix it and re-judge once.
   On `warn`, list the doubts for the owner.
3. **Started with `(cascade #C)`?** First, in this same turn and before marking ready,
   comment on the record (issue #C):
   `Step <id>: ready — <PR link> — touched outside: <paths or none> — Deviation: <none or what changed>`.
   The deviation is anything the later steps must know (a changed interface, a split, an
   owner decision made in this session). If the step is blocked or failed before it has a
   ready PR, post `Step <id>: blocked | failed — <PR link or none> — Deviation: <what>` and
   end; the session ending is the event the coordinator reconciles on. Send no
   `send_message` or `fire_trigger`, and do not wait for the coordinator.
   Then mark it ready: `gh api -X POST repos/Ludus-Montis/abhelm/pulls/<n>/ccr/ready_for_review`.
4. Subscribe to the PR's activity (`subscribe_pr_activity`), or turn on the app's Auto-fix
   where that exists. When woken by a CI failure, read only the failing part of the log,
   run that one test, and push a fix to the same branch. Answer review comments by
   routing them by kind (`docs/process/workflow.md`, "Rework").
5. **Once CI is green and every finding has a reply, unsubscribe**
   (`unsubscribe_pr_activity`) and stop. Every wake re-reads the whole context to answer
   "nothing to do", so don't stay subscribed for the bots, the showcase or the merge. If
   review comments need rework later, the owner starts a session on the PR. Schedule no
   fallback or backup check-in (`send_later`).

### Answering findings
Every finding gets a reply: step-review rows, Claude review findings and rubric-judge
doubts, of any severity (Decision 0222-1). Any finding left without a closing reply when the
PR merges becomes a follow-up issue (`ci/followups/`), so reply to all of them. Post the
replies as one PR comment headed `### Replies`, a two-column table `| Id | Response |`;
post a new one for each later round. The ids come from position:
`S<round>.<#>` for a step-review row, `C<n>` for the n-th Claude review bullet, `D<n>` for
the n-th rubric-judge doubt. A round-2 finding is `S2.<#>`, even when it repeats a
round-1 one. A Response starts with one of four words:
- `Fixed in <sha>`: closed. A bare `Fixed: <what>` also closes it (Decision 0222-1), but
  give the sha when there is one.
- `Kept: <reason>`: closed; a decision, not debt (including "kept as the spec says").
- `Recorded in <spec step or Decision>`: closed; a doubt answered where later work reads it.
- `Later: <reason>`: open; it becomes a follow-up issue at merge.

A row whose Suggested fix is "None needed" is already closed. The latest reply to an id
wins. For the round-1 example in `.claude/agents/step-reviewer.md`:

```markdown
### Replies
| Id | Response |
|---|---|
| S1.1 | Fixed in 1a2b3c4: `test_second_scenario` asserts its Then. |
| S1.2 | Kept: the step adds no module, only a test. |
| S1.3 | Recorded in spec 0057 step 5 (threads are read at merge). |
| S1.4 | Later: no title holds multi-byte text yet. |
```

Here S1.1, S1.2 and S1.3 are closed, and S1.4 stays open.
`ci/followups/test_conventions.py` parses both examples, so keep them in this shape.

## 8. Stop
Don't poll CI and don't merge. Tell the owner the PR link and what landed in two lines,
then **end with the next command**: the next ready step (`/implement-step #M`), or "next
is a design round on <subject>".
