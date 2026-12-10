//! Spec 0137 step 10, the showcase: three creatures, three kinds of knowing. A character
//! who knows wolves, half-knows rats and has only heard of reptiles looks at a grey wolf, a
//! giant rat and a giant snake. What each is shown as comes from knowledge, never truth.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::{Path, PathBuf};

use abhelm_api::{Command, IdentificationTier, PerceivedView, StopCondition, SubjectId, Ticks};
use abhelm_content::CheckedContent;
use abhelm_scenario::{Scenario, run, start};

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

fn view(scenario: &Scenario) -> PerceivedView {
    let mut port = start(scenario, &content()).expect("starts");
    port.advance(vec![Command::Wait(Ticks(10))], StopCondition::NeedsDecision)
        .expect("advances")
        .perceived
}

#[test]
fn each_creature_reads_at_the_tier_the_character_knows_it() {
    let view = view(&showcase());

    let mut seen: Vec<(IdentificationTier, Option<SubjectId>)> = view
        .percepts
        .iter()
        .map(|percept| (percept.tier, percept.subject.clone()))
        .collect();
    seen.sort_by_key(|(_, subject)| subject.clone());
    assert_eq!(
        seen,
        vec![
            (IdentificationTier::Kind, Some(SubjectId::from("grey_wolf"))),
            (IdentificationTier::Kind, Some(SubjectId::from("rat"))),
            (
                IdentificationTier::Category,
                Some(SubjectId::from("reptile"))
            ),
        ],
        "{:?}",
        view.percepts
    );
}

#[test]
fn keys_the_character_does_not_hold_appear_nowhere_in_the_view() {
    let text = format!("{:?}", view(&showcase()));

    assert!(!text.contains("giant_rat"), "{text}");
    assert!(!text.contains("giant_snake"), "{text}");
}

#[test]
fn reversed_spawn_order_gives_the_same_view() {
    let scenario = showcase();
    let mut reversed = scenario.clone();
    reversed.actors.reverse();

    assert_eq!(view(&scenario), view(&reversed));
}

#[test]
fn the_showcase_runs_to_the_same_digest_twice() {
    let scenario = showcase();

    let (first, second) = (
        run(&scenario, &content()).expect("runs").digest_hex(),
        run(&scenario, &content()).expect("runs").digest_hex(),
    );

    assert_eq!(first, second);
}
