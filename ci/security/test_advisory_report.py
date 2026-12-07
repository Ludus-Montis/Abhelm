import json
import unittest

import advisory_report


def diagnostic(advisory_id, package, version, title, solution=None):
    notes = [f"ID: {advisory_id}", f"Advisory: https://rustsec.org/advisories/{advisory_id}"]
    if solution:
        notes.append(f"Solution: {solution}")
    return json.dumps(
        {
            "type": "diagnostic",
            "fields": {
                "severity": "error",
                "code": "vulnerability",
                "message": title,
                "advisory": {"id": advisory_id, "package": package, "title": title},
                "graphs": [{"Krate": {"name": package, "version": version}}],
                "notes": notes,
            },
        }
    )


SUMMARY_TWO = json.dumps({"type": "summary", "fields": {"advisories": {"errors": 2, "warnings": 0}}})
SUMMARY_NONE = json.dumps({"type": "summary", "fields": {"advisories": {"errors": 0, "warnings": 0}}})
NOISE = "    Fetching advisory database from `https://github.com/RustSec/advisory-db`"


class FindingsTest(unittest.TestCase):
    def test_reads_each_advisory_from_cargo_deny_json(self):
        # Given cargo-deny's JSON lines with two advisories and a summary
        output = "\n".join(
            [
                NOISE,
                diagnostic(
                    "RUSTSEC-2026-0650",
                    "serde_json",
                    "1.0.154",
                    "Stack overflow",
                    "Upgrade to >=1.0.157 (try `cargo update -p serde_json`)",
                ),
                diagnostic("RUSTSEC-2026-0649", "serde_json", "1.0.154", "RawValue"),
                SUMMARY_TWO,
            ]
        )
        # When it is read
        found = advisory_report.findings(output)
        # Then both advisories are there, ordered by id, with their crate and fix
        self.assertEqual([f.advisory_id for f in found], ["RUSTSEC-2026-0649", "RUSTSEC-2026-0650"])
        self.assertEqual(found[1].crate, "serde_json 1.0.154")
        self.assertEqual(found[1].solution, "Upgrade to >=1.0.157 (try `cargo update -p serde_json`)")
        self.assertEqual(found[0].solution, "")

    def test_ignores_diagnostics_that_are_not_advisories(self):
        # Given a diagnostic without an advisory (a ban, say)
        other = json.dumps({"type": "diagnostic", "fields": {"code": "banned", "message": "x"}})
        # Then it is not a finding
        self.assertEqual(advisory_report.findings(other + "\n" + SUMMARY_NONE), [])


class CompletedTest(unittest.TestCase):
    def test_a_run_with_a_summary_completed(self):
        self.assertTrue(advisory_report.completed(NOISE + "\n" + SUMMARY_NONE))

    def test_a_run_without_a_summary_did_not(self):
        # Given cargo-deny stopped before checking (no database, say)
        # Then the run is not read as "no advisories"
        self.assertFalse(advisory_report.completed(NOISE))


class IssueBodyTest(unittest.TestCase):
    def test_lists_each_advisory_with_its_link_and_fix(self):
        found = advisory_report.findings(
            diagnostic("RUSTSEC-2026-0649", "serde_json", "1.0.154", "RawValue", "Upgrade")
        )
        body = advisory_report.issue_body(found, "https://example.test/run/1")
        self.assertTrue(body.startswith(advisory_report.MARKER))
        self.assertIn("[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649)", body)
        self.assertIn("`serde_json 1.0.154`", body)
        self.assertIn("Upgrade", body)
        self.assertIn("https://example.test/run/1", body)

    def test_keeps_a_pipe_in_a_title_inside_its_cell(self):
        found = advisory_report.findings(diagnostic("RUSTSEC-2026-0001", "a", "1.0.0", "x | y"))
        self.assertIn("x \\| y", advisory_report.issue_body(found, "url"))


if __name__ == "__main__":
    unittest.main()
