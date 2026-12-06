//! Smoke test: the binary builds and runs to a clean exit.

use std::process::Command;

#[test]
fn headless_runs_and_exits_cleanly() {
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-headless"))
        .output()
        .expect("the binary starts");
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("abhelm-headless"),
        "{output:?}"
    );
}
