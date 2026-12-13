# ci/builds: playable packages

Spec 0344, Decisions 0344-1 and 0344-4. A **playable package** is a zip the owner downloads
and runs on Windows or Linux with no toolchain or checkout.

| File | What |
|---|---|
| `package.py` | `package(store_zip, tree, stamp) -> zip`: every file of the store zip, the commit's `content/` and `scenarios/`, `build.json` (version, commit, store key, target, source) and a `README.txt` with a run line per scenario for the target's shell. Deterministic: sorted entries, fixed timestamps, so input order never changes the bytes. `file_name(version, target)` is `abhelm-<version>-<target>.zip`, the `+` written `_`. `sha256sums` lists the zips. |
| `.github/workflows/playable-build.yml` | `workflow_dispatch` with a commit: fetches both targets from the binary store, packages them, attests each with `actions/attest-build-provenance`, and uploads them with `SHA256SUMS` to the pre-release `build-dispatch-<short-sha>`. |

Verify a download: compare `SHA256SUMS`, or `gh attestation verify <zip> --repo Ludus-Montis/abhelm`.

Frontends look for `content/` beside their executable (step 4). A symlinked executable looks
beside the link, not its target, then in the working directory; the package README says so.

Tests: `python3 -m unittest discover -s ci/builds -p "test_*.py"`.
