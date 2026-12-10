//! Spec 0004 step 11b, the core-tech showcase: two wolves from content on one clock.
//! `grey_wolf` repeats 1.0 s, `fiendish_wolf` 0.8 s (Decision 0044-1); they meet at 4.0 s.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use abhelm_content::{CheckedContent, CreatureId};
use abhelm_quantities::{Tick, Ticks};
use abhelm_scenario::{RunRecord, Scenario, load_content, run};
use abhelm_sim::snapshot::{TraitsRecord, WorldEventRecord};

const SHOWCASE: &str = "core-tech-two-wolves";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn showcase() -> Scenario {
    Scenario::load(&repository().join(format!("scenarios/{SHOWCASE}.json")))
        .expect("the showcase scenario loads")
}

fn content() -> CheckedContent {
    load_content(&repository().join("content")).expect("content/ loads")
}

fn on_threads(threads: usize, scenario: &Scenario) -> RunRecord {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a thread pool")
        .install(|| run(scenario, &content()).expect("the showcase runs"))
}

/// Each scenario actor's expanded traits, as its `Spawned` logged them, in scenario order.
fn spawned_traits(record: &RunRecord) -> Vec<(u64, TraitsRecord)> {
    record
        .snapshot
        .event_log
        .iter()
        .filter_map(|logged| match &logged.event {
            WorldEventRecord::Spawned { traits, .. } => Some((logged.tick, traits.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn the_showcase_interleaves_both_wolves_on_one_clock() {
    let record = run(&showcase(), &content()).expect("the showcase runs");
    let spawned = spawned_traits(&record);
    assert_eq!(spawned.len(), 2, "both wolves log Spawned");
    assert!(
        spawned.iter().all(|(tick, _)| *tick == 0),
        "Spawned at tick 0"
    );
    let expanded: TraitsRecord = [
        ("fiendish", 1),
        ("fire_affinity", 2),
        ("fire_natural_attacks", 1),
    ]
    .into_iter()
    .map(|(trait_id, level)| (trait_id.to_owned(), level))
    .collect();
    assert_eq!(
        spawned
            .iter()
            .map(|(_, traits)| traits.clone())
            .collect::<Vec<_>>(),
        vec![TraitsRecord::from([("fears_fire".to_owned(), 1)]), expanded],
        "grey_wolf lists fears_fire (spec 0137 step 12); fiendish_wolf's expand"
    );
    let ticks = |seconds: &[u64]| seconds.iter().map(|&tick| Tick(tick)).collect::<Vec<_>>();
    assert_eq!(
        record.resolutions_by_actor,
        vec![
            ticks(&[1000, 2000, 3000, 4000, 5000, 6000]),
            ticks(&[800, 1600, 2400, 3200, 4000, 4800, 5600]),
        ],
        "grey_wolf every 1.0 s, fiendish_wolf every 0.8 s, both at 4.0 s"
    );
}

#[test]
fn the_showcase_run_twice_gives_equal_digests() {
    let first = run(&showcase(), &content()).expect("the first run");
    let second = run(&showcase(), &content()).expect("the second run");
    assert_eq!(first.digest, second.digest);
}

#[test]
fn reversed_creation_order_and_thread_count_change_no_end_state() {
    let forward = on_threads(1, &showcase());
    assert_eq!(
        forward.digest,
        on_threads(4, &showcase()).digest,
        "1 against 4 threads"
    );
    let mut reversed = on_threads(4, &showcase().with_actors_reversed());
    reversed.resolutions_by_actor.reverse();
    let mut reversed_traits = spawned_traits(&reversed);
    reversed_traits.reverse();
    assert_eq!(forward.resolutions_by_actor, reversed.resolutions_by_actor);
    assert_eq!(spawned_traits(&forward), reversed_traits);
    assert_eq!(forward.snapshot.tick, reversed.snapshot.tick);
}

#[test]
fn a_changed_action_duration_in_content_fails_the_golden_snapshot() {
    // Against a copy of the golden snapshot, so a failure leaves no `.snap.new` in the tree.
    let copies = Path::new(env!("CARGO_TARGET_TMPDIR")).join("showcase_golden_copies");
    std::fs::create_dir_all(&copies).expect("the copy directory");
    let snap = format!("golden__{SHOWCASE}.snap");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/snapshots")
            .join(&snap),
        copies.join(&snap),
    )
    .expect("the copy");
    let mut changed = content();
    changed
        .creatures
        .get_mut(&CreatureId("grey_wolf".to_owned()))
        .expect("grey_wolf in content")
        .recovery = Ticks(700);
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(&copies);
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| {
        let golden = |content: &CheckedContent| {
            let record = run(&showcase(), content).expect("the showcase runs");
            insta::assert_json_snapshot!(format!("golden__{SHOWCASE}"), record.snapshot);
        };
        golden(&content());
        let failed = catch_unwind(AssertUnwindSafe(|| golden(&changed)));
        assert!(
            failed.is_err(),
            "a changed duration fails the golden snapshot"
        );
    });
}
