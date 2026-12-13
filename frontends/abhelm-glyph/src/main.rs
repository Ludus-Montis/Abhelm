//! The glyph frontend: a terminal view of what the character believes.
//!
//! It sees the world only through [`abhelm_api`]. `abhelm-glyph capture <scenario> <out>`
//! plays a scenario through the glyph renderer into screen pictures and `capture.json`, for
//! the showcase (spec 0003 step 7). `content/` is found beside the executable, else in the
//! working directory.
//!
//! This file is the binary's root, the one place a frontend may name its launcher,
//! [`abhelm_scenario`], which builds the sim behind the port (Decision 0026-1). The rest of
//! the frontend (`capture`, `screen`, `raster`) sees only `abhelm-api` (`xtask arch-check`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_api::Tick;
use abhelm_scenario::{Scenario, load_content, running_content_root, start};

use abhelm_glyph::capture::{CaptureRequest, capture};

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    match arguments.as_slice() {
        [verb, scenario, out] if verb.as_os_str() == "capture" => run_capture(scenario, out),
        [] => {
            println!(
                "abhelm-glyph {}: nothing to show yet; `capture <scenario> <out>` records one",
                env!("CARGO_PKG_VERSION")
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: abhelm-glyph [capture <scenario.json> <out directory>]");
            ExitCode::from(2)
        }
    }
}

/// Loads the scenario and content, starts the sim behind the port and captures the run.
fn run_capture(scenario_path: &Path, out: &Path) -> ExitCode {
    let name = scenario_path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let result = Scenario::load(scenario_path)
        .and_then(|scenario| {
            let content = load_content(&running_content_root()?)?;
            let script = scenario.command_script()?;
            Ok((start(&scenario, &content)?, scenario, script))
        })
        .map_err(|error| error.to_string())
        .and_then(|(mut port, scenario, script)| {
            let request = CaptureRequest {
                scenario_name: &name,
                seed: scenario.seed,
                script: &script,
                last_tick: Tick(scenario.last_tick),
            };
            capture(port.as_mut(), &request, out).map_err(|error| error.to_string())
        });
    match result {
        Ok(()) => {
            println!(
                "{}: captured into {}",
                scenario_path.display(),
                out.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", scenario_path.display());
            ExitCode::FAILURE
        }
    }
}
