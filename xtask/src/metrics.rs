//! `cargo xtask metrics <run> [--root <dir>] [--baseline <metrics.json>]`: Gate 1
//! (spec 0003 step 3, Decision 0002-9). A pipeline: collect the run's metrics from the
//! files the workflow wrote, compare them with the `main` baseline, report.
//!
//! The run directory holds `tests.txt` (`cargo nextest list -T oneline`), `lcov.info`
//! (`cargo llvm-cov --lcov`), `clippy.json` (`cargo clippy --message-format=json`) and, on
//! a PR, `diff.txt` (`git diff -U0`) and `pr-body.md`. The task writes `metrics.json` (the
//! baseline and history record) and `comment.md` (the sticky comment) beside them.

mod coverage;
mod report;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

use self::coverage::LineCoverage;
use crate::size_check;

/// The hidden first line by which the workflow finds its own comment to edit.
pub const MARKER: &str = "<!-- gate1-metrics -->";
/// A PR body line starting with this gives the reason for a regression, which then passes.
pub const DROP_REASON: &str = "Metrics drop:";

/// One run's Gate 1 metrics.
pub struct Metrics {
    /// Every test, by nextest's `<binary> <name>`.
    pub tests: BTreeSet<String>,
    /// Line coverage per crate directory.
    pub coverage: BTreeMap<String, LineCoverage>,
    /// Clippy warnings, with warnings allowed to stand rather than denied.
    pub warnings: usize,
    /// Files over the size-check limit, enforced or reported.
    pub long_files: usize,
}

impl Metrics {
    fn to_json(&self) -> Value {
        let coverage: serde_json::Map<String, Value> = self
            .coverage
            .iter()
            .map(|(directory, lines)| {
                let lines = json!({"covered": lines.covered, "instrumented": lines.instrumented});
                (directory.clone(), lines)
            })
            .collect();
        json!({
            "tests": self.tests,
            "coverage": coverage,
            "warnings": self.warnings,
            "long_files": self.long_files,
        })
    }

    fn from_json(value: &Value) -> Result<Metrics, String> {
        let count = |key: &str| {
            value[key]
                .as_u64()
                .and_then(|count| usize::try_from(count).ok())
                .ok_or(format!("the baseline has no `{key}`"))
        };
        let tests = value["tests"]
            .as_array()
            .ok_or("the baseline has no `tests`")?;
        let coverage = value["coverage"]
            .as_object()
            .ok_or("the baseline has no `coverage`")?;
        Ok(Metrics {
            tests: tests
                .iter()
                .filter_map(|test| test.as_str().map(str::to_owned))
                .collect(),
            coverage: coverage
                .iter()
                .map(|(directory, lines)| {
                    let lines = LineCoverage {
                        covered: lines["covered"].as_u64().unwrap_or(0),
                        instrumented: lines["instrumented"].as_u64().unwrap_or(0),
                    };
                    (directory.clone(), lines)
                })
                .collect(),
            warnings: count("warnings")?,
            long_files: count("long_files")?,
        })
    }
}

/// What a PR adds to its run: the coverage of its changed lines and its stated reason.
pub struct Change {
    pub changed: Option<LineCoverage>,
    pub reason: Option<String>,
}

/// Counts the clippy warnings in `cargo clippy --message-format=json` output; the
/// "N warnings emitted" summaries carry no lint code and are skipped.
fn count_warnings(clippy: &str) -> usize {
    clippy
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| {
            message["reason"] == "compiler-message"
                && message["message"]["level"] == "warning"
                && !message["message"]["code"].is_null()
        })
        .count()
}

fn read(run: &Path, file: &str) -> Result<String, String> {
    std::fs::read_to_string(run.join(file)).map_err(|error| format!("{file}: {error}"))
}

/// Collects the run's metrics and, where the PR files exist, its change.
fn collect(run: &Path, root: &Path) -> Result<(Metrics, Change), String> {
    let files = coverage::parse_lcov(&read(run, "lcov.info")?);
    let tests = read(run, "tests.txt")?
        .lines()
        .map(str::trim)
        .filter(|test| !test.is_empty())
        .map(str::to_owned)
        .collect();
    let long_files = size_check::check(root)
        .map_err(|error| format!("size-check: {error}"))?
        .len();
    let metrics = Metrics {
        tests,
        coverage: coverage::per_crate(&files),
        warnings: count_warnings(&read(run, "clippy.json")?),
        long_files,
    };
    let changed = read(run, "diff.txt")
        .ok()
        .map(|diff| coverage::changed(&files, &coverage::added_lines(&diff)));
    let reason = read(run, "pr-body.md").ok().and_then(|body| {
        body.lines()
            .find_map(|line| line.trim().strip_prefix(DROP_REASON).map(str::trim))
            .filter(|reason| !reason.is_empty())
            .map(str::to_owned)
    });
    Ok((metrics, Change { changed, reason }))
}

/// The task: arguments after `metrics`. Exit codes as the other checks.
pub fn run(arguments: &[String]) -> ExitCode {
    match run_pipeline(arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("metrics: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_pipeline(arguments: &[String]) -> Result<bool, String> {
    let mut run = None;
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut baseline = None;
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--root" => root = PathBuf::from(arguments.next().ok_or("--root needs a path")?),
            "--baseline" => baseline = Some(arguments.next().ok_or("--baseline needs a path")?),
            path => run = Some(PathBuf::from(path)),
        }
    }
    let run = run.ok_or("usage: cargo xtask metrics <run> [--root <dir>] [--baseline <file>]")?;
    let (metrics, change) = collect(&run, &root)?;
    let baseline = match baseline {
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
            let value = serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))?;
            Some(Metrics::from_json(&value)?)
        }
        None => None,
    };
    let report = report::Report::new(&metrics, baseline.as_ref(), &change);
    let comment = report.render();
    let write = |file: &str, contents: &str| {
        std::fs::write(run.join(file), contents).map_err(|error| format!("{file}: {error}"))
    };
    write("metrics.json", &format!("{:#}\n", metrics.to_json()))?;
    write("comment.md", &comment)?;
    println!("{comment}");
    Ok(report.passes())
}

/// `cargo xtask metrics-comment <comments.json>`: prints the id of the PR comment that
/// starts with [`MARKER`], from the GitHub issue-comments listing, or nothing.
pub fn sticky(arguments: &[String]) -> ExitCode {
    let Some(path) = arguments.first() else {
        eprintln!("usage: cargo xtask metrics-comment <comments.json>");
        return ExitCode::from(2);
    };
    let comments = std::fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|error| error.to_string()));
    match comments {
        Ok(comments) => {
            let id = comments
                .as_array()
                .into_iter()
                .flatten()
                .find_map(|comment| {
                    let body = comment["body"].as_str()?;
                    body.starts_with(MARKER).then(|| comment["id"].as_u64())?
                });
            if let Some(id) = id {
                println!("{id}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("metrics-comment: {path}: {error}");
            ExitCode::from(2)
        }
    }
}
