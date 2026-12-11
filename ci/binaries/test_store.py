"""store.sh: fetch the binaries from the `binary-store` pre-release, or build and upload
them (spec 0075 step 2, Decision 0075-1).

Each test builds a throwaway repo holding copies of store.sh and store_key.sh, and puts
fakes of gh, rustc, rustup and cargo first on PATH. The fake gh serves the store from a
directory and logs every call; the fake cargo "builds" each binary from its crate's source.
"""

import json
import os
import re
import shutil
import stat
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
WORKFLOW = REPO_ROOT / ".github/workflows/binary-store.yml"
TARGET = "x86_64-unknown-linux-gnu"
WINDOWS = "x86_64-pc-windows-gnu"
REPO = "Ludus-Montis/abhelm"
BINARIES = ["abhelm-glyph", "abhelm-headless", "abhelm-truth"]

FAKE_GH = r"""#!/usr/bin/env bash
# A fake gh: the store is $FAKE_STORE (a directory per release), every call is logged.
echo "gh $*" >> "$FAKE_LOG"
[ "$1" = release ] || exit 3
cmd="$2" tag="$3"; shift 3
rel="$FAKE_STORE/$tag"
case "$cmd" in
	view) [ -d "$rel" ] || exit 1; ls "$rel" ;;
	create) mkdir -p "$rel" ;;
	download)
		[ -z "${FAKE_DOWNLOAD_FAILS:-}" ] || exit 1
		pat= dir=.
		while [ "$#" -gt 0 ]; do
			case "$1" in -p) pat="$2"; shift ;; -D) dir="$2"; shift ;; esac
			shift
		done
		[ -f "$rel/$pat" ] || exit 1
		mkdir -p "$dir" && cp "$rel/$pat" "$dir/" ;;
	upload)
		file="${1%%#*}" label=
		case "$1" in *"#"*) label="${1#*#}" ;; esac
		[ -d "$rel" ] || exit 1
		[ ! -e "$rel/$(basename "$file")" ] || exit 1
		cp "$file" "$rel/"
		mkdir -p "$FAKE_STORE.labels" && printf '%s' "$label" > "$FAKE_STORE.labels/$(basename "$file")" ;;
	*) exit 3 ;;
esac
"""

# A fake cargo: logs its arguments and toolchain, and writes each binary from its crate's
# main.rs, so a test can tell which tree it was built from.
FAKE_CARGO = """#!/usr/bin/env bash
echo "cargo $* $RUSTUP_TOOLCHAIN" >> "$FAKE_LOG"
out=target/release exe=
case "$*" in *"--target x86_64-pc-windows-gnu"*) out=target/x86_64-pc-windows-gnu/release exe=.exe ;; esac
mkdir -p "$out"
for bin in abhelm-headless abhelm-glyph; do
	cat "frontends/$bin/src/main.rs" > "$out/$bin$exe"
done
case "$*" in *abhelm-truth*) echo truth > "$out/abhelm-truth$exe" ;; esac
"""

FAKE_RUSTC = f"""#!/usr/bin/env bash
printf 'rustc 1.97.0\\nhost: {TARGET}\\n'
"""

FAKE_RUSTUP = """#!/usr/bin/env bash
echo "rustup $*" >> "$FAKE_LOG"
"""


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


