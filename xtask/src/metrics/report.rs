//! The comparison with the baseline and the sticky comment that reports it.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::coverage::{self, THRESHOLD};
use super::{Change, DROP_REASON, MARKER, Metrics};

/// How one metric stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    Pass,
    /// Worse, or under the threshold, where the threshold isn't enforced (Decision 0093-1).
    Reported,
    /// Worse than `main`: fails unless the PR gives a reason.
    Regressed,
    /// Under the threshold in an enforced crate: always fails.
    BelowThreshold,
}

struct Row {
    metric: String,
    baseline: String,
    run: String,
    standing: Standing,
}

/// One run compared with the baseline.
pub struct Report {
    rows: Vec<Row>,
    removed: Vec<String>,
    reason: Option<String>,
}

fn worse(regressed: bool) -> Standing {
    if regressed {
        Standing::Regressed
    } else {
        Standing::Pass
    }
}

impl Report {
    pub fn new(run: &Metrics, baseline: Option<&Metrics>, change: &Change) -> Report {
        let removed: Vec<String> = baseline
            .map(|baseline| baseline.tests.difference(&run.tests).cloned().collect())
            .unwrap_or_default();
        let shown = |value: Option<String>| value.unwrap_or_else(|| "–".to_owned());
        let mut rows = vec![Row {
            metric: "Tests".to_owned(),
            baseline: shown(baseline.map(|baseline| baseline.tests.len().to_string())),
            run: run.tests.len().to_string(),
            standing: worse(!removed.is_empty()),
        }];
        rows.extend(coverage_rows(run, baseline));
        if let Some(changed) = change.changed {
            rows.push(Row {
                metric: "Coverage of changed lines (sim, storage, perception, api)".to_owned(),
                baseline: "–".to_owned(),
                run: changed.to_string(),
                standing: if changed.meets_threshold() {
                    Standing::Pass
                } else {
                    Standing::BelowThreshold
                },
            });
        }
        for (metric, count, baseline_count) in [
            (
                "Clippy warnings",
                run.warnings,
                baseline.map(|b| b.warnings),
            ),
            (
                "Files over 300 lines",
                run.long_files,
                baseline.map(|b| b.long_files),
            ),
        ] {
            rows.push(Row {
                metric: metric.to_owned(),
                baseline: shown(baseline_count.map(|count| count.to_string())),
                run: count.to_string(),
                standing: worse(baseline_count.is_some_and(|baseline| count > baseline)),
            });
        }
        Report {
            rows,
            removed,
            reason: change.reason.clone(),
        }
    }

    fn any(&self, standing: Standing) -> bool {
        self.rows.iter().any(|row| row.standing == standing)
    }

    /// No metric under an enforced threshold, and no regression without a reason.
    pub fn passes(&self) -> bool {
        !self.any(Standing::BelowThreshold)
            && (self.reason.is_some() || !self.any(Standing::Regressed))
    }

    /// The sticky comment, Markdown, starting with the marker. The same metrics give the
    /// same text.
    pub fn render(&self) -> String {
        let mut text = format!("{MARKER}\n## Gate 1 metrics\n\n");
        text.push_str("| Metric | `main` | This PR | |\n|---|---|---|---|\n");
        for row in &self.rows {
            let standing = match row.standing {
                Standing::Pass => "pass",
                Standing::Reported => "reported",
                Standing::Regressed if self.reason.is_some() => "regression, reason given",
                Standing::Regressed => "**regression**",
                Standing::BelowThreshold => "**below the threshold**",
            };
            let _ = writeln!(
                text,
                "| {} | {} | {} | {standing} |",
                row.metric, row.baseline, row.run
            );
        }
        if !self.removed.is_empty() {
            text.push_str("\nRemoved tests:\n");
            for test in &self.removed {
                let _ = writeln!(text, "- `{test}`");
            }
        }
        if let Some(reason) = &self.reason {
            let _ = writeln!(text, "\nReason given: {reason}");
        }
        text.push('\n');
        text.push_str(if self.passes() {
            "Gate 1 passes.\n"
        } else {
            "**Gate 1 fails.**\n"
        });
        let _ = writeln!(
            text,
            "\nA regression passes with a `{DROP_REASON} <reason>` line in the PR body. \
             Coverage under {THRESHOLD}% in the sim, storage, perception and api crates always fails; \
             the threshold changes only by a Decision (0093-1)."
        );
        text
    }
}

/// A row per crate with coverage in the run or the baseline.
fn coverage_rows(run: &Metrics, baseline: Option<&Metrics>) -> Vec<Row> {
    let mut directories: BTreeSet<&String> = run.coverage.keys().collect();
    directories.extend(
        baseline
            .into_iter()
            .flat_map(|baseline| baseline.coverage.keys()),
    );
    directories
        .into_iter()
        .map(|directory| {
            let current = run.coverage.get(directory).copied().unwrap_or_default();
            let before = baseline.and_then(|baseline| baseline.coverage.get(directory).copied());
            let enforced = coverage::enforced(directory);
            let regressed = before.is_some_and(|before| current.below(before));
            let standing = match (enforced, current.meets_threshold(), regressed) {
                (true, false, _) => Standing::BelowThreshold,
                (true, true, regressed) => worse(regressed),
                (false, true, false) => Standing::Pass,
                (false, _, _) => Standing::Reported,
            };
            Row {
                metric: format!("Coverage of `{directory}`"),
                baseline: before.map_or_else(|| "–".to_owned(), |before| before.to_string()),
                run: current.to_string(),
                standing,
            }
        })
        .collect()
}
