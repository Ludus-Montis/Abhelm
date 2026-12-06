//! Project tasks and checks, run as `cargo xtask <task>`.

mod banned_names;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>

Tasks:
  banned-names [root]  fail on an item or file with a generic name (Decision 0009-1)";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("banned-names") => run_banned_names(&args.next().map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."),
            PathBuf::from,
        )),
        Some(task) => {
            eprintln!("unknown task: {task}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run_banned_names(root: &Path) -> ExitCode {
    match banned_names::check(root) {
        Ok(violations) if violations.is_empty() => ExitCode::SUCCESS,
        Ok(violations) => {
            for violation in &violations {
                println!(
                    "{}:{}: `{}` is a banned name (docs/reference/glossary.md)",
                    violation
                        .path
                        .strip_prefix(root)
                        .unwrap_or(&violation.path)
                        .display(),
                    violation.line,
                    violation.name
                );
            }
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("banned-names: {error}");
            ExitCode::from(2)
        }
    }
}