def executable(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(path.stat().st_mode | stat.S_IEXEC)


class StoreTest(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.repo = self.tmp / "repo"
        self.store = self.tmp / "store"
        self.log = self.tmp / "log"
        self.log.write_text("")
        self.out = self.tmp / "out"
        fakes = self.tmp / "fakes"
        executable(fakes / "gh", FAKE_GH)
        executable(fakes / "cargo", FAKE_CARGO)
        executable(fakes / "rustc", FAKE_RUSTC)
        executable(fakes / "rustup", FAKE_RUSTUP)

        self.repo.mkdir()
        git(self.repo, "init", "-q")
        git(self.repo, "config", "user.email", "test@example.com")
        git(self.repo, "config", "user.name", "test")
        for script in ("store.sh", "store_key.sh"):
            target = self.repo / "ci/binaries" / script
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(HERE / script, target)
        self.write("rust-toolchain.toml", '[toolchain]\nchannel = "1.97.0"\n')
        for bin in BINARIES:
            self.write(f"frontends/{bin}/src/main.rs", f"{bin} at base\n")
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", "base")
        self.commit = git(self.repo, "rev-parse", "HEAD")

        self.env = {
            "PATH": f"{fakes}{os.pathsep}{os.environ['PATH']}",
            "HOME": os.environ.get("HOME", str(self.tmp)),
            "FAKE_STORE": str(self.store),
            "FAKE_LOG": str(self.log),
            "GITHUB_REPOSITORY": REPO,
        }

    def write(self, path, text):
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def key(self, target=TARGET):
        return subprocess.run(
            ["bash", "ci/binaries/store_key.sh", self.commit, "release", target],
            check=True,
            capture_output=True,
            text=True,
            cwd=self.repo,
        ).stdout.strip()

    def stock(self, files):
        """Puts a zip of `files` (name -> text) in the store under the commit's key."""
        release = self.store / "binary-store"
        release.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(release / f"{self.key()}.zip", "w") as archive:
            for name, text in files.items():
                archive.writestr(name, text)

    def stored(self):
        return self.store / "binary-store" / f"{self.key()}.zip"

    def label(self):
        return (self.store.parent / "store.labels" / f"{self.key()}.zip").read_text()

    def on_push_to_main(self):
        self.env.update(GITHUB_ACTIONS="true", GITHUB_EVENT_NAME="push", GITHUB_REF="refs/heads/main")

    def on_pull_request(self, head_repo):
        event = self.tmp / "event.json"
        event.write_text(json.dumps({"pull_request": {"number": 990, "head": {"repo": {"full_name": head_repo}}}}))
        self.env.update(GITHUB_ACTIONS="true", GITHUB_EVENT_NAME="pull_request", GITHUB_EVENT_PATH=str(event))

    def fetch(self, target=TARGET, profile="release"):
        return subprocess.run(
            ["bash", "ci/binaries/store.sh", "fetch", self.commit, profile, target, str(self.out)],
            capture_output=True,
            text=True,
            cwd=self.repo,
            env=self.env,
        )

    def calls(self, prefix):
        return [line for line in self.log.read_text().splitlines() if line.startswith(prefix)]

    # Scenario 1: a stored key is fetched, and nothing is built.
    def test_a_stored_key_is_unzipped_and_nothing_is_built(self):
        self.on_pull_request(REPO)
        self.stock({"abhelm-headless": "stored headless\n", "abhelm-glyph": "stored glyph\n"})
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.out / "abhelm-headless").read_text(), "stored headless\n")
        self.assertEqual((self.out / "abhelm-glyph").read_text(), "stored glyph\n")
        self.assertEqual(self.calls("cargo"), [])
        self.assertEqual(self.calls("gh release upload"), [])

    # Scenario 2: a miss on a same-repository PR builds from the commit's tree and uploads.
    def test_a_missing_key_on_a_same_repo_pull_request_is_built_and_uploaded(self):
        self.on_pull_request(REPO)
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            self.calls("cargo"),
            ["cargo build --release --locked -p abhelm-headless -p abhelm-glyph 1.97.0",
             # The truth sidecar's command, built on its own so its feature never reaches
             # the frontends' build (Decision 0275-3).
             "cargo build --release --locked -p abhelm-scenario --features showcase-truth "
             "--bin abhelm-truth 1.97.0"],
        )
        self.assertEqual((self.out / "abhelm-headless").read_text(), "abhelm-headless at base\n")
        with zipfile.ZipFile(self.stored()) as archive:
            self.assertEqual(sorted(archive.namelist()), BINARIES)
        self.assertEqual(self.label(), f"pr 990 {self.commit}")

    def test_a_miss_builds_from_the_commit_not_the_working_tree(self):
        self.on_pull_request(REPO)
        self.write("frontends/abhelm-headless/src/main.rs", "uncommitted\n")
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.out / "abhelm-headless").read_text(), "abhelm-headless at base\n")

    def test_the_store_is_made_when_missing(self):
        self.on_pull_request(REPO)
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls("gh release create binary-store")), 1)

    def test_an_upload_that_finds_the_key_stored_meanwhile_skips(self):
        self.on_pull_request(REPO)
        self.stock({"abhelm-headless": "stored headless\n"})
        self.env["FAKE_DOWNLOAD_FAILS"] = "1"
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls("gh release upload"), [])
        with zipfile.ZipFile(self.stored()) as archive:
            self.assertEqual(archive.namelist(), ["abhelm-headless"])

    # Scenario 3: a miss on a fork's PR, or outside GitHub Actions, builds and doesn't upload.
    def test_a_fork_pull_request_builds_and_does_not_upload(self):
        self.on_pull_request("someone/abhelm")
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls("cargo")), 2)
        self.assertTrue((self.out / "abhelm-glyph").exists())
        self.assertEqual(self.calls("gh release upload"), [])
        self.assertEqual(self.calls("gh release create"), [])

    def test_outside_github_actions_it_builds_and_does_not_upload(self):
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.out / "abhelm-glyph").exists())
        self.assertEqual(self.calls("gh release upload"), [])
        self.assertEqual(self.calls("gh release create"), [])

    # Scenario 4: a push to main fills its key, labelled `main <sha>`.
    def test_an_upload_on_main_is_labelled_main_and_the_commit(self):
        self.on_push_to_main()
        result = self.fetch()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(self.stored().exists())
        self.assertEqual(self.label(), f"main {self.commit}")

    # Scenario 1 (spec 0344 step 2): the Windows target is cross-built on the Linux host.
    def test_the_windows_target_is_cross_built_and_stored_as_exe_files(self):
        self.on_push_to_main()
        result = self.fetch(target=WINDOWS)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            self.calls("cargo"),
            [f"cargo build --release --locked --target {WINDOWS} -p abhelm-headless -p abhelm-glyph 1.97.0",
             f"cargo build --release --locked --target {WINDOWS} -p abhelm-scenario "
             "--features showcase-truth --bin abhelm-truth 1.97.0"],
        )
        stored = self.store / "binary-store" / f"{self.key(WINDOWS)}.zip"
        with zipfile.ZipFile(stored) as archive:
            self.assertEqual(sorted(archive.namelist()), [f"{b}.exe" for b in BINARIES])
        self.assertTrue((self.out / "abhelm-headless.exe").exists())
        # RUSTUP_TOOLCHAIN overrides rust-toolchain.toml, so the target's std is added by name.
        self.assertIn(f"rustup target add {WINDOWS} --toolchain 1.97.0", self.calls("rustup"))

    def test_the_host_target_adds_no_rustup_target(self):
        self.on_push_to_main()
        self.fetch()
        self.assertEqual([c for c in self.calls("rustup") if "target add" in c], [])

    # Scenario 2: a target that is neither the host's nor a known cross target is refused.
    def test_a_target_that_is_neither_host_nor_cross_is_refused_naming_the_accepted(self):
        result = self.fetch(target="x86_64-pc-windows-msvc")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(TARGET, result.stderr)
        self.assertIn(WINDOWS, result.stderr)
        self.assertEqual(self.calls("cargo"), [])

    def test_an_unknown_profile_is_refused(self):
        result = self.fetch(profile="debug")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("profile", result.stderr)


