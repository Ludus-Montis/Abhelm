"""The capture is advisory (spec 0003 step 7b): every step of the capture job that runs
something continues on error, so a failure edits the comment and leaves the checks alone."""
import os
import re
import unittest

WORKFLOW = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".github",
                        "workflows", "showcase-capture.yml")


def job_steps(text, job):
    """Each step of <job> as its text (a light reader: steps are `      - ` items)."""
    inside = re.search(rf"^  {job}:\n(.*?)(?=^  \S|\Z)", text, re.S | re.M).group(1)
    return [s for s in re.split(r"^      - ", inside.split("    steps:\n", 1)[1], flags=re.M)
            if s.strip()]


class Advisory(unittest.TestCase):
    def setUp(self):
        with open(WORKFLOW, encoding="utf-8") as f:
            self.text = f.read()

    def test_every_capture_step_but_the_checkout_continues_on_error(self):
        steps = job_steps(self.text, "capture")
        self.assertGreater(len(steps), 4)
        for step in steps:
            if step.startswith("uses: actions/checkout"):
                continue
            self.assertIn("continue-on-error: true", step, step.splitlines()[0])

    def test_every_decide_and_close_step_but_the_checkout_continues_on_error(self):
        for job in ("decide", "close"):
            for step in job_steps(self.text, job):
                if step.startswith("uses: actions/checkout"):
                    continue
                self.assertIn("continue-on-error: true", step, f"{job}: {step.splitlines()[0]}")

    def test_a_failure_edits_the_comment(self):
        failure = [s for s in job_steps(self.text, "capture") if "comment.py failed" in s]
        self.assertEqual(len(failure), 1)
        self.assertIn("post_comment.sh", failure[0])

    def test_a_published_capture_or_a_close_dispatches_the_site(self):
        # Spec 0003 step 8: the site is rebuilt once the manifest changes.
        for job in ("capture", "close"):
            dispatch = [s for s in job_steps(self.text, job) if "site-pages.yml" in s]
            self.assertEqual(len(dispatch), 1, job)
            self.assertIn("gh workflow run site-pages.yml --ref main", dispatch[0])
        self.assertIn("actions: write", self.text)

    def test_the_binaries_come_from_the_store(self):
        steps = "".join(job_steps(self.text, "capture"))
        self.assertIn("ci/binaries/store.sh fetch", steps)
        self.assertNotIn("cargo build", steps)


if __name__ == "__main__":
    unittest.main()
