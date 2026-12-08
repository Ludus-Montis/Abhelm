//! `cargo xtask metrics`: Gate 1 compares a run with the `main` baseline and fails on a
//! regression or on coverage under 90% in the sim, storage, perception and api crates; it writes
//! the sticky PR comment (spec 0003 step 3, Decisions 0002-9 and 0002-12).

mod support;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{fixture, write};

const MARKER: &str = "<!-- gate1-metrics -->";

/// An lcov record for `file`: `covered` lines run, then `missed` lines never run.
fn record(file: &str, covered: usize, missed: usize) -> String {
    let mut lcov = format!("SF:/home/runner/work/abhelm/abhelm/{file}\n");
    for line in 1..=covered {
        writeln!(lcov, "DA:{line},3").expect("a String takes writes");
    }
    for line in covered + 1..=covered + missed {
        writeln!(lcov, "DA:{line},0").expect("a String takes writes");
    }
    lcov.push_str("end_of_record\n");
    lcov
}

/// One clippy JSON warning line, as `cargo clippy --message-format=json` prints it.
fn warning() -> String {
    concat!(
        r#"{"reason":"compiler-message","message":{"level":"warning","#,
        r#""code":{"code":"clippy::doc_markdown"},"message":"item in documentation"}}"#
    )
    .to_owned()
}

/// A run's inputs, as the metrics workflow collects them, in a fixture directory.
struct Run {
    root: PathBuf,
}

impl Run {
    fn new(test: &str, tests: &[&str], lcov: &str) -> Run {
        let root = fixture(test);
        write(&root, "tests.txt", &format!("{}\n", tests.join("\n")));
        write(&root, "lcov.info", lcov);
        write(&root, "clippy.json", "");
        Run { root }
    }

    fn with(self, file: &str, contents: &str) -> Run {
        write(&self.root, file, contents);
        self
    }

    /// Runs `cargo xtask metrics <run> [--baseline <metrics.json>]`, sizing an empty tree.
    fn metrics(&self, baseline: Option<&Run>) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
        command
            .arg("metrics")
            .arg(&self.root)
            .arg("--root")
            .arg(&self.root);
        if let Some(baseline) = baseline {
            command
                .arg("--baseline")
                .arg(baseline.root.join("metrics.json"));
        }
        command.output().expect("xtask starts")
    }

    fn comment(&self) -> String {
        std::fs::read_to_string(self.root.join("comment.md")).expect("the comment is written")
    }
}

/// A `main` run with two tests and a fully covered sim.
fn main_run(test: &str) -> Run {
    let main = Run::new(
        test,
        &["xtask::smoke prints_usage", "xtask::smoke rejects_a_task"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    );
    let output = main.metrics(None);
    assert!(output.status.success(), "{output:?}");
    main
}

#[test]
fn a_removed_test_without_a_reason_fails_and_the_comment_names_it() {
    let main = main_run("drop_main");
    let pr = Run::new(
        "drop_pr",
        &["xtask::smoke prints_usage"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    );
    let output = pr.metrics(Some(&main));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let comment = pr.comment();
    assert!(comment.starts_with(MARKER), "{comment}");
    assert!(
        comment.contains("`xtask::smoke rejects_a_task`"),
        "{comment}"
    );
}

#[test]
fn a_removed_test_with_a_reason_passes_and_the_comment_gives_it() {
    let main = main_run("reason_main");
    let pr = Run::new(
        "reason_pr",
        &["xtask::smoke prints_usage"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    )
    .with(
        "pr-body.md",
        "## Summary\nMetrics drop: merged into prints_usage\n",
    );
    let output = pr.metrics(Some(&main));
    assert!(output.status.success(), "{output:?}");
    let comment = pr.comment();
    assert!(
        comment.contains("`xtask::smoke rejects_a_task`"),
        "{comment}"
    );
    assert!(comment.contains("merged into prints_usage"), "{comment}");
}

#[test]
fn coverage_in_the_sim_below_90_percent_fails() {
    let run = Run::new(
        "sim_89",
        &["sim works"],
        &record("crates/abhelm-sim/src/lib.rs", 89, 11),
    );
    let output = run.metrics(None);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(run.comment().contains("abhelm-sim"), "{}", run.comment());
}

#[test]
fn coverage_in_the_sim_at_90_percent_passes() {
    let run = Run::new(
        "sim_90",
        &["sim works"],
        &record("crates/abhelm-sim/src/lib.rs", 90, 10),
    );
    let output = run.metrics(None);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn coverage_in_storage_below_90_percent_fails() {
    let run = Run::new(
        "storage_89",
        &["storage works"],
        &record("crates/abhelm-storage/src/lib.rs", 89, 11),
    );
    let output = run.metrics(None);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        run.comment().contains("abhelm-storage"),
        "{}",
        run.comment()
    );
}

#[test]
fn low_coverage_in_a_frontend_is_only_reported() {
    let run = Run::new(
        "frontend_low",
        &["glyph works"],
        &record("frontends/abhelm-glyph/src/main.rs", 1, 9),
    );
    let output = run.metrics(None);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn changed_lines_in_the_sim_below_90_percent_fail() {
    // 95% overall, but the ten changed lines are 80% covered.
    let lcov = record("crates/abhelm-sim/src/lib.rs", 38, 2);
    let diff = concat!(
        "diff --git a/crates/abhelm-sim/src/lib.rs b/crates/abhelm-sim/src/lib.rs\n",
        "--- a/crates/abhelm-sim/src/lib.rs\n",
        "+++ b/crates/abhelm-sim/src/lib.rs\n",
        "@@ -30,0 +31,10 @@ fn advance() {\n",
    );
    let run = Run::new("changed_80", &["sim works"], &lcov).with("diff.txt", diff);
    let output = run.metrics(None);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(run.comment().contains("changed lines"), "{}", run.comment());
}

#[test]
fn a_new_clippy_warning_fails() {
    let main = main_run("warning_main");
    let pr = Run::new(
        "warning_pr",
        &["xtask::smoke prints_usage", "xtask::smoke rejects_a_task"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    )
    .with("clippy.json", &format!("{}\n", warning()));
    let output = pr.metrics(Some(&main));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(pr.comment().contains("Clippy warnings"), "{}", pr.comment());
}

/// Runs `cargo xtask metrics-comment <comments.json>`.
fn sticky(comments: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("metrics-comment")
        .arg(comments)
        .output()
        .expect("xtask starts");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

#[test]
fn unchanged_metrics_edit_the_same_comment_rather_than_add_one() {
    let main = main_run("sticky_main");
    let first = Run::new(
        "sticky_first",
        &["xtask::smoke prints_usage", "xtask::smoke rejects_a_task"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    );
    assert!(first.metrics(Some(&main)).status.success());
    let second = Run::new(
        "sticky_second",
        &["xtask::smoke prints_usage", "xtask::smoke rejects_a_task"],
        &record("crates/abhelm-sim/src/lib.rs", 10, 0),
    );
    assert!(second.metrics(Some(&main)).status.success());
    assert_eq!(first.comment(), second.comment());

    let comments = fixture("sticky_comments");
    let posted = serde_json::json!([
        {"id": 7, "body": "Looks good"},
        {"id": 42, "body": first.comment()},
    ]);
    write(&comments, "posted.json", &posted.to_string());
    assert_eq!(sticky(&comments.join("posted.json")), "42");
    write(
        &comments,
        "none.json",
        r#"[{"id": 7, "body": "Looks good"}]"#,
    );
    assert_eq!(sticky(&comments.join("none.json")), "");
}
