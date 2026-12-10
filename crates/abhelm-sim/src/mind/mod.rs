//! A character's mind: the facts it holds (Decisions 0004-1, 0137-5).
//!
//! The held facts are truth about the character: what it knows, not what is so. Beliefs are
//! built from them on the perception side. For now a scenario seeds them; nothing is learned
//! or forgotten until #139 and #140.

use std::collections::BTreeMap;

use abhelm_traits::TraitId;

/// What a fact is about: a creature kind or a classification, by its content key. The sim
/// doesn't depend on content, so a subject is its key; the scenario checks it against content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubjectId(pub String);

impl From<&str> for SubjectId {
    fn from(id: &str) -> Self {
        SubjectId(id.to_owned())
    }
}

/// A body part kind by its content key (`leg`, `tail`): content's `PartKind`, as the sim
/// holds it without depending on content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartKindId(pub String);

impl From<&str> for PartKindId {
    fn from(id: &str) -> Self {
        PartKindId(id.to_owned())
    }
}

/// The facet of a subject a fact is about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Aspect {
    /// What the subject looks like: enough to tell it apart.
    Recognition,
    /// A trait the subject has.
    Trait(TraitId),
    /// A body part kind the subject has.
    Part(PartKindId),
}

/// How the character came by a fact, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Evidence {
    /// Told or read; untested.
    Heard,
    /// Seen for itself.
    Seen,
}

/// One fact the character holds: a subject, an aspect of it, and the evidence for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldFact {
    /// What it is about.
    pub subject: SubjectId,
    /// Which facet of the subject.
    pub aspect: Aspect,
    /// How the character came by it.
    pub evidence: Evidence,
}

/// The facts a character holds: a component of its entity. One fact per subject and aspect;
/// holding one again keeps the stronger evidence, so the order facts arrive in never matters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Knowledge {
    held: BTreeMap<(SubjectId, Aspect), Evidence>,
}

impl Knowledge {
    /// The knowledge holding each of `facts`.
    pub fn from_facts(facts: impl IntoIterator<Item = HeldFact>) -> Self {
        let mut knowledge = Knowledge::default();
        for fact in facts {
            knowledge.hold(fact);
        }
        knowledge
    }

    /// Holds `fact`; a fact already held keeps the stronger evidence.
    pub fn hold(&mut self, fact: HeldFact) {
        let evidence = self
            .held
            .entry((fact.subject, fact.aspect))
            .or_insert(fact.evidence);
        *evidence = (*evidence).max(fact.evidence);
    }

    /// Every fact held, by subject then aspect.
    pub fn facts(&self) -> impl Iterator<Item = HeldFact> + '_ {
        self.held
            .iter()
            .map(|((subject, aspect), evidence)| HeldFact {
                subject: subject.clone(),
                aspect: aspect.clone(),
                evidence: *evidence,
            })
    }

    /// Whether no fact is held.
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
}
