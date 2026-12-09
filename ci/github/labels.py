"""The fixed label set (spec 0003 step 5, Decisions 0002-4 and 0002-7), and the label a spec
implies. A new label is a line in FIXED; sync.py creates whatever is missing and never
renames, recolours or deletes one."""

RAISE_WHEN_COLOR = "fbca04"
PRIORITY_COLOR = "d93f0b"
AREA_COLOR = "1d76db"
HORIZON_COLOR = "c5def5"

# The label every step issue carries.
STEP_ISSUE_LABEL = "implementation"

FIXED = [
    # Type: what kind of work an issue is.
    ("bug", "d73a4a", "A defect against a spec as written"),
    ("enhancement", "a2eeef", "An idea or new behaviour"),
    ("design", "5319e7", "A design round's work: Decisions, specs, questions"),
    (STEP_ISSUE_LABEL, "0e8a16", "A spec step, built with /implement-step"),
    ("chore", "bfdadc", "Tooling, CI or process; no gameplay behaviour"),
    # Area: where the work lands (Decision 0002-1's crates and the docs).
    ("area:sim", AREA_COLOR, "The simulation's truth (abhelm-sim)"),
    ("area:perception", AREA_COLOR, "Belief and perception (abhelm-perception)"),
    ("area:api", AREA_COLOR, "The frontend boundary (abhelm-api)"),
    ("area:frontend", AREA_COLOR, "A frontend: the glyph view or later an engine"),
    ("area:content", AREA_COLOR, "Content and scenario data"),
    ("area:infra", AREA_COLOR, "CI, tooling, hooks and skills"),
    ("area:docs", AREA_COLOR, "Design docs, process docs and the glossary"),
    # Horizon: which slice it belongs to (/triage).
    ("horizon:h1", HORIZON_COLOR, "Horizon 1"),
    ("horizon:h2", HORIZON_COLOR, "Horizon 2"),
    ("horizon:h3", HORIZON_COLOR, "Horizon 3"),
    ("horizon:h4", HORIZON_COLOR, "Horizon 4"),
    # Triage and questions.
    ("needs-triage", "ededed", "Waits for /triage"),
    ("question", "d876e3", "An open question for the owner, with a Raise when line"),
    ("raise-when:next-design", RAISE_WHEN_COLOR, "Raise at the next design round"),
    ("raise-when:date", RAISE_WHEN_COLOR, "Raise when the body's date has passed"),
    ("raise-when:other", RAISE_WHEN_COLOR, "Raise when the body's trigger is met"),
    # Priority, copied from the Project (priority-sync, spec 0003 step 11).
    ("priority:p0", PRIORITY_COLOR, "Priority P0: now"),
    ("priority:p1", PRIORITY_COLOR, "Priority P1: next"),
    ("priority:p2", PRIORITY_COLOR, "Priority P2: soon"),
    ("priority:p3", PRIORITY_COLOR, "Priority P3: some day"),
    # Workflow.
    ("handoff", "f9d0c4", "Parked; waiting to be picked up (/handoff)"),
    ("cascade", "fef2c0", "A cascade's record: steps run back to back (/cascade)"),
    ("playtest", "0e8a16", "A finished slice to play; opened when its spec milestone closes"),
    ("mutants", "c5def5", "Run mutation testing on this PR's changed code (advisory)"),
    ("security", "b60205", "A RustSec advisory against a locked crate (daily check)"),
    # Review follow-ups, filed at merge (spec 0057 step 5, Decision 0057-1).
    ("tech-debt", "c2e0c6", "A nit left open at merge (review follow-up)"),
    ("doubt", "d4c5f9", "A concern for later work, raised in review (review follow-up)"),
    # The Claude review in CI's verdict (spec 0003 step 10, Decision 0002-16).
    ("ai-review:approve", "0e8a16", "Claude review in CI: approve"),
    ("ai-review:changes", "e99695", "Claude review in CI: changes needed"),
]


def raise_when_spec_label(spec):
    return f"raise-when:spec-{spec}"
