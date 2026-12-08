//! `cargo xtask size-check [root]`: fails on a source file over 300 lines in the sim,
//! perception and api crates; in a frontend such a file is only reported (spec 0003
//! step 2). Short files keep a module about one thing; functions are held to 40 lines by
//! clippy's `too_many_lines`.

use std::path::{Path, PathBuf};

use crate::banned_names::collect_rust_files;

/// The most lines a source file may have.
pub const LINE_LIMIT: usize = 300;
/// The crates where a longer file fails the check, and whose coverage is enforced
/// (Decision 0093-1).
pub const ENFORCED: [&str; 4] = [
    "crates/abhelm-sim",
    "crates/abhelm-storage",
    "crates/abhelm-perception",
    "crates/abhelm-api",
];
/// Where a longer file is reported but passes.
const REPORTED: [&str; 1] = ["frontends"];

/// A file over the limit.
pub struct LongFile {
    pub path: PathBuf,
    pub lines: usize,
    /// Whether this file fails the check, rather than only being reported.
    pub enforced: bool,
}

/// Every file over the limit under `root`, in path order.
pub fn check(root: &Path) -> std::io::Result<Vec<LongFile>> {
    let mut long_files = Vec::new();
    for (directories, enforced) in [(&ENFORCED[..], true), (&REPORTED[..], false)] {
        let mut files = Vec::new();
        for directory in directories {
            collect_rust_files(&root.join(directory), &mut files)?;
        }
        for path in files {
            let lines = std::fs::read_to_string(&path)?.lines().count();
            if lines > LINE_LIMIT {
                long_files.push(LongFile {
                    path,
                    lines,
                    enforced,
                });
            }
        }
    }
    long_files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(long_files)
}
