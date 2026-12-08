<!-- claude-review -->
## Claude review

Adds the finding parser for spec 0057 step 1; two small gaps.

| Criterion | Result | Note |
|---|---|---|
| scope | pass | Only `ci/followups/` |
| tests | warn | One edge case untested |

### Findings
- `ci/followups/findings.py:40`: a cell holding an escaped pipe is split in two; unescape `\|` before splitting.
- `ci/followups/README.md:12`: the run command names the wrong directory; use `ci/followups`.

Verdict: approve
