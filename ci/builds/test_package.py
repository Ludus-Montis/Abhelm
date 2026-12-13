"""Tests for ci/builds/package.py: a playable package, assembled deterministically
(spec 0344 step 3, Decision 0344-1)."""

import hashlib
import io
import json
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import package  # noqa: E402

WINDOWS = "x86_64-pc-windows-gnu"
LINUX = "x86_64-unknown-linux-gnu"


def make_zip(entries):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        for name, data in entries:
            z.writestr(name, data)
    return out.getvalue()


def make_tree(root: Path, files):
    for name, data in files:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(data)
    return root


TREE = [
    ("content/a.json", "{}"),
    ("content/sub/b.json", "{}"),
    ("scenarios/one.json", "{}"),
    ("scenarios/two.json", "{}"),
]
STAMP = dict(version="0.3.0-dev+abc1234", commit="abc1234", store_key="k-1", source="dispatch")


def names(data):
    return zipfile.ZipFile(io.BytesIO(data)).namelist()


class PackageTests(unittest.TestCase):
    def build(self, store_entries, tree_files=TREE, target=WINDOWS, **stamp):
        with tempfile.TemporaryDirectory() as tmp:
            tree = make_tree(Path(tmp), tree_files)
            return package.package(
                make_zip(store_entries), tree, dict(STAMP, target=target, **stamp)
            )

    def test_holds_every_binary_in_the_store_zip(self):
        data = self.build([("abhelm-headless.exe", "h"), ("abhelm-future.exe", "f"), ("x", "y")])
        for name in ("abhelm-headless.exe", "abhelm-future.exe", "x"):
            self.assertIn(name, names(data))

    def test_binaries_keep_their_execute_bit(self):
        info = zipfile.ZipFile(io.BytesIO(self.build([("abhelm-headless", "h")]))).getinfo(
            "abhelm-headless"
        )
        self.assertEqual((info.external_attr >> 16) & 0o777, 0o755)

    def test_holds_content_scenarios_stamp_and_readme(self):
        data = self.build([("abhelm-headless.exe", "h")])
        listed = names(data)
        for name in ("content/a.json", "content/sub/b.json", "scenarios/one.json",
                     "scenarios/two.json", "build.json", "README.txt"):
            self.assertIn(name, listed)
        stamp = json.loads(zipfile.ZipFile(io.BytesIO(data)).read("build.json"))
        self.assertEqual(stamp, dict(STAMP, target=WINDOWS))

    def test_readme_has_a_run_line_per_scenario_for_the_targets_shell(self):
        windows = zipfile.ZipFile(io.BytesIO(self.build([("abhelm-headless.exe", "h")])))
        text = windows.read("README.txt").decode()
        for scenario in ("one", "two"):
            self.assertIn(rf".\abhelm-headless.exe scenarios\{scenario}.json", text)
        self.assertIn("Run anyway", text)
        linux = zipfile.ZipFile(io.BytesIO(self.build([("abhelm-headless", "h")], target=LINUX)))
        text = linux.read("README.txt").decode()
        self.assertIn("./abhelm-headless scenarios/one.json", text)
        self.assertNotIn("Run anyway", text)

    def test_input_order_never_changes_the_bytes(self):
        store = [("abhelm-headless.exe", "h"), ("abhelm-glyph.exe", "g")]
        first = self.build(store)
        second = self.build(list(reversed(store)), list(reversed(TREE)))
        self.assertEqual(first, second)
        self.assertEqual(names(first), sorted(names(first)))

    def test_file_name_writes_the_plus_as_an_underscore(self):
        self.assertEqual(
            package.file_name("0.3.0-dev+abc1234", WINDOWS),
            "abhelm-0.3.0-dev_abc1234-x86_64-pc-windows-gnu.zip",
        )

    def test_sha256sums_lists_each_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b = Path(tmp, "a.zip"), Path(tmp, "b.zip")
            a.write_bytes(b"A")
            b.write_bytes(b"B")
            sums = package.sha256sums([b, a])
        self.assertEqual(
            sums,
            f"{hashlib.sha256(b'A').hexdigest()}  a.zip\n"
            f"{hashlib.sha256(b'B').hexdigest()}  b.zip\n",
        )

    def test_a_folder_of_binaries_packages_as_its_zip_does(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp, "store")
            folder.mkdir()
            (folder / "abhelm-headless.exe").write_text("h")
            self.assertEqual(
                package.package(package.store_bytes(folder), make_tree(Path(tmp, "t"), TREE),
                                dict(STAMP, target=WINDOWS)),
                self.build([("abhelm-headless.exe", "h")]),
            )


class WorkflowTests(unittest.TestCase):
    """The dispatch workflow packages both targets, attests by pinned SHA and uploads."""

    def setUp(self):
        path = Path(__file__).resolve().parents[2] / ".github" / "workflows" / "playable-build.yml"
        self.text = path.read_text()

    def test_dispatch_packages_both_targets_and_attests_by_sha(self):
        self.assertIn("workflow_dispatch:", self.text)
        for target in (WINDOWS, LINUX):
            self.assertIn(target, self.text)
        self.assertRegex(self.text, r"actions/attest-build-provenance@[0-9a-f]{40} # v")
        self.assertIn("build-dispatch-", self.text)
        self.assertIn("package.py sums", self.text)
        self.assertIn("--prerelease", self.text)


if __name__ == "__main__":
    unittest.main()
