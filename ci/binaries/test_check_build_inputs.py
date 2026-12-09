"""check_build_inputs.py: no build flag is set outside the build inputs (spec 0075 step 1)."""

import subprocess
import tempfile
import unittest
from pathlib import Path

from check_build_inputs import ALLOWED_FILES, ALLOWED_PREFIXES, REPO_ROOT, find_build_inputs, tracked_files


def _write(root: Path, rel: str, text: str) -> str:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return rel


class CheckBuildInputsTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)

    def test_a_workflow_that_sets_rustflags_fails_and_is_named(self):
        rel = _write(
            self.root,
            ".github/workflows/capture.yml",
            "jobs:\n  c:\n    env:\n      RUSTFLAGS: -C target-cpu=native\n",
        )
        findings = find_build_inputs(self.root, [rel])
        self.assertEqual([(f.path, f.line) for f in findings], [(rel, 4)])
        self.assertIn("RUSTFLAGS", findings[0].text)

    def test_a_workflow_that_sets_features_fails_and_is_named(self):
        rel = _write(
            self.root,
            ".github/workflows/capture.yml",
            "jobs:\n  c:\n    steps:\n      - run: cargo build --features trace\n",
        )
        findings = find_build_inputs(self.root, [rel])
        self.assertEqual([(f.path, f.line) for f in findings], [(rel, 4)])

    def test_every_listed_flag_is_caught(self):
        lines = [
            "export CARGO_PROFILE_RELEASE_LTO=fat",
            "export CARGO_BUILD_TARGET=x86_64-unknown-linux-gnu",
            "cargo build --features trace",
            "cargo rustc -- -C target-cpu=native",
            "RUSTUP_TOOLCHAIN=nightly cargo build",
            "RUSTFLAGS=-Dwarnings cargo build",
        ]
        rel = _write(self.root, "ci/capture/build.sh", "\n".join(lines) + "\n")
        findings = find_build_inputs(self.root, [rel])
        self.assertEqual([f.line for f in findings], [1, 2, 3, 4, 5, 6])

    def test_build_inputs_and_the_store_helper_are_allowed(self):
        paths = [
            _write(self.root, ".cargo/config.toml", "[build]\nrustflags = []\n"),
            _write(self.root, "xtask/run.sh", "RUSTFLAGS=x cargo build\n"),
            _write(self.root, "ci/binaries/store.sh", "RUSTUP_TOOLCHAIN=1.97.0 cargo build\n"),
        ]
        self.assertEqual(find_build_inputs(self.root, paths), [])

    def test_prose_is_not_scanned(self):
        paths = [
            _write(self.root, "ci/capture/README.md", "Never set RUSTFLAGS in a workflow.\n"),
            _write(self.root, "specs/0075-x.md", "`--features` and `target-cpu`\n"),
        ]
        self.assertEqual(find_build_inputs(self.root, paths), [])

    def test_a_comment_is_not_a_setting(self):
        rel = _write(self.root, ".github/workflows/ci.yml", "env:\n  # No global RUSTFLAGS here.\n")
        self.assertEqual(find_build_inputs(self.root, [rel]), [])

    def test_every_key_input_is_allowed_to_set_flags(self):
        script = Path(__file__).resolve().parent / "store_key.sh"
        inputs = subprocess.run(
            ["bash", str(script), "--inputs"], check=True, capture_output=True, text=True
        ).stdout.split()
        disallowed = [i for i in inputs if i not in ALLOWED_FILES and f"{i}/" not in ALLOWED_PREFIXES]
        self.assertEqual(disallowed, [], "add these to check_build_inputs.py's allowed paths")

    def test_todays_workflows_and_scripts_pass(self):
        self.assertEqual(find_build_inputs(REPO_ROOT, tracked_files(REPO_ROOT)), [])


if __name__ == "__main__":
    unittest.main()
