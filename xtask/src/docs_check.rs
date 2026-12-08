//! `cargo xtask docs [root]`: every relative link in `docs/index.md` resolves, and every
//! page under `docs/` is reachable from it by following links (spec 0003 step 4,
//! `docs/process/documentation.md`). External links (`scheme:`) aren't fetched.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

const DOCS: &str = "docs";
const INDEX: &str = "docs/index.md";

/// A docs rule broken under `root`.
pub enum Violation {
    /// A link in the index whose target doesn't exist.
    BrokenLink { target: String },
    /// A page no chain of links from the index reaches (relative to `root`).
    Orphan { page: PathBuf },
}

/// Every violation under `root`: broken index links first, then orphans in path order.
pub fn check(root: &Path) -> Result<Vec<Violation>, String> {
    let index = root.join(INDEX);
    let text = std::fs::read_to_string(&index).map_err(|error| format!("{INDEX}: {error}"))?;
    let mut violations: Vec<Violation> = links(&text)
        .into_iter()
        .filter(|target| !resolve(&index, target).exists())
        .map(|target| Violation::BrokenLink { target })
        .collect();

    let mut reached = BTreeSet::from([normalise(&index)]);
    let mut pending = vec![index];
    while let Some(page) = pending.pop() {
        let Ok(text) = std::fs::read_to_string(&page) else {
            continue;
        };
        for target in links(&text) {
            let linked = normalise(&resolve(&page, &target));
            if linked
                .extension()
                .is_some_and(|extension| extension == "md")
                && reached.insert(linked.clone())
            {
                pending.push(linked);
            }
        }
    }
    let mut pages = Vec::new();
    collect_pages(&root.join(DOCS), &mut pages).map_err(|error| error.to_string())?;
    pages.sort();
    for page in pages {
        if !reached.contains(&normalise(&page)) {
            let page = page.strip_prefix(root).unwrap_or(&page).to_path_buf();
            violations.push(Violation::Orphan { page });
        }
    }
    Ok(violations)
}

/// The relative link targets in Markdown `text`, without their `#fragment`.
fn links(text: &str) -> Vec<String> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
        .map(|target| {
            target
                .split('#')
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned()
        })
        .filter(|target| !target.is_empty() && !target.contains(':'))
        .collect()
}

/// `target` as linked from `page`.
fn resolve(page: &Path, target: &str) -> PathBuf {
    page.parent().unwrap_or(page).join(target)
}

/// `path` with its `.` and `..` components folded away, so one page has one name.
fn normalise(path: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                folded.pop();
            }
            other => folded.push(other),
        }
    }
    folded
}

/// Every `.md` file under `directory`.
fn collect_pages(directory: &Path, pages: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_pages(&path, pages)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    Ok(())
}

/// Runs the task on `root`.
pub fn run(root: &Path) -> std::process::ExitCode {
    crate::conclude("docs", check(root), |violation| {
        let message = match violation {
            Violation::BrokenLink { target } => format!("{INDEX}: `{target}` doesn't exist"),
            Violation::Orphan { page } => {
                format!("{}: no link from {INDEX} reaches it", page.display())
            }
        };
        (message, true)
    })
}
