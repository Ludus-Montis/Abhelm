//! Line coverage from `cargo llvm-cov --lcov`, per crate and on a diff's changed lines.

use std::collections::BTreeMap;
use std::fmt;

use crate::size_check::ENFORCED;

/// The lowest coverage the sim, storage, perception and api crates may have, in percent
/// (Decision 0093-1).
pub const THRESHOLD: u64 = 90;

/// Lines run by the tests out of the lines that can run.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct LineCoverage {
    pub covered: u64,
    pub instrumented: u64,
}

impl LineCoverage {
    fn add(&mut self, count: u64) {
        self.instrumented += 1;
        if count > 0 {
            self.covered += 1;
        }
    }

    /// At least [`THRESHOLD`] percent, or nothing to cover.
    pub fn meets_threshold(self) -> bool {
        self.covered * 100 >= self.instrumented * THRESHOLD
    }

    /// A smaller share of lines covered than `baseline`.
    pub fn below(self, baseline: LineCoverage) -> bool {
        self.covered * baseline.instrumented < baseline.covered * self.instrumented
    }
}

impl fmt::Display for LineCoverage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.instrumented == 0 {
            return write!(formatter, "n/a");
        }
        let per_mille = self.covered * 1000 / self.instrumented;
        write!(formatter, "{}.{}%", per_mille / 10, per_mille % 10)
    }
}

/// One source file's execution counts, by line number, as lcov reports them.
pub struct FileCoverage {
    /// The path as lcov gives it (absolute in CI).
    pub path: String,
    pub counts: BTreeMap<u32, u64>,
}

/// Parses an lcov tracefile. Records other than `SF`, `DA` and `end_of_record` are ignored.
pub fn parse_lcov(lcov: &str) -> Vec<FileCoverage> {
    let mut files = Vec::new();
    let mut current: Option<FileCoverage> = None;
    for line in lcov.lines() {
        if let Some(path) = line.strip_prefix("SF:") {
            current = Some(FileCoverage {
                path: path.to_owned(),
                counts: BTreeMap::new(),
            });
        } else if let Some(entry) = line.strip_prefix("DA:") {
            let mut fields = entry.split(',');
            let number: Option<u32> = fields.next().and_then(|field| field.parse().ok());
            let count: Option<u64> = fields.next().and_then(|field| field.parse().ok());
            if let (Some(file), Some(number), Some(count)) = (current.as_mut(), number, count) {
                *file.counts.entry(number).or_insert(0) += count;
            }
        } else if line == "end_of_record" {
            files.extend(current.take());
        }
    }
    files
}

/// The crate directory a path lies in (`crates/<name>` or `frontends/<name>`), if any.
pub fn crate_directory(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.split('/').collect();
    segments.windows(2).find_map(|pair| match pair {
        [parent @ ("crates" | "frontends"), name] => Some(format!("{parent}/{name}")),
        _ => None,
    })
}

/// Whether the crate directory is held to the threshold (Decision 0093-1).
pub fn enforced(directory: &str) -> bool {
    ENFORCED.contains(&directory)
}

/// Coverage summed per crate directory, in directory order.
pub fn per_crate(files: &[FileCoverage]) -> BTreeMap<String, LineCoverage> {
    let mut crates: BTreeMap<String, LineCoverage> = BTreeMap::new();
    for file in files {
        if let Some(directory) = crate_directory(&file.path) {
            let coverage = crates.entry(directory).or_default();
            for &count in file.counts.values() {
                coverage.add(count);
            }
        }
    }
    crates
}

/// The lines each file gains in a `git diff -U0`, by the file's path in the repository.
pub fn added_lines(diff: &str) -> BTreeMap<String, Vec<u32>> {
    let mut added: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut file: Option<String> = None;
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ ") {
            file = path.strip_prefix("b/").map(str::to_owned);
        } else if let (Some(hunk), Some(path)) = (line.strip_prefix("@@ "), file.as_ref()) {
            let range = hunk.split(' ').find_map(|field| field.strip_prefix('+'));
            let (start, length): (Option<u32>, Option<u32>) =
                match range.map(|range| range.split_once(',')) {
                    Some(Some((start, length))) => (start.parse().ok(), length.parse().ok()),
                    Some(None) => (range.and_then(|start| start.parse().ok()), Some(1)),
                    None => (None, None),
                };
            if let (Some(start), Some(length)) = (start, length) {
                let lines = added.entry(path.clone()).or_default();
                lines.extend((0..length).map(|offset| start + offset));
            }
        }
    }
    added
}

/// Coverage of the added lines in the enforced crates.
pub fn changed(files: &[FileCoverage], added: &BTreeMap<String, Vec<u32>>) -> LineCoverage {
    let mut coverage = LineCoverage::default();
    for (path, lines) in added {
        if !crate_directory(path).is_some_and(|directory| enforced(&directory)) {
            continue;
        }
        let suffix = format!("/{path}");
        let traced = files
            .iter()
            .find(|file| file.path == *path || file.path.ends_with(&suffix));
        if let Some(traced) = traced {
            for line in lines {
                if let Some(&count) = traced.counts.get(line) {
                    coverage.add(count);
                }
            }
        }
    }
    coverage
}
