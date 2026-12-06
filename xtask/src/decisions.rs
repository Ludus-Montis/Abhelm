//! `cargo xtask decisions [root] [base_branch]`: Decisions are append-only
//! (`docs/decisions/README.md`). Against `base_branch`, a checkout of the PR's base branch, it fails
//! when a Decision is deleted (rule 5) or changed other than by adding the one
//! `> Superseded by Decision MMMM on YYYY-MM-DD.` line under its title (rules 2 and 4).
//! With or without `base_branch`, it fails when `INDEX.md` differs from the one generated from the
//! Decision files (rule 6), and prints the expected index.

use std::path::{Path, PathBuf};

const DECISIONS: &str = "docs/decisions";
const INDEX: &str = "INDEX.md";
const MARKER: &str = "> Superseded by Decision ";
const INDEX_HEAD: &str = "# Decision index

One line per Decision. Read the index, then only the Decisions you need.
Generated and checked by `cargo xtask decisions` (spec 0003 step 4): don't edit it by hand;
run the task and copy the index it prints.

| Decision | Title | Status |
|---|---|---|
";

/// A rule broken by the Decisions under `root`.
pub enum Violation {
    /// A Decision in the base branch is gone.
    Deleted { file: String },
    /// A Decision differs from the base branch by more than its superseded marker.
    Edited { file: String },
    /// `INDEX.md` isn't the generated index.
    StaleIndex {
        missing: Vec<String>,
        expected: String,
    },
}

/// Every violation under `root`, compared with `base_branch` when given.
pub fn check(root: &Path, base_branch: Option<&Path>) -> Result<Vec<Violation>, String> {
    let directory = root.join(DECISIONS);
    let files = decision_files(&directory)?;
    let mut violations = Vec::new();
    if let Some(base_branch) = base_branch {
        for base_file in decision_files(&base_branch.join(DECISIONS))? {
            let file = file_name(&base_file);
            let original = read(&base_file)?;
            match std::fs::read_to_string(directory.join(&file)) {
                Err(_) => violations.push(Violation::Deleted { file }),
                Ok(current) if !is_marked_only(&original, &current) => {
                    violations.push(Violation::Edited { file });
                }
                Ok(_) => {}
            }
        }
    }
    let expected = index(&files)?;
    let actual = std::fs::read_to_string(directory.join(INDEX)).unwrap_or_default();
    if actual != expected {
        let missing = expected
            .lines()
            .filter(|line| line.starts_with("| [") && !actual.lines().any(|held| held == *line))
            .map(str::to_owned)
            .collect();
        violations.push(Violation::StaleIndex { missing, expected });
    }
    Ok(violations)
}

/// The `NNNN[-k]-slug.md` files in `directory`.
fn decision_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            let name = file_name(path);
            path.extension().is_some_and(|extension| extension == "md")
                && name.starts_with(|first: char| first.is_ascii_digit())
        })
        .collect();
    files.sort();
    Ok(files)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Whether `current` is `original` or `original` plus one marker line within the first
/// three lines (with at most one blank line added beside it).
fn is_marked_only(original: &str, current: &str) -> bool {
    if original == current {
        return true;
    }
    let original: Vec<&str> = original.lines().collect();
    let current: Vec<&str> = current.lines().collect();
    let Some(marker) = current.iter().position(|line| line.starts_with(MARKER)) else {
        return false;
    };
    if marker > 2 || original.iter().any(|line| line.starts_with(MARKER)) {
        return false;
    }
    let blank = |index: Option<usize>| index.and_then(|index| current.get(index)) == Some(&"");
    let mut removals = vec![marker..=marker];
    if blank(Some(marker + 1)) {
        removals.push(marker..=marker + 1);
    }
    if blank(marker.checked_sub(1)) {
        removals.push(marker - 1..=marker);
    }
    removals.into_iter().any(|removed| {
        let kept = current
            .iter()
            .enumerate()
            .filter(|(index, _)| !removed.contains(index))
            .map(|(_, line)| *line);
        kept.eq(original.iter().copied())
    })
}

/// The generated `INDEX.md` for `files`, ordered by issue number, then by `k`.
fn index(files: &[PathBuf]) -> Result<String, String> {
    let mut rows = Vec::new();
    for path in files {
        let text = read(path)?;
        let file = file_name(path);
        let (id, title) = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("# Decision "))
            .and_then(|line| line.split_once(": "))
            .ok_or_else(|| format!("{file}: the first line isn't `# Decision NNNN: <title>`"))?;
        let status = if text.lines().any(|line| line.starts_with(MARKER)) {
            "superseded"
        } else {
            text.lines()
                .find_map(|line| line.strip_prefix("- **Status:** "))
                .unwrap_or("unknown")
        };
        let order: Vec<u32> = id.split('-').filter_map(|part| part.parse().ok()).collect();
        rows.push((order, format!("| [{id}]({file}) | {title} | {status} |\n")));
    }
    rows.sort();
    Ok(rows
        .into_iter()
        .fold(INDEX_HEAD.to_owned(), |index, (_, row)| index + &row))
}

/// Runs the task on `root`, against `base_branch` when given.
pub fn run(root: &Path, base_branch: Option<&Path>) -> std::process::ExitCode {
    crate::conclude("decisions", check(root, base_branch), |violation| {
        let message = match violation {
            Violation::Deleted { file } => {
                format!("{DECISIONS}/{file}: deleted; a Decision is never deleted (rule 5)")
            }
            Violation::Edited { file } => format!(
                "{DECISIONS}/{file}: edited; only a `{MARKER}MMMM on YYYY-MM-DD.` line under \
                 the title may be added (rules 2 and 4)"
            ),
            Violation::StaleIndex { missing, expected } => {
                let missing: String = missing
                    .iter()
                    .map(|line| ["  ", line, "\n"].concat())
                    .collect();
                format!(
                    "{DECISIONS}/{INDEX} is not the generated index (rule 6). Missing lines:\n\
                     {missing}INDEX.md should be:\n{}",
                    expected.trim_end()
                )
            }
        };
        (message, true)
    })
}
