//! The run harness (spec 0003 step 6): a scenario run twice digests the same, and reversing
//! its actors' creation order changes no actor's outcome.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::{Path, PathBuf};

use abhelm_quantities::Tick;
use abhelm_scenario::{Scenario, run};

/// A scenario file under the repository's `scenarios/`.
fn scenario(name: &str) -> Scenario {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scenarios")
        .join(name);
    Scenario::load(&path).expect("the scenario loads")
}

#[test]
fn a_scenario_run_twice_gives_equal_digests() {
    let scenario = scenario("two-waiting-actors.json");
    let first = run(&scenario).expect("the first run");
    let second = run(&scenario).expect("the second run");
    assert_eq!(first.digest, second.digest);
    assert!(
        !first.snapshot.event_log.is_empty(),
        "the run resolved actions"
    );
}

#[test]
fn reversing_creation_order_changes_no_actors_resolutions() {
    let scenario = scenario("two-waiting-actors.json");
    let forward = run(&scenario).expect("the run in file order");
    let mut reversed = run(&scenario.with_actors_reversed()).expect("the reversed run");
    reversed.resolutions_by_actor.reverse();
    assert_eq!(forward.resolutions_by_actor, reversed.resolutions_by_actor);
    assert_eq!(
        forward
            .resolutions_by_actor
            .first()
            .and_then(|ticks| ticks.first()),
        Some(&Tick(1200)),
        "the first actor resolves every 1.2 s"
    );
}
