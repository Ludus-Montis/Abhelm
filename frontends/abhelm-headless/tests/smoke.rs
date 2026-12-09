//! `abhelm-headless <scenario> [out]` runs a scenario to its end and writes the end
//! snapshot, the event log and the digest (spec 0003 step 6).

use std::path::Path;
use std::process::Command;

#[test]
fn headless_runs_a_scenario_and_writes_its_record() {
    let scenario =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios/core-tech-two-wolves.json");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("headless_record");
    let _ = std::fs::remove_dir_all(&out);
    // From the repository root, where `content/` is, as under `cargo run`.
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-headless"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .arg(&scenario)
        .arg(&out)
        .output()
        .expect("the binary starts");
    assert!(output.status.success(), "{output:?}");
    let digest = std::fs::read_to_string(out.join("digest.txt")).expect("the digest");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains(digest.trim()),
        "{output:?}"
    );
    for file in ["snapshot.json", "event-log.json"] {
        assert!(out.join(file).is_file(), "{file} is written");
    }
}

#[test]
fn headless_without_a_scenario_exits_with_usage() {
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-headless"))
        .output()
        .expect("the binary starts");
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("usage: abhelm-headless"),
        "{output:?}"
    );
}
