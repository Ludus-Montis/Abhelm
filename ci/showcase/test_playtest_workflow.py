"""The playtest capture (spec 0003 step 12): the showcase pipeline run over the agent
playtester's recorded scripts, published as the playtest record the site's Playtests tab
reads."""
import os
import unittest

from test_workflow import job_steps

WORKFLOWS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".github",
                         "workflows")


def read(name):
    with open(os.path.join(WORKFLOWS, name), encoding="utf-8") as f:
        return f.read()


class PlaytestCapture(unittest.TestCase):
    def setUp(self):
        self.text = read("playtest-capture.yml")
        self.steps = job_steps(self.text, "capture")

    def test_a_recorded_script_on_main_starts_a_capture(self):
        self.assertIn("branches: [main]", self.text)
        self.assertIn("playtests/**", self.text)
        self.assertIn("workflow_dispatch:", self.text)

    def test_the_scripts_go_through_the_showcase_capture(self):
        steps = "".join(self.steps)
        self.assertIn("ci/binaries/store.sh fetch", steps)
        self.assertIn("ci/showcase/capture.sh playtest", steps)
        self.assertIn("playtests/*.json", steps)
        self.assertNotIn("cargo build", steps)

    def test_the_record_carries_the_reports_and_the_site_is_rebuilt(self):
        steps = "".join(self.steps)
        self.assertIn("ci/showcase/playtest_record.py record out/capture.json playtests", steps)
        self.assertIn("gh workflow run site-pages.yml --ref main", steps)

    def test_every_step_but_the_checkout_continues_on_error(self):
        self.assertGreater(len(self.steps), 4)
        for step in self.steps:
            if step.startswith("uses: actions/checkout"):
                continue
            self.assertIn("continue-on-error: true", step, step.splitlines()[0])

    def test_the_site_reads_the_playtest_record(self):
        site = read("site-pages.yml")
        self.assertIn("gh release download playtests -p playtests.json", site)
        self.assertIn("data/playtests.json", site)


if __name__ == "__main__":
    unittest.main()
