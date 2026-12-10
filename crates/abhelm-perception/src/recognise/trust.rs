//! Trust marks on a matched subject's facts (Decision 0137-5): each aspect the subject has
//! shows as the character holds it, carried over (assumed), or visible when perceived now
//! with no fact held (Decision 0275-5). An aspect neither held nor perceived is left out.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_sim::mind::{Aspect, Evidence, Knowledge, SubjectId};

use super::elements::Visible;
use super::{Subject, Subjects, TrustMark};

/// Each trait and part kind of `subject`, and each one perceived, with its mark. On an exact
/// match a held fact shows with its own evidence; on a likeness or a category it is
/// assumed. An aspect held nothing about shows visible when perceived, else not at all.
pub(super) fn marks(
    subject: &SubjectId,
    subjects: &Subjects,
    knowledge: &Knowledge,
    perceived: &Visible,
    exact: bool,
) -> BTreeMap<Aspect, TrustMark> {
    let held: BTreeMap<Aspect, Evidence> = knowledge
        .facts()
        .filter(|fact| &fact.subject == subject)
        .map(|fact| (fact.aspect, fact.evidence))
        .collect();
    let mark = |aspect: &Aspect, seen_now: bool| match (held.get(aspect), exact) {
        (None, _) => seen_now.then_some(TrustMark::Visible),
        (Some(_), false) => Some(TrustMark::Assumed),
        (Some(Evidence::Seen), true) => Some(TrustMark::Confirmed),
        (Some(Evidence::Heard), true) => Some(TrustMark::Heard),
    };
    let seen_now: BTreeSet<Aspect> = perceived.aspects().collect();
    let candidates: BTreeSet<Aspect> = aspects(subjects.get(subject))
        .into_iter()
        .chain(seen_now.iter().cloned())
        .collect();
    candidates
        .into_iter()
        .filter_map(|aspect| {
            let trust = mark(&aspect, seen_now.contains(&aspect))?;
            Some((aspect, trust))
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
