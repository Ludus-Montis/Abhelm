# ci/mutants: mutation testing

Spec 0003 step 13, Decision 0009-4. `cargo-mutants` changes the code (a return value, an
operator) and runs the tests; a change no test notices is a **missed mutant**: a test runs
that code without asserting on its result. Advisory: it never fails a PR.

| When | What | Result |
|---|---|---|
| Nightly on `main` (or by hand) | The sim, perception and api crates whole | Artifact `mutants-nightly` (`mutants.out`, kept 90 days) for the Metrics tab, and a count in the run summary |
| A PR labelled `mutants` | Only the PR's changed code (`--in-diff`) | One sticky comment, `<!-- mutants -->`, listing missed mutants by file and line, each linked |

Which crates: `examine_globs` in `.cargo/mutants.toml`. The workflow:
`.github/workflows/mutants.yml`. The comment: `mutants_report.py` reads
`mutants.out/outcomes.json` (as cargo-mutants 27.1 writes it). Adding the label starts a
run; each push while it is on starts another, which edits the same comment. A PR from a
fork gets no comment: its token can't write to the PR.

Tests: `python3 -m unittest discover -s ci/mutants -p "test_*.py"`.

Locally (not in a session; it runs the tests many times): `cargo mutants --in-diff <diff>`.
