//! `cargo xtask pr-lint <event.json>`: the PR title is a Conventional Commit, the head
//! branch a Conventional Branch, and the body's Architecture and Documentation sections are
//! filled (spec 0003 step 4).

mod support;

use support::{fixture, report, write, xtask};

const TEMPLATE: &str = include_str!("../../.github/pull_request_template.md");

const FILLED_BODY: &str = "## Summary
Adds the PR lint.

## Architecture
- **Pattern:** fitness function over the PR body.
- **Why:** each rule is a check that fails on a broken PR.
- **Alternatives considered:** commitlint (adds Node).

## Tests
pr_lint tests.

### Documentation
- README: N/A, no user-facing change
- Docs: docs/process/quality-gates.md
- Decisions: N/A, none
";

/// Writes a `pull_request` event and runs pr-lint on it.
fn lint(test: &str, title: &str, branch: &str, body: &str) -> std::process::Output {
    let root = fixture(test);
    let event = serde_json::json!({
        "pull_request": { "title": title, "body": body, "head": { "ref": branch } }
    });
    write(&root, "event.json", &event.to_string());
    xtask("pr-lint", &root.join("event.json"))
}

#[test]
fn a_filled_pr_passes() {
    let output = lint(
        "pr_filled",
        "chore(xtask): add the PR lint",
        "chore/pr-lint",
        FILLED_BODY,
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_title_that_is_not_a_conventional_commit_fails() {
    let output = lint("pr_title", "Update stuff", "chore/pr-lint", FILLED_BODY);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("Conventional Commit"),
        "{output:?}"
    );
}

#[test]
fn a_branch_that_is_not_a_conventional_branch_fails() {
    let output = lint(
        "pr_branch",
        "chore(xtask): add the PR lint",
        "claude/pr-lint-x1",
        FILLED_BODY,
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("Conventional Branch"),
        "{output:?}"
    );
}

#[test]
fn the_template_placeholder_architecture_fails() {
    let body = FILLED_BODY.replace(
        "- **Pattern:** fitness function over the PR body.
- **Why:** each rule is a check that fails on a broken PR.
- **Alternatives considered:** commitlint (adds Node).",
        "<!-- Required (Decision 0002-17). -->
- **Pattern:**
- **Why:**
- **Alternatives considered:**",
    );
    let output = lint("pr_architecture", "chore: x", "chore/x", &body);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("## Architecture"), "{output:?}");
}

#[test]
fn the_unfilled_template_fails_on_both_sections() {
    let output = lint("pr_template", "chore: x", "chore/x", TEMPLATE);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report = report(&output);
    assert!(report.contains("## Architecture"), "{output:?}");
    assert!(report.contains("### Documentation"), "{output:?}");
}
