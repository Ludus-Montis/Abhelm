# Decision 0009-4: Docs, hygiene, property tests and mutation testing

- **Status:** accepted
- **Date:** 2026-12-06
- **Issue:** #9
- **Authorised by:** owner (@SSidey), follow-up to the infrastructure planning interview
- **Supersedes:** none

## Decision
CI also runs: `cargo test --doc`; `RUSTDOCFLAGS=-D warnings cargo doc --no-deps` (broken intra-doc links); `cargo machete` (unused dependencies); `typos` (spelling, code and docs); `taplo fmt --check` (TOML); `--locked` on every cargo call; `ruff` and the unittests for Python under `.claude/hooks/` and `ci/`; and `actionlint` for workflows. The release profile keeps `overflow-checks = true`. Rules are tested with `proptest` properties alongside example tests. Mutation testing (`cargo-mutants` on changed sim code) runs nightly and on a `mutants` label, as an advisory PR comment.

## Rationale
Mutation testing is the mechanical answer to the kit's warning about tests that execute code without asserting anything. Property tests suit rules (decay curves, wound resolution) better than single examples. The rest is cheap hygiene.

## Alternatives

| Option | Reason rejected |
|---|---|
| Mutation testing on every PR | Too slow; advisory and nightly is enough |
| Fuzzing now | Later, for the content loaders |

## Consequences
Spec 0003 step 1 (CI jobs and config) and a new step 13 (mutation testing).
