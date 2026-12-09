"""The site's shell, Metrics and Devlog tabs (spec 0003 step 8)."""
import json
import os
import tempfile
import unittest

from build import build, read_devlog, read_metrics_history
from devlog_tab import markdown


class Shell(unittest.TestCase):
    def test_each_tab_is_a_folder_linked_from_every_page(self):
        with tempfile.TemporaryDirectory() as out:
            build(out, {"version": 1, "captures": []}, [], [])
            for tab in ("showcase", "metrics", "devlog"):
                with open(os.path.join(out, tab, "index.html"), encoding="utf-8") as f:
                    page = f.read()
                for link in ("showcase", "metrics", "devlog"):
                    self.assertIn(f'href="/Abhelm/{link}/"', page)
                # The Pages path keeps the repository's case: /abhelm/ would not load.
                self.assertIn('href="/Abhelm/style.css"', page)
            self.assertTrue(os.path.exists(os.path.join(out, "index.html")))
            self.assertTrue(os.path.exists(os.path.join(out, "style.css")))


class Metrics(unittest.TestCase):
    def test_history_reads_each_run_newest_first(self):
        with tempfile.TemporaryDirectory() as history:
            for name, date, tests in (("a", "2026-12-01T00:00:00Z", ["x"]),
                                      ("b", "2026-12-08T00:00:00Z", ["x", "y"])):
                os.makedirs(os.path.join(history, name))
                with open(os.path.join(history, name, "run.json"), "w", encoding="utf-8") as f:
                    json.dump({"date": date, "commit": "abc1234def"}, f)
                with open(os.path.join(history, name, "metrics.json"), "w",
                          encoding="utf-8") as f:
                    json.dump({"tests": tests, "warnings": 0, "long_files": 1,
                               "coverage": {"crates/abhelm-sim":
                                            {"covered": 9, "instrumented": 10}}}, f)
            runs = read_metrics_history(history)
        self.assertEqual([run["date"] for run in runs],
                         ["2026-12-08T00:00:00Z", "2026-12-01T00:00:00Z"])

    def test_metrics_tab_shows_a_row_per_run(self):
        run = {"date": "2026-12-08T00:00:00Z", "commit": "abc1234def",
               "metrics": {"tests": ["x", "y"], "warnings": 3, "long_files": 1,
                           "coverage": {"crates/abhelm-sim": {"covered": 9, "instrumented": 10}}}}
        with tempfile.TemporaryDirectory() as out:
            build(out, {"version": 1, "captures": []}, [run], [])
            with open(os.path.join(out, "metrics", "index.html"), encoding="utf-8") as f:
                page = f.read()
        self.assertIn("abc1234", page)
        self.assertIn("90.0%", page)
        self.assertIn("abhelm-sim", page)

    def test_no_history_says_so(self):
        with tempfile.TemporaryDirectory() as out:
            build(out, {"version": 1, "captures": []}, [], [])
            with open(os.path.join(out, "metrics", "index.html"), encoding="utf-8") as f:
                self.assertIn("No metrics history yet", f.read())


class Devlog(unittest.TestCase):
    def test_entries_newest_first_and_the_readme_left_out(self):
        with tempfile.TemporaryDirectory() as folder:
            for name in ("README.md", "2026-11-20-first.md", "2026-12-04-second.md"):
                with open(os.path.join(folder, name), "w", encoding="utf-8") as f:
                    f.write(f"# {name}\n\nText.\n")
            entries = read_devlog(folder)
        self.assertEqual([e["slug"] for e in entries], ["2026-12-04-second", "2026-11-20-first"])

    def test_each_entry_has_its_page_and_is_listed(self):
        entry = {"slug": "2026-12-04-second", "date": "2026-12-04",
                 "text": "# Two wolves\n\nHello.\n"}
        with tempfile.TemporaryDirectory() as out:
            build(out, {"version": 1, "captures": []}, [], [entry])
            with open(os.path.join(out, "devlog", "index.html"), encoding="utf-8") as f:
                listing = f.read()
            with open(os.path.join(out, "devlog", "2026-12-04-second", "index.html"),
                      encoding="utf-8") as f:
                page = f.read()
        self.assertIn('href="/Abhelm/devlog/2026-12-04-second/"', listing)
        self.assertIn("Two wolves", listing)
        self.assertIn("<h1>Two wolves</h1>", page)

    def test_markdown_renders_what_an_entry_uses(self):
        html = markdown("# T\n\n_Since 2026-12-01._\n\n## What changed\n- a [PR](https://x.test/1) "
                        "with `code` and **bold**\n- b\n\n<!-- owner: fill -->\nPara\n")
        self.assertIn("<h1>T</h1>", html)
        self.assertIn("<em>Since 2026-12-01.</em>", html)
        self.assertIn("<h2>What changed</h2>", html)
        self.assertIn('<li>a <a href="https://x.test/1">PR</a> with <code>code</code> and '
                      "<strong>bold</strong></li>", html)
        self.assertIn("<li>b</li>", html)
        self.assertNotIn("owner: fill", html)
        self.assertIn("<p>Para</p>", html)

    def test_markdown_escapes_html(self):
        self.assertIn("&lt;b&gt;", markdown("a <b> c\n"))


if __name__ == "__main__":
    unittest.main()
