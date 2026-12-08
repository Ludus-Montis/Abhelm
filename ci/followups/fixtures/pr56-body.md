## Summary
Adds the Claude review in CI (Decision 0002-16): when a PR is marked ready, Claude reviews it read-only and the workflow leaves one sticky comment and one verdict label (`ai-review:approve` or `ai-review:changes`). `@claude` on issues and PRs answers the mention. Without the owner's secret both jobs pass with a notice.

Stacked on #55 (step 4); retarget to `main` once #55 merges.

## Spec
[Spec 0003, Step 10: Claude review in CI](https://github.com/Ludus-Montis/abhelm/blob/chore/claude-review-in-ci/specs/0003-infrastructure.md#step-10-claude-review-in-ci)

## Architecture
- **Pattern:** Adapter around `anthropics/claude-code-action`, split into a non-deterministic half and a deterministic one. Claude only reads and writes `review.md`, against `.github/claude-review-prompt.md` (which points at `docs/process/quality-gates.md` and the rubric-judge criteria). A small pure script (`ci/review/claude_review.py`) turns the review's last `Verdict:` line into exactly one label and the sticky comment body, and the workflow makes the GitHub writes by marker (the same sticky-comment pattern as `mutants`). The prompt is read from the PR's base commit, so a PR can't rewrite its own reviewer.
- **Why:** the spec's record (one comment, one label) must hold whatever the model writes. Keeping GitHub writes out of Claude's hands makes that record testable, lets a rerun edit rather than add, and keeps Claude's token read-only for the review job. The no-secret gate is a script step too, so "passes with a notice" is tested rather than trusted.
- **Alternatives considered:** in-session review only (Decision 0002-16 wants both); letting Claude post the comment and label itself (no guarantee of a single comment or a single label, and it needs write tools); a JSON verdict parsed from the action's execution file (ties us to the action's internal output format).

## Tests
`python3 -m unittest discover -s ci/review -p "test_*.py"` (12 tests; CI runs it in `ci / tooling`).
- *Given a ready PR, when the workflow runs, then a single review comment and one verdict label are present:* `ReadyPrTest` (`test_the_comment_is_sticky_so_a_rerun_edits_the_one_comment`, `test_one_verdict_label_is_added_and_the_other_removed`, `test_the_workflow_upserts_by_marker_and_swaps_the_label`, `test_a_missing_review_file_fails_the_step`) and `VerdictTest` (approve, changes, last verdict wins, no verdict is an error); `test_an_overlong_review_is_cut_to_fit_one_comment` (review round 1, red: `AttributeError: ... no attribute 'COMMENT_LIMIT'`).
- *Given no secret, then the job passes with a notice:* `NoSecretTest` (`test_without_a_secret_the_gate_passes_with_a_notice`, `test_with_either_secret_the_review_runs`, `test_every_claude_step_waits_on_the_gate`).
- Red: `ModuleNotFoundError: No module named 'claude_review'` (the workflow tests then failed with `FileNotFoundError` on `claude-review.yml`). Green: `Ran 12 tests … OK`.
- Not run locally: `actionlint` (not installable in this session); CI's `tooling` job runs it.

Touched outside the step: `ci/review/` (the tested script, its tests and README), `ci/github/labels.py` (the two verdict labels, so `github-sync` creates them with a colour and description), `docs/reference/glossary.md` (Verdict label), `docs/process/quality-gates.md`, `specs/0003-infrastructure.md` (Built line).

### Documentation
- README: `ci/review/README.md` (new): when it runs, what it leaves, the gate.
- Docs: `docs/process/quality-gates.md` "Judgement (AI review)" describes the live workflow; glossary adds **Verdict label**; spec 0003 `## Built` gains the step 10 line.
- Decisions: N/A: implements Decision 0002-16 as written. Secret names: `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_API_KEY` (either works); if issue #7's secret has another name, say so and I'll match it.

## Rubric verdict
<!-- rubric-judge -->
```json
{
 "pr": 56,
 "verdict": "pass",
 "criteria": {
  "architecture-pattern": {
   "result": "pass",
   "note": "Adapter split (Claude writes review.md; a pure script decides label and comment; the workflow posts by marker) fits the one-comment, one-label record; reuses the mutants sticky-comment pattern."
  },
  "general-over-special": {
   "result": "n/a",
   "note": "CI tooling only; no sim branches."
  },
  "order-independent": {
   "result": "n/a",
   "note": "No sim code; 'last verdict wins' is documented, tested text order."
  },
  "bounded-work": {
   "result": "n/a",
   "note": "No per-tick loops. The sticky-comment lookup reads the first 100 comments; a PR with more could get a duplicate (minor)."
  },
  "truth-belief": {
   "result": "n/a",
   "note": "No frontend or api code."
  },
  "decisions-honoured": {
   "result": "pass",
   "note": "Implements Decision 0002-16; prompt read from the base commit; Claude's review tools are read-only."
  }
 },
 "doubts": [
  "The mention job has contents: write and id-token: write (the action's usual tag mode, which checks the commenter's write access); the owner may want to confirm that scope."
 ]
}
```
<!-- /rubric-judge -->

Closes #30

https://claude.ai/code/session_011AyPi35WnzYKGk9X5Rn4Ct

---
_Generated by [Claude Code](https://claude.ai/code)_
