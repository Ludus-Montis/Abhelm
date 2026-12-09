"""store_key.sh: the key a built binary is stored under (spec 0075 step 1, Decision 0075-1).

Each test builds a throwaway repo holding a copy of the script, so the script reads that
repo's toolchain pin, as it reads the head's in the real one.
"""

import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path, PurePosixPath

SCRIPT = Path(__file__).resolve().parent / "store_key.sh"
REPO_ROOT = SCRIPT.parents[2]
PIN = '[toolchain]\nchannel = "{}"\ncomponents = ["rustfmt", "clippy"]\n'
WORKSPACE = "[workspace]\nmembers = {}\n\n[profile.release]\noverflow-checks = true\n"

# One file per build input path (Decision 0075-1), and one per path that is read at run
# time and so is not an input.
BUILD_INPUTS = {
    "crates/abhelm-sim/src/lib.rs": "pub fn tick() {}\n",
    "frontends/glyph/src/main.rs": "fn main() {}\n",
    "xtask/src/main.rs": "fn main() {}\n",
    "Cargo.toml": WORKSPACE.format('["crates/*", "frontends/*", "xtask"]'),
    "Cargo.lock": "version = 4\n",
    ".cargo/config.toml": '[alias]\nxtask = "run -p xtask --"\n',
    "rust-toolchain.toml": PIN.format("1.97.0"),
}
RUN_TIME_READS = {
    "docs/index.md": "# Docs\n",
    "content/creatures/wolf.ron": '(name: "wolf")\n',
    "scenarios/two-wolves.ron": "(ticks: 10)\n",
    "schema/scenario.json": "{}\n",
}


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


def key_inputs(script: Path) -> list[str]:
    """The build input paths the key hashes, as the script lists them."""
    return subprocess.run(["bash", str(script), "--inputs"], check=True, capture_output=True, text=True).stdout.split()


def uncovered_members(cargo_toml: Path, inputs: list[str]) -> list[str]:
    """The workspace members (as written, globs included) that no key input covers."""
    members = tomllib.loads(cargo_toml.read_text(encoding="utf-8"))["workspace"]["members"]
    roots = {PurePosixPath(i).parts[0] for i in inputs}
    return [m for m in members if PurePosixPath(m).parts[0] not in roots]


class StoreKeyTest(unittest.TestCase):
    def setUp(self):
        self.repo = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.repo)
        git(self.repo, "init", "-q")
        git(self.repo, "config", "user.email", "test@example.com")
        git(self.repo, "config", "user.name", "test")
        (self.repo / "ci/binaries").mkdir(parents=True)
        shutil.copy(SCRIPT, self.repo / "ci/binaries/store_key.sh")
        for path, text in {**BUILD_INPUTS, **RUN_TIME_READS}.items():
            self.write(path, text)
        self.base = self.commit("base")

    def write(self, path, text):
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def commit(self, message):
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", message)
        return git(self.repo, "rev-parse", "HEAD")

    def key(self, commit, profile="release", target="x86_64-unknown-linux-gnu"):
        return subprocess.run(
            ["bash", str(self.repo / "ci/binaries/store_key.sh"), commit, profile, target],
            check=True,
            capture_output=True,
            text=True,
            cwd=self.repo,
        ).stdout.strip()

    def test_the_key_names_inputs_toolchain_profile_and_target(self):
        inputs, toolchain, profile, target = self.key(self.base).split("-", 3)
        self.assertRegex(inputs, r"^[0-9a-f]{40}$")
        self.assertEqual((toolchain, profile, target), ("1.97.0", "release", "x86_64-unknown-linux-gnu"))

    def test_a_change_to_a_run_time_read_keeps_the_key(self):
        for path, text in RUN_TIME_READS.items():
            with self.subTest(path=path):
                self.write(path, text + "changed\n")
                self.assertEqual(self.key(self.base), self.key(self.commit(path)))

    def test_a_change_to_any_build_input_changes_the_key(self):
        before = self.key(self.base)
        for path, text in BUILD_INPUTS.items():
            with self.subTest(path=path):
                self.write(path, text + "# changed\n")
                after = self.key(self.commit(path))
                self.assertNotEqual(before, after)
                before = after

    def test_adding_a_missing_build_input_changes_the_key(self):
        git(self.repo, "rm", "-q", "-r", ".cargo")
        without = self.commit("no .cargo")
        self.assertNotEqual(self.key(without), self.key(self.base))

    def test_profiles_and_targets_key_apart(self):
        self.assertNotEqual(self.key(self.base, "release"), self.key(self.base, "profiling"))
        self.assertNotEqual(
            self.key(self.base, target="x86_64-unknown-linux-gnu"),
            self.key(self.base, target="x86_64-pc-windows-msvc"),
        )

    def test_the_toolchain_is_the_heads_not_the_keyed_commits(self):
        self.write("rust-toolchain.toml", PIN.format("1.98.0"))
        self.commit("newer pin")
        self.assertIn("-1.98.0-release-", self.key(self.base))

    def test_missing_arguments_fail(self):
        result = subprocess.run(
            ["bash", str(self.repo / "ci/binaries/store_key.sh"), self.base],
            capture_output=True,
            text=True,
            cwd=self.repo,
        )
        self.assertNotEqual(result.returncode, 0)


class WorkspaceCoverageTest(unittest.TestCase):
    def test_a_member_outside_the_key_paths_is_named(self):
        with tempfile.TemporaryDirectory() as tmp:
            cargo = Path(tmp) / "Cargo.toml"
            cargo.write_text(WORKSPACE.format('["crates/*", "tools/replay", "xtask"]'))
            self.assertEqual(uncovered_members(cargo, key_inputs(SCRIPT)), ["tools/replay"])

    def test_every_workspace_member_is_a_build_input(self):
        uncovered = uncovered_members(REPO_ROOT / "Cargo.toml", key_inputs(SCRIPT))
        self.assertEqual(uncovered, [], f"add these members' folders to store_key.sh's inputs: {uncovered}")


if __name__ == "__main__":
    unittest.main()
