//! `cargo xtask decisions <root> [base_tree]`: no Decision is edited beyond its superseded
//! marker or deleted against `base_tree`, and `INDEX.md` is the generated one (spec 0003 step 4,
//! `docs/decisions/README.md`).

mod support;

use std::path::Path;
use std::process::{Command, Output};

use support::{fixture, report, repository, write};

const DECISION: &str = "# Decision 0002-3: Agents open PRs; the owner merges

- **Status:** accepted
- **Date:** 2026-12-05
- **Issue:** #2
- **Authorised by:** owner (@SSidey)
- **Supersedes:** none

## Decision
The owner merges.

## Rationale
Trust is earned.
";

const PATH: &str = "docs/decisions/0002-3-merge-policy.md";

fn decisions(root: &Path, base_tree: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.arg("decisions").arg(root);
    if let Some(base_tree) = base_tree {
        command.arg(base_tree);
    }
    command.output().expect("xtask starts")
}

/// A head tree with `decision` at [`PATH`], a base tree with [`DECISION`], and each tree's
/// INDEX.md generated.
fn trees(test: &str, decision: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let base_tree = fixture(&format!("{test}_base"));
    let head = fixture(test);
    write(&base_tree, PATH, DECISION);
    write(&head, PATH, decision);
    for root in [&base_tree, &head] {
        write(root, "docs/decisions/INDEX.md", "");
        let expected = report(&decisions(root, None));
        write(root, "docs/decisions/INDEX.md", &index_from(&expected));
    }
    (head, base_tree)
}

/// The INDEX.md text from the "expected" report (each line after the first).
fn index_from(report: &str) -> String {
    report
        .split_once("INDEX.md should be:\n")
        .map_or_else(String::new, |(_, index)| index.to_owned())
}

#[test]
fn a_changed_rationale_fails() {
    let (head, base_tree) = trees("decision_edited", &DECISION.replace("earned", "given"));
    let output = decisions(&head, Some(&base_tree));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("0002-3-merge-policy.md"),
        "{output:?}"
    );
}

#[test]
fn a_superseded_by_line_alone_passes() {
    let superseded = DECISION.replace(
        "merges\n\n",
        "merges\n\n> Superseded by Decision 0012 on 2027-01-02.\n\n",
    );
    let (head, base_tree) = trees("decision_superseded", &superseded);
    let output = decisions(&head, Some(&base_tree));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_deleted_decision_fails() {
    let (head, base_tree) = trees("decision_deleted", DECISION);
    std::fs::remove_file(head.join(PATH)).expect("removed");
    let output = decisions(&head, Some(&base_tree));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("deleted"), "{output:?}");
}

#[test]
fn a_new_decision_missing_from_the_index_fails_with_its_line() {
    let (head, _) = trees("decision_unlisted", DECISION);
    write(
        &head,
        "docs/decisions/0012-1-new-rule.md",
        "# Decision 0012-1: A new rule\n\n- **Status:** accepted\n",
    );
    let output = decisions(&head, None);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("| [0012-1](0012-1-new-rule.md) | A new rule | accepted |"),
        "{output:?}"
    );
}

#[test]
fn the_repository_index_is_current() {
    let output = decisions(&repository(), None);
    assert!(output.status.success(), "{output:?}");
}
