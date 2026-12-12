//! Project tasks and checks, run as `cargo xtask <task>`.
//!
//! Each check takes an optional workspace root (default: this repository), so its tests
//! run it against fixtures. Exit codes: 0 pass, 1 violations found, 2 the check couldn't
//! run.

mod api_units;
mod arch_check;
mod banned_names;
mod decisions;
mod docs_check;
mod glossary;
mod metrics;
mod mock_stills;
mod pr_lint;
mod schema;
mod size_check;
mod truth_feature;

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>

Tasks:
  api-units [root]     fail on a bare float public field in abhelm-api (Decision 0009-2)
  arch-check [root]    fail on a crate dependency outside its allow-list (spec 0003 step 2)
  banned-names [root]  fail on an item or file with a generic name (Decision 0009-1)
  decisions [root] [base]  fail on an edited or deleted Decision, or a stale INDEX.md
  docs [root]          fail on a broken link in docs/index.md or an orphaned page
  glossary [root]      report public api/perception name words not in the glossary
  metrics <run> [--root <dir>] [--baseline <metrics.json>]
                       Gate 1: compare a run with the main baseline (Decision 0002-9)
  metrics-comment <comments.json>
                       print the id of the PR's Gate 1 comment, if there is one
  mock-stills [fixture] [out]
                       draw a perceived-view fixture as SVG stills, one per candidate look
  pr-lint <event.json> fail on a PR title, branch or body that breaks the PR rules
  schema [--check] [root]
                       write schema/ from the content types; --check fails if stale or extra
  size-check [root]    fail on a file over 300 lines in sim/perception/api (spec 0003 step 2)
  truth-feature [root] fail if a frontend or the api enables `showcase-truth` (Decision 0275-3)";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let task = arguments.first().cloned();
    let rest = arguments.get(1..).unwrap_or_default();
    let root = rest.first().map_or_else(default_root, PathBuf::from);
    match task.as_deref() {
        None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("api-units") => run_api_units(&root),
        Some("arch-check") => run_arch_check(&root),
        Some("banned-names") => run_banned_names(&root),
        Some("decisions") => decisions::run(&root, rest.get(1).map(Path::new)),
        Some("docs") => docs_check::run(&root),
        Some("glossary") => glossary::run(&root),
        Some("metrics") => metrics::run(rest),
        Some("metrics-comment") => metrics::sticky(rest),
        Some("mock-stills") => mock_stills::run(rest, &default_root()),
        Some("pr-lint") => pr_lint::run(&root),
        Some("schema") => schema::run(rest, default_root()),
        Some("size-check") => run_size_check(&root),
        Some("truth-feature") => run_truth_feature(&root),
        Some(task) => {
            eprintln!("unknown task: {task}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// This repository's root, where a task runs when it is given none.
fn default_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `path` relative to `root`, for reports.
fn relative<'a>(path: &'a Path, root: &Path) -> std::path::Display<'a> {
    path.strip_prefix(root).unwrap_or(path).display()
}

/// Prints each finding and exits with failure when any finding is `failing`.
fn conclude<T>(
    task: &str,
    result: Result<Vec<T>, impl Display>,
    line: impl Fn(&T) -> (String, bool),
) -> ExitCode {
    match result {
        Ok(findings) => {
            let mut failed = false;
            for finding in &findings {
                let (message, failing) = line(finding);
                println!("{message}");
                failed |= failing;
            }
            if failed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => {
            eprintln!("{task}: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_api_units(root: &Path) -> ExitCode {
    conclude("api-units", api_units::check(root), |bare| {
        let message = format!(
            "{}: `{}` is a bare float in the api; use a quantity type (Decision 0009-2)",
            relative(&bare.path, root),
            bare.field
        );
        (message, true)
    })
}

fn run_arch_check(root: &Path) -> ExitCode {
    conclude("arch-check", arch_check::check(root), |violation| {
        let message = match violation {
            arch_check::Violation::Edge { from, to, allowed } => format!(
                "{from} -> {to} is not allowed ({from} may depend on: {})",
                if allowed.is_empty() {
                    "no workspace crate".to_owned()
                } else {
                    allowed.join(", ")
                }
            ),
            arch_check::Violation::Confined { from, to, owners } => format!(
                "{from} -> {to} is not allowed (only {} may depend on {to})",
                owners.join(", ")
            ),
            arch_check::Violation::Unlisted { name } => {
                format!("{name} has no allow-list: add it to xtask/src/arch_check.rs")
            }
            arch_check::Violation::LauncherOutsideBinary {
                frontend,
                launcher,
                path,
            } => format!(
                "{frontend}: {} names {launcher}, a launcher: only the binary's root file may \
                 (Decision 0026-1)",
                path.display()
            ),
        };
        (message, true)
    })
}

fn run_banned_names(root: &Path) -> ExitCode {
    conclude("banned-names", banned_names::check(root), |violation| {
        let message = format!(
            "{}:{}: `{}` is a banned name (docs/reference/glossary.md)",
            relative(&violation.path, root),
            violation.line,
            violation.name
        );
        (message, true)
    })
}

fn run_size_check(root: &Path) -> ExitCode {
    conclude("size-check", size_check::check(root), |long_file| {
        let message = format!(
            "{}: {} lines (limit {}){}",
            relative(&long_file.path, root),
            long_file.lines,
            size_check::LINE_LIMIT,
            if long_file.enforced {
                ""
            } else {
                ", reported only"
            }
        );
        (message, long_file.enforced)
    })
}

fn run_truth_feature(root: &Path) -> ExitCode {
    conclude("truth-feature", truth_feature::check(root), |package| {
        let message = format!(
            "{package} enables `{}`: only the truth sidecar's command may (Decision 0275-3)",
            truth_feature::FEATURE
        );
        (message, true)
    })
}
