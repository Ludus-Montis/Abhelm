//! `abhelm-glyph capture` writes `views.json`: the perceived view at each capture moment, as
//! plain JSON the frontend maps itself (spec 0275 step 1).

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn capture(name: &str, out: &Path) {
    let _ = std::fs::remove_dir_all(out);
    let output = Command::new(env!("CARGO_BIN_EXE_abhelm-glyph"))
        .current_dir(repository_root())
        .arg("capture")
        .arg(repository_root().join(format!("scenarios/{name}.json")))
        .arg(out)
        .output()
        .expect("the binary starts");
    assert!(output.status.success(), "{output:?}");
}

fn views(out: &Path) -> String {
    std::fs::read_to_string(out.join("views.json")).expect("views.json is written")
}

#[test]
fn the_last_view_holds_the_rat_as_a_kind_that_differs_in_size() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("record_rat");
    capture("know-your-enemy-seen", &out);
    let record: serde_json::Value = serde_json::from_str(&views(&out)).expect("views.json is JSON");
    let rat = record["last"]["percepts"]
        .as_array()
        .expect("the last view's percepts")
        .iter()
        .find(|percept| percept["at"] == serde_json::json!({ "x": 18, "y": 3 }))
        .expect("a percept at (18, 3)");
    assert_eq!(rat["tier"], "kind");
    assert_eq!(rat["subject"], "rat");
    assert_eq!(rat["likeness"]["differing"], serde_json::json!(["size"]));
    assert_eq!(rat["facts"]["trait:carries_sickness"], "heard");
    assert_eq!(
        rat["description"],
        serde_json::json!({
            "identified_as": "rat",
            "descriptors": [
                { "size_comparison": "dog" },
                { "posture": "standing" },
                { "motion": "still" }
            ]
        })
    );
}

#[test]
fn no_key_the_character_does_not_hold_is_recorded() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("record_truth");
    capture("know-your-enemy-seen", &out);
    let text = views(&out);
    for truth in ["giant_rat", "giant_snake"] {
        assert!(!text.contains(truth), "{truth} leaked into views.json");
    }
}

#[test]
fn two_runs_of_a_scenario_record_the_same_bytes() {
    let (first, second) = (
        Path::new(env!("CARGO_TARGET_TMPDIR")).join("record_a"),
        Path::new(env!("CARGO_TARGET_TMPDIR")).join("record_b"),
    );
    capture("know-your-enemy-seen", &first);
    capture("know-your-enemy-seen", &second);
    assert_eq!(views(&first), views(&second));
}
