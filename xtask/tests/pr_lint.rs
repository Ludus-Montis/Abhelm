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
    lint_by(test, "owner", title, branch, body)
}

/// As `lint`, with the PR opened by `author`.
fn lint_by(
    test: &str,
    author: &str,
    title: &str,
    branch: &str,
    body: &str,
) -> std::process::Output {
    let root = fixture(test);
    let event = serde_json::json!({
        "pull_request": {
            "title": title,
            "body": body,
            "head": { "ref": branch },
            "user": { "login": author }
        }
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

/// Dependabot writes its own body: release notes, no Architecture or Documentation.
const DEPENDABOT_BODY: &str = "Bumps [actions/upload-artifact](https://github.com/actions/upload-artifact) from 4.6.2 to 7.0.2.
<details><summary>Release notes</summary>notes</details>
";

#[test]
fn a_dependabot_pr_passes_without_the_template_sections() {
    // Given a PR Dependabot opened on its own branch, with its own body
    let output = lint_by(
        "pr_dependabot",
        "dependabot[bot]",
        "chore(deps): Bump actions/upload-artifact from 4.6.2 to 7.0.2",
        "dependabot/github_actions/actions/upload-artifact-7.0.2",
        DEPENDABOT_BODY,
    );
    // Then the body sections aren't required (Decision 0002-20: bot PRs)
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_person_on_a_dependabot_branch_still_fills_the_sections() {
    // Given a PR a person opened on a dependabot/ branch
    let output = lint_by(
        "pr_dependabot_person",
        "owner",
        "chore(deps): bump a crate by hand",
        "dependabot/cargo/serde-1.0.0",
        DEPENDABOT_BODY,
    );
    // Then the sections are still required
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("## Architecture"), "{output:?}");
}
