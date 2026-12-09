"""prune.py: what the prune of the `binary-store` pre-release deletes (spec 0075 step 3,
Decision 0075-1). The plan is a pure function of the assets, the inputs kept forever and
main's history, so most tests need no repo and no gh; the last ties the prune's inputs hash
to store_key.sh's.
"""

import io
import subprocess
import sys
import unittest
from contextlib import redirect_stdout
from datetime import UTC, datetime, timedelta
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import prune  # noqa: E402

NOW = datetime(2026, 12, 9, tzinfo=UTC)
GB = 1024**3


def inputs(n):
    return f"{n:040x}"


def asset(n, label, days_old=1, size=1, toolchain="1.95.0"):
    return prune.Asset(
        id=n * 100 + len(toolchain),
        name=f"{inputs(n)}-{toolchain}-release-x86_64-unknown-linux-gnu.zip",
        label=label,
        size=size,
        created=NOW - timedelta(days=days_old),
    )


def deleted(assets, **kwargs):
    kwargs.setdefault("forever", set())
    kwargs.setdefault("main_history", [])
    kwargs.setdefault("cap", GB)
    return sorted(a.name for a in prune.plan(assets, now=NOW, **kwargs))


class PlanTest(unittest.TestCase):
    def test_the_keys_of_main_s_last_20_input_trees_stay_and_older_ones_go(self):
        mains = [asset(n, f"main {inputs(n)}", days_old=100 - n) for n in range(1, 26)]
        history = [inputs(n) for n in range(25, 0, -1)]  # newest first
        self.assertEqual(deleted(mains, main_history=history), sorted(a.name for a in mains[:5]))

    def test_a_release_s_key_stays_forever(self):
        tagged = asset(1, "pr 3 x", days_old=999)  # a release tag's commit has these inputs
        labelled = asset(2, "release x", days_old=999)
        self.assertEqual(deleted([tagged, labelled], forever={inputs(1)}), [])

    def test_a_pr_key_older_than_14_days_and_not_main_s_goes(self):
        old = asset(1, "pr 990 x", days_old=15)
        fresh = asset(2, "pr 991 x", days_old=13)
        merged = asset(3, "pr 992 x", days_old=30)  # main reused it after the merge
        self.assertEqual(deleted([old, fresh, merged], main_history=[inputs(3)]), [old.name])

    def test_a_dispatch_key_is_pruned_like_a_pr_s(self):
        self.assertEqual(deleted([asset(1, "dispatch x", days_old=15)]), [asset(1, "dispatch x").name])

    def test_every_toolchain_of_a_kept_main_key_stays(self):
        old_pin = asset(1, "main x", toolchain="1.94.0")
        new_pin = asset(1, "main x", toolchain="1.95.0")
        self.assertEqual(deleted([old_pin, new_pin], main_history=[inputs(1)]), [])

    def test_past_the_cap_the_oldest_keys_not_kept_forever_go_until_it_is_not(self):
        release = asset(1, "release x", days_old=50, size=6)
        older = asset(2, "main x", days_old=5, size=3)
        newer = asset(3, "main x", days_old=2, size=3)
        newest = asset(4, "pr 7 x", days_old=1, size=3)
        gone = deleted([release, older, newer, newest], main_history=[inputs(3), inputs(2)], cap=9)
        self.assertEqual(gone, sorted([older.name, newer.name]))

    def test_a_name_that_is_not_a_key_is_left_alone(self):
        stray = prune.Asset(1, "notes.txt", "", 1, NOW - timedelta(days=99))
        self.assertEqual(deleted([stray]), [])


class DryRunTest(unittest.TestCase):
    def test_dry_run_lists_what_would_go_and_deletes_nothing(self):
        old = asset(1, "pr 990 x", days_old=15)
        calls = []
        with (
            mock.patch.object(prune, "store_assets", return_value=[old]),
            mock.patch.object(prune, "forever_inputs", return_value=set()),
            mock.patch.object(prune, "main_history", return_value=[]),
            mock.patch.object(prune, "delete", side_effect=calls.append),
            mock.patch.dict("os.environ", {"GITHUB_STEP_SUMMARY": ""}),
        ):
            out = io.StringIO()
            with redirect_stdout(out):
                prune.main(["--dry-run"])
        self.assertEqual(calls, [])
        self.assertIn("Would delete 1 of 1", out.getvalue())
        self.assertIn(old.name, out.getvalue())

    def test_without_dry_run_it_deletes_what_the_plan_names(self):
        old = asset(1, "pr 990 x", days_old=15)
        calls = []
        with (
            mock.patch.object(prune, "store_assets", return_value=[old]),
            mock.patch.object(prune, "forever_inputs", return_value=set()),
            mock.patch.object(prune, "main_history", return_value=[]),
            mock.patch.object(prune, "delete", side_effect=calls.append),
            mock.patch.dict("os.environ", {"GITHUB_STEP_SUMMARY": ""}),
        ):
            with redirect_stdout(io.StringIO()):
                prune.main([])
        self.assertEqual(calls, [old])


class InputsTest(unittest.TestCase):
    def test_the_inputs_hash_is_store_key_sh_s(self):
        key = subprocess.run(
            ["bash", str(HERE / "store_key.sh"), "HEAD", "release", "t"], check=True, capture_output=True, text=True
        ).stdout.strip()
        self.assertEqual(prune.inputs_at(["HEAD"]), [key.split("-", 1)[0]])


if __name__ == "__main__":
    unittest.main()
