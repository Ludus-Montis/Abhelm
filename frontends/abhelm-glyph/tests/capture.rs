//! `abhelm-glyph capture <scenario> <out>` plays a scenario through the glyph renderer and
//! writes one screen picture per step of the clock, plus `capture.json` naming the moments
//! the showcase cuts its stills at (spec 0003 step 7a).

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn capture(out: &Path) -> std::process::Output {
    let _ = std::fs::remove_dir_all(out);
    // From the repository root, where `content/` is, as under `cargo run`.
    Command::new(env!("CARGO_BIN_EXE_abhelm-glyph"))
        .current_dir(repository_root())
        .arg("capture")
        .arg(repository_root().join("scenarios/core-tech-two-wolves.json"))
        .arg(out)
        .output()
        .expect("the binary starts")
}

#[test]
fn capture_writes_a_screen_per_clock_step_and_the_moments() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("glyph_capture");
    let output = capture(&out);
    assert!(output.status.success(), "{output:?}");

    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out.join("capture.json")).expect("capture.json is written"),
    )
    .expect("capture.json is JSON");
    assert_eq!(record["scenario"], "core-tech-two-wolves");
    assert_eq!(record["last_tick"], 6000);
    let screens = record["screens"].as_u64().expect("a screen count");
    // 6000 ticks at 33 a screen (about 30 screens a second of play), plus the first.
    assert_eq!(screens, 6000_u64.div_ceil(33) + 1);
    for index in [0, screens - 1] {
        let picture = std::fs::read(out.join(format!("screen{index:08}.ppm")))
            .expect("every screen is written");
        assert!(
            picture.starts_with(b"P6\n1280 720\n255\n"),
            "a 1280x720 binary PPM"
        );
    }
    assert!(!out.join(format!("screen{screens:08}.ppm")).exists());

    let moments = &record["moments"];
    assert_eq!(moments["first"], 0);
    assert_eq!(moments["midpoint"], screens / 2);
    assert_eq!(moments["last"], screens - 1);
    // The script's last command is given at tick 0.
    assert_eq!(moments["key"], 0);
}

#[test]
fn the_last_screen_shows_the_clock_and_why_the_advance_stopped() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("glyph_capture_text");
    let output = capture(&out);
    assert!(output.status.success(), "{output:?}");
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out.join("capture.json")).expect("capture.json is written"),
    )
    .expect("capture.json is JSON");
    let last = record["last_screen"]
        .as_str()
        .expect("the last screen's text");
    assert!(last.contains("tick 6000"), "{last}");
    assert!(last.contains("stopped: tick reached"), "{last}");
}

#[test]
fn capture_of_a_missing_scenario_fails_and_names_it() {
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-glyph"))
        .current_dir(repository_root())
        .args(["capture", "scenarios/no-such.json", "target/no-such"])
        .output()
        .expect("the binary starts");
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("no-such.json"),
        "{output:?}"
    );
}
