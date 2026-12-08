# ci/security: the daily advisory check

`cargo deny check` in CI (`ci.yml`) fails a PR on any RustSec advisory, but it only runs
when a PR is opened or `main` is pushed. An advisory published while nothing is open would
go unseen until the next PR fails for a reason it didn't cause. This check closes that gap.

| When | What | Result |
|---|---|---|
| Daily at 06:41 UTC on `main`, or by hand | `cargo deny check advisories` | One open issue labelled `security`, created or edited with each advisory, its crate and its fix; closed once `main` is clear. The run fails while advisories stand, so the owner is told |
| A PR that changes `security.yml` or `ci/security/` | The same check | The run summary only; no issue is touched |

The workflow: `.github/workflows/security.yml`. The issue body: `advisory_report.py` reads
the JSON lines `cargo deny --format json check advisories` writes. A run where cargo-deny
didn't finish (no summary line, e.g. the advisory database couldn't be fetched) fails
rather than reading as clean, and leaves the issue alone.

The fix is usually `cargo update -p <crate>` in its own `fix/` PR. Dependabot's own
security alerts and updates are repository settings, on or off by the owner.

Tests: `python3 -m unittest discover -s ci/security -p "test_*.py"`.
