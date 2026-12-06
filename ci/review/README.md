# ci/review: Claude review in CI

Spec 0003 step 10, Decision 0002-16: an independent review next to the in-session
`step-reviewer` and `rubric-judge`. Not a required check.

| When | What | Result |
|---|---|---|
| A PR is marked ready | Claude reviews it read-only against `.github/claude-review-prompt.md`, read from the base commit | One sticky comment, `<!-- claude-review -->`, and one verdict label: `ai-review:approve` or `ai-review:changes` |
| `@claude` in an issue, a PR comment or a review comment | `claude-code-action` in tag mode | Its answer on that thread |

Claude only writes `review.md`; `claude_review.py comment` turns its last `Verdict:` line
into the label (removing the other) and the comment body, so a rerun edits the same comment
and a PR never carries both labels. A review without a verdict line fails the job.
`claude_review.py gate` skips both jobs with a notice when neither `CLAUDE_CODE_OAUTH_TOKEN`
nor `ANTHROPIC_API_KEY` is set (owner set-up, issue #7). A fork's PR gets no secrets, so
it is skipped too.

It runs once per ready transition: to review new commits, set the PR back to draft and
mark it ready again.

Tests: `python3 -m unittest discover -s ci/review -p "test_*.py"`.
