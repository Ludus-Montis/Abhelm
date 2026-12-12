# ci/binaries: the binary store

Spec 0075, Decision 0075-1. Jobs that run a built binary (showcase capture, later playtest
capture and benches) fetch `abhelm-headless` and `abhelm-glyph` from the `binary-store`
pre-release instead of rebuilding them. Each zip is named by its **store key**.

| File | What |
|---|---|
| `store_key.sh <commit> <profile> <target>` | The store key: `<inputs>-<toolchain>-<profile>-<target>`, where `<inputs>` hashes the git ids, at the commit, of every **build input** (`store_key.sh --inputs` lists them). The toolchain is the head's pin. |
| `check_build_inputs.py` | Fails if a tracked workflow, script or config outside the build inputs sets a build flag (`RUSTFLAGS`, `CARGO_PROFILE_*`, `CARGO_BUILD_*`, `--features`, `target-cpu`, `RUSTUP_TOOLCHAIN`). Comments, prose (`.md`), this folder and `.claude/` are not scanned. Runs in CI's `tooling` job. |
| `store.sh fetch <commit> release <target> <dir>` | Unzips the key's binaries into `<dir>`. On a miss it builds them from the commit's own tree (a worktree) with the head's toolchain pin, the one the key names, and uploads them when the run may write: a push to `main`, a same-repository PR, a release or a dispatch, never a fork's PR or a run outside GitHub Actions. An upload is labelled where it was first built (`main <sha>`, `pr <n> <sha>`, ...), for the prune. `<target>` is the host's, or a known cross target built on Linux with `--target` and its linker: `x86_64-pc-windows-gnu` (mingw-w64), stored as `.exe` files (spec 0344 step 2). |
| `.github/workflows/binary-store.yml` | Fills `main`'s key (`main <sha>`) on a push that changes a build input, and any commits given to a manual dispatch. |
| `prune.py [--dry-run]`, `.github/workflows/binary-store-prune.yml` | The daily prune: keeps every release's key forever (and any labelled `release`), the keys of the last 20 distinct input trees on `main`'s first-parent history, and other keys (a PR's, a dispatch's) for 14 days; then deletes the oldest keys not kept forever while the store is past 1 GB. `--dry-run` (the workflow's `dry_run` input) lists what would go. |

Content, scenarios and schemas are read at run time, so a PR that changes only them reuses
`main`'s binary. Adding a top-level crate folder means adding it to `BUILD_INPUTS` in
`store_key.sh` and to `ALLOWED_PREFIXES` in `check_build_inputs.py`; `test_store_key.py`
fails, naming the member, until you do.

The prune assumes a full checkout: a release tag or `origin/main` that doesn't resolve
adds no kept inputs, so those keys fall to the 14-day rule. Its `KEY` pattern matches the
`release` profile only (all `store.sh` builds); adding a profile means adding it there, or
its zips are never pruned.

Tests: `python3 -m unittest discover -s ci/binaries -p "test_*.py"`.
