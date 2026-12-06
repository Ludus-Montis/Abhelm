# Decision 0009-5: Local checks: pre-commit and an agent Stop hook

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #9
- **Authorised by:** owner (@SSidey), follow-up to the infrastructure planning interview
- **Supersedes:** none

## Decision
`.pre-commit-config.yaml` runs on commit: fmt, clippy, typos, taplo, ruff, and the hook unittests when `.claude/hooks/` changes. On commit-msg, it runs a Conventional Commit and branch-name check. The cloud environment's setup script installs it. A Claude Code `Stop` hook runs `cargo fmt --check` and clippy on crates with changed `.rs` files, and blocks the agent from stopping while either fails.

## Rationale
Fast feedback before CI, for the owner and agents alike, with the same checks as CI. The Stop hook means an agent never hands over red lint.

## Alternatives

| Option | Reason rejected |
|---|---|
| CI only | Slow feedback; red PRs |
| Claude hooks only | The owner's own commits go unchecked |

## Consequences
Spec 0003 step 1 adds the config. `.claude/hooks/stop_lint.py` lands with this Decision and does nothing until the workspace exists.