class BinaryStoreWorkflowTest(unittest.TestCase):
    """binary-store.yml fills the store on a push to main that changes a build input."""

    def setUp(self):
        self.text = WORKFLOW.read_text(encoding="utf-8")

    def push_paths(self):
        push = re.search(r"^  push:\n((?:    .*\n|      .*\n)+)", self.text, re.MULTILINE)
        self.assertIsNotNone(push, "binary-store.yml has no push trigger")
        block = push.group(1)
        self.assertRegex(block, r"branches: \[main\]")
        return re.findall(r'^      - "([^"]+)"$', block, re.MULTILINE)

    def test_a_push_to_main_runs_on_every_build_input(self):
        inputs = subprocess.run(
            ["bash", str(HERE / "store_key.sh"), "--inputs"], check=True, capture_output=True, text=True
        ).stdout.split()
        paths = self.push_paths()
        missing = [i for i in inputs if i not in paths and f"{i}/**" not in paths]
        self.assertEqual(missing, [], "build inputs that don't trigger binary-store.yml")

    # Scenario 3: a push to main fills the key for the Linux and the Windows target.
    def test_it_fills_both_the_linux_and_the_windows_target(self):
        self.assertRegex(self.text, r"TARGETS: x86_64-unknown-linux-gnu x86_64-pc-windows-gnu")
        self.assertIn('store.sh fetch "$commit" release "$target"', self.text)
        self.assertIn("mingw-w64", self.text)

    # Scenario 4: the pinned toolchain installs the Windows target.
    def test_the_toolchain_lists_the_windows_target(self):
        text = (REPO_ROOT / "rust-toolchain.toml").read_text(encoding="utf-8")
        self.assertRegex(text, r'targets\s*=\s*\[[^\]]*"x86_64-pc-windows-gnu"')

    def test_it_fills_with_store_sh_for_the_head_commit(self):
        self.assertIn("bash ci/binaries/store.sh fetch", self.text)
        self.assertIn("contents: write", self.text)


if __name__ == "__main__":
    unittest.main()
