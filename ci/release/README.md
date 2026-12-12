# ci/release

`version.py` computes the next version from the Conventional Commits since the last `v*` tag,
using git-cliff's `[bump]` rules in `cliff.toml` (Decision 0344-4).

- `python ci/release/version.py` prints the next version (the workspace version when no tag exists).
- `python ci/release/version.py dev <short-sha>` prints a build's version: `0.3.0-dev+abc1234`.
- `python ci/release/version.py release <short-sha>` prints `0.3.0`.

`release.yml` calls it when dispatched with no version, then writes that version into the
changelog heading and the workspace version in `Cargo.toml` and `Cargo.lock`.

Test: `python -m unittest discover -s ci/release -p 'test_*.py'` (needs `git-cliff`).

`release.yml` rewrites the first `version =` line of `Cargo.toml` (the `[workspace.package]`
one); `workspace_version()` reads the same line, and a test keeps them in step.
