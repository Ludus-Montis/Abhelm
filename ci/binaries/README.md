# ci/binaries: the binary store

Spec 0075, Decision 0075-1. Jobs that run a built binary (showcase capture, later playtest
capture and benches) fetch `abhelm-headless` and `abhelm-glyph` from the `binary-store`
pre-release instead of rebuilding them. Each zip is named by its **store key**.

| File | What |
|---|---|
| `store_key.sh <commit> <profile> <target>` | The store key: `<inputs>-<toolchain>-<profile>-<target>`, where `<inputs>` hashes the git ids, at the commit, of every **build input** (`store_key.sh --inputs` lists them). The toolchain is the head's pin. |
| `check_build_inputs.py` | Fails if a tracked workflow, script or config outside the build inputs sets a build flag (`RUSTFLAGS`, `CARGO_PROFILE_*`, `CARGO_BUILD_*`, `--features`, `target-cpu`, `RUSTUP_TOOLCHAIN`). Comments, prose (`.md`), this folder and `.claude/` are not scanned. Runs in CI's `tooling` job. |

Content, scenarios and schemas are read at run time, so a PR that changes only them reuses
`main`'s binary. Adding a top-level crate folder means adding it to `BUILD_INPUTS` in
`store_key.sh` and to `ALLOWED_PREFIXES` in `check_build_inputs.py`; `test_store_key.py`
fails, naming the member, until you do.

Tests: `python3 -m unittest discover -s ci/binaries -p "test_*.py"`.
