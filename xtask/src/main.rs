//! Project tasks and checks, run as `cargo xtask <task>`.
//!
//! No tasks yet: spec 0003 step 2 adds the architecture checks.

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <task>\n\nNo tasks yet.";

fn main() -> ExitCode {
    match std::env::args().nth(1) {
        None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(task) => {
            eprintln!("unknown task: {task}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
