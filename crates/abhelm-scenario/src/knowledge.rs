//! A scenario's `knowledge`: the controlled character's held facts, seeded (Decision 0137-5).
//! Each fact names a subject (a creature, a classification or a ground, by content key), what it is
//! about (`"recognition"`, `{ "trait": key }` or `{ "part": kind }`) and its evidence.

use std::fmt;

use abhelm_content::{CheckedContent, ClassificationId, CreatureId, GroundId, PartKind, TraitId};
use abhelm_sim::mind::{Aspect, Evidence, HeldFact, Knowledge, PartKindId, SubjectId};
use serde::Deserialize;

/// One held fact as a scenario writes it.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScenarioFact {
    /// The creature, classification or ground it is about, by content key.
    pub subject: String,
    /// The facet of the subject it is about.
    pub about: ScenarioAspect,
    /// How the character came by it.
    pub evidence: ScenarioEvidence,
}

/// What a scenario's fact is about.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ScenarioAspect {
    /// What the subject looks like.
    Recognition,
    /// A trait the subject has, by key.
    Trait(TraitId),
    /// A body part kind the subject has (`leg`, `tail`).
    Part(String),
}

/// A scenario's fact's evidence.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioEvidence {
    /// Told or read.
    Heard,
    /// Seen.
    Seen,
}

/// The knowledge `facts` seed, each checked against `content`.
///
/// # Errors
/// [`KnowledgeError`], for the first fact that names something content doesn't hold.
pub(crate) fn seeded_knowledge(
    facts: &[ScenarioFact],
    content: &CheckedContent,
) -> Result<Knowledge, KnowledgeError> {
    let held = facts
        .iter()
        .map(|fact| held_fact(fact, content))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Knowledge::from_facts(held))
}

fn held_fact(fact: &ScenarioFact, content: &CheckedContent) -> Result<HeldFact, KnowledgeError> {
    let creature = content
        .creatures
        .contains_key(&CreatureId(fact.subject.clone()));
    let classification = content
        .classifications
        .contains_key(&ClassificationId(fact.subject.clone()));
    let ground = content
        .grounds
        .contains_key(&GroundId(fact.subject.clone()));
    if !creature && !classification && !ground {
        return Err(KnowledgeError::UnknownSubject(fact.subject.clone()));
    }
    Ok(HeldFact {
        subject: SubjectId(fact.subject.clone()),
        aspect: aspect(&fact.about, content)?,
        evidence: match fact.evidence {
            ScenarioEvidence::Heard => Evidence::Heard,
            ScenarioEvidence::Seen => Evidence::Seen,
        },
    })
}

fn aspect(about: &ScenarioAspect, content: &CheckedContent) -> Result<Aspect, KnowledgeError> {
    match about {
        ScenarioAspect::Recognition => Ok(Aspect::Recognition),
        ScenarioAspect::Trait(id) => content
            .traits
            .get(id)
            .map(|_| Aspect::Trait(id.clone()))
            .ok_or_else(|| KnowledgeError::UnknownTrait(id.clone())),
        // The kinds are content's closed enum: a kind is known if it reads as one.
        ScenarioAspect::Part(kind) => {
            serde_json::from_value::<PartKind>(serde_json::Value::String(kind.clone()))
                .map(|_| Aspect::Part(PartKindId(kind.clone())))
                .map_err(|_| KnowledgeError::UnknownPartKind(kind.clone()))
        }
    }
}

/// Knowledge a scenario can't seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeError {
    /// A fact names a subject that is no creature, classification or ground.
    UnknownSubject(String),
    /// A fact names a trait the content doesn't hold.
    UnknownTrait(TraitId),
    /// A fact names a body part kind there is none of.
    UnknownPartKind(String),
    /// The sim holds no controlled character to hold the knowledge.
    NoControlledCharacter,
}

impl fmt::Display for KnowledgeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KnowledgeError::UnknownSubject(subject) => write!(
                formatter,
                "no creature, classification or ground `{subject}` in content"
            ),
            KnowledgeError::UnknownTrait(id) => write!(formatter, "no trait `{}` in content", id.0),
            KnowledgeError::UnknownPartKind(kind) => write!(formatter, "no part kind `{kind}`"),
            KnowledgeError::NoControlledCharacter => {
                write!(formatter, "no controlled character to hold it")
            }
        }
    }
}

impl std::error::Error for KnowledgeError {}
