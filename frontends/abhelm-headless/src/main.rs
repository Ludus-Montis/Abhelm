//! Runs the simulation without a view, for scenarios and replays.
//!
//! `abhelm-headless <scenario> [out]` loads `content/` (beside the executable, else in the working
//! directory: the repository root under `cargo run`), runs a scenario to its last tick and writes its run
//! record (end snapshot, event log, digest) into `out`, by default
//! `target/scenarios/<scenario name>/`, then prints the digest.
//!
//! This file is the binary's root, the one place a frontend may name its launcher,
//! [`abhelm_scenario`], which builds the sim behind the port (Decision 0026-1). The rest of
//! a frontend sees only `abhelm-api` (`xtask arch-check`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_scenario::{Scenario, load_content, run, running_content_root};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let Some(scenario) = arguments.next() else {
        eprintln!("usage: abhelm-headless <scenario.json> [out directory]");
        return ExitCode::from(2);
    };
    let out = arguments.next().unwrap_or_else(|| default_out(&scenario));
    let record = Scenario::load(&scenario).and_then(|loaded| {
        let content = load_content(&running_content_root()?)?;
        run(&loaded, &content)
    });
    match record.and_then(|record| record.write(&out).map(|()| record)) {
        Ok(record) => {
            println!(
                "{}: digest {} ({})",
                scenario.display(),
                record.digest_hex(),
                out.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", scenario.display());
            ExitCode::FAILURE
        }
    }
}

/// `target/scenarios/<scenario name>/`.
fn default_out(scenario: &Path) -> PathBuf {
    let name = scenario.file_stem().unwrap_or(scenario.as_os_str());
    Path::new("target/scenarios").join(name)
}
