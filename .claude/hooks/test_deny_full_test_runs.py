"""Tests for the deny_full_test_runs hook, run as the harness runs it."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

HOOK = Path(__file__).with_name("deny_full_test_runs.py")


def code(command: str) -> int:
    event = {"tool_name": "Bash", "tool_input": {"command": command}}
    return subprocess.run([sys.executable, str(HOOK)], input=json.dumps(event), text=True,
                          capture_output=True, check=False).returncode


class DenyFullTestRunsTests(unittest.TestCase):
    def test_one_test_is_allowed(self):
        for command in [
            "cargo test -p abhelm-sim wound_depth",
            "cargo test wound_depth",
            "cargo test -p abhelm-sim --test golden",
            "cargo nextest run -p abhelm-sim -E 'test(wound)'",
            "cargo test -p abhelm-sim -- wound_depth --nocapture",
            "cargo fmt --check && cargo clippy -p abhelm-sim",
            "cargo build",
            "cargo llvm-cov --version",
            "cargo test -p abhelm-sim wound 2>&1 | tail -20",
        ]:
            with self.subTest(command=command):
                self.assertEqual(code(command), 0)

    def test_whole_suites_are_blocked(self):
        for command in [
            "cargo test",
            "cargo t",
            "cargo test --workspace",
            "cargo test -p abhelm-sim",
            "cargo +nightly test --all-features",
            "cargo nextest run",
            "cargo nextest run --workspace --profile ci",
            "cargo llvm-cov --workspace",
            "cargo fmt && cargo test",
            "cargo test 2>&1 | tail",
            "RUST_LOG=debug cargo test -p abhelm-sim -- --nocapture",
        ]:
            with self.subTest(command=command):
                self.assertEqual(code(command), 2)


if __name__ == "__main__":
    unittest.main()
