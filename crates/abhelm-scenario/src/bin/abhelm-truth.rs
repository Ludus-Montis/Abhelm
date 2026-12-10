//! The scenario runner's truth command (spec 0275 step 4, Decision 0275-3), built only with
//! the `showcase-truth` feature:
//!
//! `abhelm-truth <scenario.json> <capture.json> <truth.json>` loads `content/` (from the
//! working directory), replays the scenario to each clock moment the glyph capture's
//! `capture.json` names, and writes `truth.json`: each percept there beside what it is in
//! truth. For review and debugging only; no frontend runs it.

#![expect(
    clippy::print_stderr,
    reason = "a command line tool reports its failure on stderr"
)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_api::Tick;
use abhelm_scenario::{Scenario, ScenarioError, load_content, truth};
use serde_json::Value;

/// The clock moments a capture names; the inspect ones show the `last` view.
const MOMENTS: [&str; 4] = ["first", "key", "midpoint", "last"];

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [scenario, capture, out] = arguments.as_slice() else {
        eprintln!("usage: abhelm-truth <scenario.json> <capture.json> <truth.json>");
        return ExitCode::from(2);
    };
    match write(scenario, capture, out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", scenario.display());
            ExitCode::FAILURE
        }
    }
}

fn write(scenario: &Path, capture: &Path, out: &Path) -> Result<(), ScenarioError> {
    let scenario = Scenario::load(scenario)?;
    let capture: Value =
        serde_json::from_str(&std::fs::read_to_string(capture).map_err(ScenarioError::Io)?)
            .map_err(ScenarioError::Json)?;
    let content = load_content(Path::new("content"))?;
    let written = truth(&scenario, &content, &moment_ticks(&capture))?;
    let text = serde_json::to_string_pretty(&written).map_err(ScenarioError::Json)?;
    std::fs::write(out, text + "\n").map_err(ScenarioError::Io)
}

/// Each clock moment's tick: its screen's index times the ticks per screen, the last screen
/// on the last tick (the glyph capture's `screen_ticks`). A null moment has no tick.
fn moment_ticks(capture: &Value) -> Vec<(String, Tick)> {
    let field = |key: &str| capture.get(key).and_then(Value::as_u64);
    let (per_screen, last) = (field("ticks_per_screen"), field("last_tick"));
    MOMENTS
        .iter()
        .filter_map(|moment| {
            let screen = capture.get("moments")?.get(moment)?.as_u64()?;
            let tick = screen.saturating_mul(per_screen?).min(last?);
            Some(((*moment).to_owned(), Tick(tick)))
        })
        .collect()
}
