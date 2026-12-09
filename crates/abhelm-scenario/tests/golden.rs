//! Golden runs (spec 0003 step 6): each scenario's end snapshot is pinned with `insta`, and a
//! changed outcome fails the snapshot and shows the diff.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use abhelm_scenario::{Scenario, ScenarioActor, load_content, run};

fn scenarios() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios")
}

/// Asserts `scenario`'s end snapshot against the golden snapshot `name`.
fn assert_golden(name: &str, scenario: &Scenario) {
    let record = run(scenario, &content()).expect("the scenario runs");
    insta::assert_json_snapshot!(name, record.snapshot);
}

/// Everything under the repository's `content/`.
fn content() -> abhelm_content::CheckedContent {
    load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"))
        .expect("content/ loads")
}

#[test]
fn every_scenario_matches_its_golden_run() {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(scenarios())
        .expect("scenarios/ is read")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "scenarios/ holds a scenario");
    for path in paths {
        let name = path
            .file_stem()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        assert_golden(&name, &Scenario::load(&path).expect("the scenario loads"));
    }
}

#[test]
fn a_changed_outcome_fails_the_golden_run() {
    // Against a copy of the golden snapshot, so a failure leaves no `.snap.new` in the tree.
    let copies = Path::new(env!("CARGO_TARGET_TMPDIR")).join("golden_copies");
    std::fs::create_dir_all(&copies).expect("the copy directory");
    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots/golden__core-tech-two-wolves.snap");
    std::fs::copy(golden, copies.join("golden__core-tech-two-wolves.snap")).expect("the copy");
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(&copies);
    let unchanged = Scenario::load(&scenarios().join("core-tech-two-wolves.json")).expect("loads");
    let mut changed = unchanged.clone();
    changed.actors.push(ScenarioActor {
        creature: abhelm_content::CreatureId("grey_wolf".to_owned()),
        position: abhelm_scenario::ScenarioPosition { x: 1, y: 0 },
    });
    settings.bind(|| {
        assert_golden("core-tech-two-wolves", &unchanged);
        let failed = catch_unwind(AssertUnwindSafe(|| {
            assert_golden("core-tech-two-wolves", &changed);
        }));
        assert!(failed.is_err(), "a changed outcome fails the golden run");
    });
}
