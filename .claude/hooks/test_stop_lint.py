"""Tests for the stop_lint hook's crate mapping and its guards."""

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HOOK = Path(__file__).with_name("stop_lint.py")
spec = importlib.util.spec_from_file_location("stop_lint", HOOK)
stop_lint = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stop_lint)


def write(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


class StopLintTests(unittest.TestCase):
    def test_files_map_to_their_nearest_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root / "Cargo.toml", '[workspace]\nmembers = ["crates/*"]\n')
            write(root / "crates/sim/Cargo.toml", '[package]\nname = "abhelm-sim"\nversion = "0.1.0"\n')
            write(root / "crates/sim/src/lib.rs", "")
            write(root / "crates/sim/src/tick/clock.rs", "")
            write(root / "crates/api/Cargo.toml", '[package]\nname = "abhelm-api"\n[dependencies]\nname = "x"\n')
            write(root / "crates/api/src/lib.rs", "")
            files = ["crates/sim/src/lib.rs", "crates/sim/src/tick/clock.rs", "crates/api/src/lib.rs"]
            self.assertEqual(stop_lint.crates_for(files, root), ["abhelm-api", "abhelm-sim"])

    def test_virtual_manifest_has_no_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "Cargo.toml"
            write(manifest, '[workspace]\nmembers = []\n[workspace.package]\nname = "nope"\n')
            self.assertIsNone(stop_lint.package_name(manifest))

    def run_hook(self, event, cwd):
        return subprocess.run([sys.executable, str(HOOK)], input=json.dumps(event), text=True,
                              capture_output=True, cwd=cwd, check=False)

    def test_second_stop_is_always_allowed(self):
        self.assertEqual(self.run_hook({"stop_hook_active": True}, None).returncode, 0)

    def test_no_workspace_means_nothing_to_check(self):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q", tmp], check=True)
            self.assertEqual(self.run_hook({}, tmp).returncode, 0)


if __name__ == "__main__":
    unittest.main()
