//! `cargo xtask banned-names [root]`: fails when an item, module or file in the workspace
//! takes a generic name (Decision 0009-1).
//!
//! clippy's `disallowed-names` covers bindings only (#15); this covers items (`fn`, `mod`,
//! `struct`, `enum`, `trait`, `type`, `const`, `static`, `union`) and `.rs` file names. The
//! list is clippy's, read from `clippy.toml`, so there is one list. The glossary's narrow
//! exception is written on the line above the item:
//! `// glossary-exception: <why the short name is safe here>`.

use std::fs;
use std::path::{Path, PathBuf};

/// The keywords whose next word is a name this check governs.
const ITEM_KEYWORDS: [&str; 9] = [
    "fn", "mod", "struct", "enum", "trait", "type", "const", "static", "union",
];
/// The workspace directories that hold Rust sources.
const SOURCE_ROOTS: [&str; 3] = ["crates", "frontends", "xtask"];
const EXCEPTION_MARKER: &str = "// glossary-exception:";
const CLIPPY_CONFIG: &str = include_str!("../../clippy.toml");

/// One use of a banned name.
pub struct Violation {
    pub path: PathBuf,
    pub line: usize,
    pub name: String,
}

/// The banned names, from the `disallowed-names` array in `clippy.toml`.
fn banned() -> Vec<&'static str> {
    CLIPPY_CONFIG
        .split("disallowed-names")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .unwrap_or_default()
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|name| *name != "..")
        .collect()
}

/// Every violation in the Rust sources under `root`, in path order.
pub fn check(root: &Path) -> std::io::Result<Vec<Violation>> {
    let banned = banned();
    let mut files = Vec::new();
    for source_root in SOURCE_ROOTS {
        collect_rust_files(&root.join(source_root), &mut files)?;
    }
    files.sort();
    let mut violations = Vec::new();
    for path in files {
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        if banned.contains(&stem) {
            violations.push(Violation {
                path: path.clone(),
                line: 0,
                name: stem.to_owned(),
            });
        }
        let source = fs::read_to_string(&path)?;
        violations.extend(item_violations(&path, &source, &banned));
    }
    Ok(violations)
}

/// Appends every `.rs` file under `dir` (skipping `target`) to `files`, in no set order.
pub fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                collect_rust_files(&path, files)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn item_violations(path: &Path, source: &str, banned: &[&str]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut excepted = false;
    for (index, line) in source.lines().enumerate() {
        let words: Vec<&str> = line
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|word| !word.is_empty())
            .collect();
        for pair in words.windows(2) {
            if let [keyword, name] = pair
                && ITEM_KEYWORDS.contains(keyword)
                && banned.contains(name)
                && !excepted
            {
                violations.push(Violation {
                    path: path.to_owned(),
                    line: index + 1,
                    name: (*name).to_owned(),
                });
            }
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            excepted = trimmed
                .strip_prefix(EXCEPTION_MARKER)
                .is_some_and(|reason| !reason.trim().is_empty());
        }
    }
    violations
}
