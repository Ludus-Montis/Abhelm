//! A mind's [`Knowledge`] as a snapshot writes it: plain keys and tags (Decision 0004-8).

use abhelm_traits::TraitId;
use serde::{Deserialize, Serialize};

use crate::mind::{Aspect, Evidence, HeldFact, Knowledge, PartKindId, SubjectId};

/// A [`Knowledge`]: its facts, by subject then aspect.
pub type KnowledgeRecord = Vec<HeldFactRecord>;

/// A [`HeldFact`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HeldFactRecord {
    pub subject: String,
    pub aspect: AspectRecord,
    pub evidence: EvidenceRecord,
}

/// An [`Aspect`]: `"recognition"`, `{ "trait": key }` or `{ "part": kind }`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum AspectRecord {
    Recognition,
    Trait(String),
    Part(String),
}

/// An [`Evidence`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRecord {
    Heard,
    Seen,
}

/// `knowledge` as a snapshot writes it.
pub(crate) fn knowledge_record(knowledge: &Knowledge) -> KnowledgeRecord {
    knowledge
        .facts()
        .map(|fact| HeldFactRecord {
            subject: fact.subject.0,
            aspect: match fact.aspect {
                Aspect::Recognition => AspectRecord::Recognition,
                Aspect::Trait(id) => AspectRecord::Trait(id.0),
                Aspect::Part(kind) => AspectRecord::Part(kind.0),
            },
            evidence: match fact.evidence {
                Evidence::Heard => EvidenceRecord::Heard,
                Evidence::Seen => EvidenceRecord::Seen,
            },
        })
        .collect()
}

/// The knowledge a snapshot wrote as `record`.
pub(crate) fn knowledge(record: KnowledgeRecord) -> Knowledge {
    Knowledge::from_facts(record.into_iter().map(|fact| HeldFact {
        subject: SubjectId(fact.subject),
        aspect: match fact.aspect {
            AspectRecord::Recognition => Aspect::Recognition,
            AspectRecord::Trait(id) => Aspect::Trait(TraitId(id)),
            AspectRecord::Part(kind) => Aspect::Part(PartKindId(kind)),
        },
        evidence: match fact.evidence {
            EvidenceRecord::Heard => Evidence::Heard,
            EvidenceRecord::Seen => Evidence::Seen,
        },
    }))
}
