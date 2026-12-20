//! Spec 0137 step 10, the showcase: three creatures, three kinds of knowing. A character
//! who knows wolves, half-knows rats and has only heard of reptiles looks at a grey wolf, a
//! giant rat and a giant snake. What each is shown as comes from knowledge, never truth.

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::{Path, PathBuf};

use abhelm_api::{
    Aspect, Command, Descriptor, IdentificationTier, Motion, PerceivedElement, PerceivedView,
    Percept, Posture, Recognised, SizeComparison, StopCondition, SubjectId, Ticks, TrustMark,
};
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
        .filter(|percept| !percept.is_self)
        .map(|percept| (percept.recognised.tier, percept.recognised.subject.clone()))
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

fn percept_of(view: &PerceivedView, subject: &str) -> Percept {
    view.percepts
        .iter()
        .find(|percept| percept.recognised.subject == Some(SubjectId::from(subject)))
        .cloned()
        .expect("a percept for the subject")
}

#[test]
fn the_wolf_reads_as_its_kind_with_its_held_trait_confirmed() {
    let view = view(&showcase());
    let wolf = percept_of(&view, "grey_wolf");
    assert_eq!(wolf.recognised.likeness, None, "an exact kind");
    assert_eq!(
        wolf.recognised.facts.get(&Aspect::Part("leg".into())),
        Some(&TrustMark::Confirmed)
    );
    assert_eq!(
        wolf.recognised.facts.get(&Aspect::Part("heart".into())),
        None,
        "an unheld, unperceived aspect is not shown"
    );
    assert_eq!(
        wolf.recognised
            .facts
            .get(&Aspect::Trait("fears_fire".into())),
        Some(&TrustMark::Confirmed),
        "a held trait of the wolf (step 12)"
    );
}

/// A living body's descriptors: its size by comparison with `nearest`, standing still.
fn standing_still_the_size_of(nearest: &str) -> [Descriptor; 3] {
    [
        Descriptor::SizeComparison(SizeComparison {
            nearest: SubjectId::from(nearest),
        }),
        Descriptor::Posture(Posture::Standing),
        Descriptor::Motion(Motion::Still),
    ]
}

#[test]
fn the_view_matches_the_target_view() {
    let view = view(&showcase());
    let marks = |recognised: &Recognised| -> Vec<TrustMark> {
        recognised.facts.values().copied().collect()
    };

    let rat = &percept_of(&view, "rat").recognised;
    let likeness = rat.likeness.as_ref().expect("a likeness of a rat");
    assert_eq!(likeness.differing, [PerceivedElement::Size].into());
    assert_eq!(
        rat.description.descriptors,
        standing_still_the_size_of("dog")
    );
    assert_eq!(
        rat.facts.get(&Aspect::Trait("carries_sickness".into())),
        Some(&TrustMark::Heard)
    );

    let snake = &percept_of(&view, "reptile").recognised;
    assert_eq!(snake.tier, IdentificationTier::Category);
    assert_eq!(snake.likeness, None);
    assert_eq!(
        snake.description.descriptors,
        standing_still_the_size_of("human")
    );
    assert_eq!(
        snake.facts,
        [(Aspect::Trait("scaled".into()), TrustMark::Visible)].into(),
        "scaled is seen, nothing else is shown"
    );
    assert_eq!(
        rat.facts.get(&Aspect::Trait("furred".into())),
        Some(&TrustMark::Visible)
    );
    assert!(
        !marks(rat).contains(&TrustMark::Open) && !marks(snake).contains(&TrustMark::Open),
        "nothing is open until #282"
    );
}
