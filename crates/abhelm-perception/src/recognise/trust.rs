//! Trust marks on a matched subject's facts (Decision 0137-5): each aspect the subject has
//! shows as the character holds it, carried over (assumed), or open.

use std::collections::BTreeMap;

use abhelm_sim::mind::{Aspect, Evidence, Knowledge, SubjectId};

use super::{Subject, Subjects, TrustMark};

/// Each trait and part kind of `subject` with its mark. On an exact match a held fact shows
/// with its own evidence; on a likeness or a category it is assumed. Aspects held nothing
/// about are open.
pub(super) fn marks(
    subject: &SubjectId,
    subjects: &Subjects,
    knowledge: &Knowledge,
    exact: bool,
) -> BTreeMap<Aspect, TrustMark> {
    let held: BTreeMap<Aspect, Evidence> = knowledge
        .facts()
        .filter(|fact| &fact.subject == subject)
        .map(|fact| (fact.aspect, fact.evidence))
        .collect();
    let mark = |aspect: &Aspect| match (held.get(aspect), exact) {
        (None, _) => TrustMark::Open,
        (Some(_), false) => TrustMark::Assumed,
        (Some(Evidence::Seen), true) => TrustMark::Confirmed,
        (Some(Evidence::Heard), true) => TrustMark::Heard,
    };
    aspects(subjects.get(subject))
        .into_iter()
        .map(|aspect| {
            let trust = mark(&aspect);
            (aspect, trust)
        })
        .collect()
}

/// Every trait and part kind a subject has.
fn aspects(subject: Option<&Subject>) -> Vec<Aspect> {
    match subject {
        Some(Subject::Kind { traits, body }) => traits
            .iter()
            .cloned()
            .map(Aspect::Trait)
            .chain(
                body.parts
                    .values()
                    .map(|part| Aspect::Part(part.kind.clone())),
            )
            .collect(),
        Some(Subject::Classification { traits, parts }) => traits
            .iter()
            .cloned()
            .map(Aspect::Trait)
            .chain(parts.keys().cloned().map(Aspect::Part))
            .collect(),
        None => Vec::new(),
    }
}
