//! What perception needs beyond the sim, built from content and the scenario (spec 0137
//! step 8): the trait registry, every subject as content describes it, each ground's traits
//! (Decision 0341-4) and the controlled character's sight range. Only a launcher can build it: the sim doesn't depend on content.

use abhelm_content::{CheckedClassification, CheckedContent, CheckedCreature};
use abhelm_perception::recognise::{Grounds, Subject, Subjects};
use abhelm_perception::sim_port::Perception;
use abhelm_quantities::Length;
use abhelm_sim::body::PartKindId;
use abhelm_sim::mind::SubjectId;
use abhelm_sim::space::GroundId;

use crate::body_copy::copied_body;
use crate::scenario::Scenario;

/// How `scenario`'s controlled character perceives the world `content` describes.
pub(crate) fn perception(scenario: &Scenario, content: &CheckedContent) -> Perception {
    Perception {
        registry: content.traits.clone(),
        subjects: subjects(content),
        grounds: grounds(content),
        sight_range: Length(scenario.character.sight_range),
    }
}

/// Each ground's traits, by the key a tile holds.
fn grounds(content: &CheckedContent) -> Grounds {
    content
        .grounds
        .iter()
        .map(|(id, ground)| (GroundId(id.0.clone()), ground.traits.clone()))
        .collect()
}

/// Every creature as a kind, every classification and every ground, by its key. Bounded by the content's
/// entries; built once, when the sim is put behind the port.
fn subjects(content: &CheckedContent) -> Subjects {
    let kinds = content
        .creatures
        .iter()
        .filter_map(|(id, creature)| Some((SubjectId(id.0.clone()), kind(creature, content)?)));
    let classifications = content
        .classifications
        .iter()
        .map(|(id, classification)| (SubjectId(id.0.clone()), category(classification)));
    let grounds = content.grounds.iter().map(|(id, ground)| {
        let traits = ground.traits.clone();
        (SubjectId(id.0.clone()), Subject::Ground { traits })
    });
    kinds.chain(classifications).chain(grounds).collect()
}

/// A creature kind: its traits expanded and the body it spawns with. None only for a trait
/// that isn't registered, which the load refuses.
fn kind(creature: &CheckedCreature, content: &CheckedContent) -> Option<Subject> {
    let expanded = content.traits.expand(creature.traits.clone()).ok()?;
    Some(Subject::Kind {
        traits: expanded.into_keys().collect(),
        body: copied_body(creature, content).unwrap_or_default(),
    })
}

fn category(classification: &CheckedClassification) -> Subject {
    Subject::Classification {
        traits: classification.traits.clone(),
        parts: classification
            .parts
            .iter()
            .map(|(kind, count)| (PartKindId::from(kind.key()), *count))
            .collect(),
    }
}
