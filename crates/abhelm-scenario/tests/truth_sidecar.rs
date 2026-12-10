//! Spec 0275 step 4, the truth sidecar (Decision 0275-3): what each percept of a capture is
//! in truth, written beside it for review only. Built only with `showcase-truth`, which
//! only the scenario runner's `abhelm-truth` command enables.

#![cfg(feature = "showcase-truth")]
#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::{Path, PathBuf};

use abhelm_api::Tick;
use abhelm_content::CheckedContent;
use abhelm_scenario::{Scenario, truth};
use serde_json::{Value, json};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn content() -> CheckedContent {
    abhelm_scenario::load_content(&repository().join("content")).expect("content/ loads")
}

fn showcase() -> Scenario {
    Scenario::load(&repository().join("scenarios/know-your-enemy-seen.json"))
        .expect("the showcase scenario loads")
}

/// The capture moments of `know-your-enemy-seen`: its first, midpoint and last screens.
fn moments() -> Vec<(String, Tick)> {
    [("first", 0), ("midpoint", 528), ("last", 1000)]
        .into_iter()
        .map(|(moment, tick)| (moment.to_owned(), Tick(tick)))
        .collect()
}

fn written(scenario: &Scenario) -> Value {
    truth(scenario, &content(), &moments()).expect("its truth is written")
}

#[test]
fn the_rat_is_a_giant_rat_whose_fur_sight_reveals() {
    let written = written(&showcase());

    let percepts = written["moments"]["last"]["percepts"]
        .as_array()
        .expect("the last moment lists its percepts");
    let rat = percepts
        .iter()
        .find(|percept| percept["at"] == json!({ "x": 18, "y": 3 }))
        .expect("a percept at (18, 3)");
    let truth = &rat["truth"];
    assert_eq!(truth["kind"], "giant_rat");
    let traits = truth["traits"].as_array().expect("its traits");
    assert!(traits.contains(&json!("furred")), "traits: {traits:?}");
    assert!(
        traits.contains(&json!("carries_sickness")),
        "traits: {traits:?}"
    );
    let seen = truth["seen"].as_array().expect("what sight reveals");
    assert!(seen.contains(&json!("trait:furred")), "seen: {seen:?}");
    assert!(
        !seen.contains(&json!("trait:carries_sickness")),
        "sickness is not seen: {seen:?}"
    );
    assert_eq!(rat["subject"], "rat", "belief stands beside truth");
}

#[test]
fn reversed_spawn_order_writes_the_same_truth() {
    let forward = written(&showcase());
    let reversed = written(&showcase().with_actors_reversed());

    assert_eq!(forward, reversed);
}
