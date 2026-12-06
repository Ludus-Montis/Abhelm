//! Smoke test: the task runner lists its tasks and rejects an unknown one.

use std::process::Command;

fn xtask(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("xtask starts")
}

#[test]
fn xtask_without_a_task_prints_usage() {
    let output = xtask(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("usage: cargo xtask"),
        "{output:?}"
    );
}

#[test]
fn xtask_rejects_an_unknown_task() {
    let output = xtask(&["no-such-task"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}
