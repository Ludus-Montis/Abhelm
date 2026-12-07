//! `cargo xtask pr-lint <event.json>`: reads a `pull_request` event (`$GITHUB_EVENT_PATH`)
//! and fails when the title isn't a Conventional Commit, the head branch isn't a
//! Conventional Branch, or the body's required sections are empty (spec 0003 step 4,
//! `docs/process/workflow.md`). The template's placeholder text counts as empty. A PR
//! Dependabot opened on its own branch skips the body check. Commits
//! themselves are checked by `committed` in the same workflow.

use std::path::Path;

/// The Conventional Commit types the changelog knows.
const COMMIT_TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];
/// The Conventional Branch prefixes (`guard_git_branch.py`). Dependabot's `dependabot/…`
/// branches pass too: its PRs are bot PRs (Decision 0002-20).
const BRANCH_PREFIXES: [&str; 6] = [
    "feature/", "fix/", "bugfix/", "hotfix/", "release/", "chore/",
];
/// The sections a PR body must fill (Decision 0002-17, `docs/process/documentation.md`).
const REQUIRED_SECTIONS: [&str; 2] = ["## Architecture", "### Documentation"];
/// Dependabot's login. Its PRs carry its own body (release notes), not the template, so the
/// sections aren't required of them (Decision 0002-20); title and branch still are.
const DEPENDABOT: &str = "dependabot[bot]";

/// Every reason the PR fails, in title, branch, body order.
pub fn check(event: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(event).map_err(|error| error.to_string())?;
    let event: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let pull_request = &event["pull_request"];
    let field = |pointer: &str| {
        pull_request
            .pointer(pointer)
            .and_then(|value| value.as_str())
    };
    let title = field("/title").ok_or("the event has no pull_request.title")?;
    let branch = field("/head/ref").ok_or("the event has no pull_request.head.ref")?;
    let body = field("/body").unwrap_or_default();
    let by_dependabot =
        field("/user/login") == Some(DEPENDABOT) && branch.starts_with("dependabot/");

    let mut problems = Vec::new();
    if !is_conventional_commit(title) {
        problems.push(format!(
            "title `{title}` is not a Conventional Commit (`type(scope): summary`)"
        ));
    }
    if !is_conventional_branch(branch) {
        problems.push(format!(
            "branch `{branch}` is not a Conventional Branch (feature/, fix/, chore/, … + kebab-case)"
        ));
    }
    for heading in REQUIRED_SECTIONS {
        if !by_dependabot && !section_is_filled(body, heading) {
            problems.push(format!(
                "`{heading}` is empty or the template placeholder: fill it in"
            ));
        }
    }
    Ok(problems)
}

/// `type(scope)!: summary`, with the scope and `!` optional and a lowercase type.
fn is_conventional_commit(title: &str) -> bool {
    let Some((prefix, summary)) = title.split_once(": ") else {
        return false;
    };
    let prefix = prefix.strip_suffix('!').unwrap_or(prefix);
    let commit_type = match prefix.split_once('(') {
        Some((commit_type, scope)) => match scope.strip_suffix(')') {
            Some(scope) if !scope.is_empty() && !scope.contains([' ', '(', ')']) => commit_type,
            _ => return false,
        },
        None => prefix,
    };
    COMMIT_TYPES.contains(&commit_type) && !summary.trim().is_empty()
}

/// A known prefix followed by kebab-case words (`[a-z0-9]+` joined by single `-`).
fn is_conventional_branch(branch: &str) -> bool {
    if let Some(rest) = branch.strip_prefix("dependabot/") {
        return !rest.is_empty();
    }
    BRANCH_PREFIXES.iter().any(|prefix| {
        branch.strip_prefix(prefix).is_some_and(|rest| {
            rest.split('-').all(|word| {
                !word.is_empty()
                    && word.chars().all(|character| {
                        character.is_ascii_lowercase() || character.is_ascii_digit()
                    })
            })
        })
    })
}

/// Whether the section under `heading` holds text beyond comments and bare template
/// labels such as `- **Pattern:**` or `- README:`.
fn section_is_filled(body: &str, heading: &str) -> bool {
    let Some((_, rest)) = body.split_once(&format!("{heading}\n")) else {
        return false;
    };
    let level = heading.split(' ').next().unwrap_or_default();
    let section = rest
        .lines()
        .take_while(|line| !is_heading_at_or_above(line, level.len()))
        .collect::<Vec<_>>()
        .join("\n");
    without_comments(&section).lines().any(|line| {
        let content = line.trim().trim_start_matches("- ").trim();
        let unlabelled = content
            .strip_prefix("**")
            .and_then(|label| label.split_once(":**"))
            .map_or_else(
                || content.split_once(':').map_or(content, |(_, value)| value),
                |(_, value)| value,
            );
        !unlabelled.trim().is_empty()
    })
}

/// A Markdown heading of `level` hashes or fewer.
fn is_heading_at_or_above(line: &str, level: usize) -> bool {
    let hashes = line
        .chars()
        .take_while(|&character| character == '#')
        .count();
    (1..=level).contains(&hashes) && line[hashes..].starts_with(' ')
}

/// `text` with every `<!-- … -->` comment removed.
fn without_comments(text: &str) -> String {
    let mut kept = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("<!--") {
        kept.push_str(before);
        rest = after.split_once("-->").map_or("", |(_, after)| after);
    }
    kept.push_str(rest);
    kept
}

/// Runs the task on the event file at `event`.
pub fn run(event: &Path) -> std::process::ExitCode {
    crate::conclude("pr-lint", check(event), |problem| (problem.clone(), true))
}
