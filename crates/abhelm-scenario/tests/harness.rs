//! The run harness (spec 0003 step 6): a scenario run twice digests the same, and reversing
//! its actors' creation order changes no actor's outcome.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::{Path, PathBuf};

use abhelm_scenario::{Scenario, load_content, run};

/// Every scenario under the repository's `scenarios/`, with its file name.
fn scenarios() -> Vec<(String, Scenario)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("scenarios/ is read")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "scenarios/ holds a scenario");
    paths
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            (name, Scenario::load(&path).expect("the scenario loads"))
        })
        .collect()
}

/// Everything under the repository's `content/`.
fn content() -> abhelm_content::CheckedContent {
    load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"))
        .expect("content/ loads")
}

#[test]
fn a_scenario_run_twice_gives_equal_digests() {
    for (name, scenario) in scenarios() {
        let first = run(&scenario, &content()).expect("the first run");
        let second = run(&scenario, &content()).expect("the second run");
        assert_eq!(first.digest, second.digest, "{name}");
        assert!(
            !first.snapshot.event_log.is_empty(),
            "{name} resolved actions"
        );
    }
}

#[test]
fn reversing_creation_order_changes_no_actors_resolutions() {
    for (name, scenario) in scenarios() {
        let forward = run(&scenario, &content()).expect("the run in file order");
        let mut reversed =
            run(&scenario.with_actors_reversed(), &content()).expect("the reversed run");
        reversed.resolutions_by_actor.reverse();
        assert_eq!(
            forward.resolutions_by_actor, reversed.resolutions_by_actor,
            "{name}"
        );
        assert!(
            forward
                .resolutions_by_actor
                .iter()
                .all(|ticks| !ticks.is_empty()),
            "{name}: every actor resolved"
        );
    }
}
