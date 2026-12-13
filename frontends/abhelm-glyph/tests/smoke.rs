//! Smoke test: the binary builds and runs to a clean exit.

use std::process::Command;

#[test]
fn glyph_runs_and_exits_cleanly() {
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-glyph"))
        .output()
        .expect("the binary starts");
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("abhelm-glyph"),
        "{output:?}"
    );
}

#[test]
fn play_runs_the_loop_on_a_scripted_key_stream_ending_in_q() {
    use std::io::Write;
    use std::process::Stdio;
    let scenario = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scenarios/walk-target-slay.json"
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_abhelm-glyph"))
        .args(["play", scenario])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"llq")
        .expect("keys");
    let output = child.wait_with_output().expect("it exits");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(text.matches("tick ").count(), 3, "{text}");
}
