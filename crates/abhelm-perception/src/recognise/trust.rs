//! Trust marks on a matched subject's facts (Decision 0137-5): each aspect the subject has
//! shows as the character holds it, carried over by a likeness or category (Decision
//! 0297-1), or visible when perceived now with no fact held (Decision 0275-5). An aspect
//! neither held nor perceived is left out.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_sim::mind::{Aspect, Evidence, Knowledge, SubjectId};

use super::elements::Visible;
use super::{Subject, Subjects, TrustMark};

/// Each trait and part kind of `subject`, and each one perceived, with its mark. A held fact
/// shows with its own evidence on an exact match, a likeness and a category alike. An aspect
/// held nothing about shows visible when perceived, else not at all.
pub(super) fn marks(
    subject: &SubjectId,
    subjects: &Subjects,
    knowledge: &Knowledge,
    perceived: &Visible,
) -> BTreeMap<Aspect, TrustMark> {
    let held: BTreeMap<Aspect, Evidence> = knowledge
        .facts()
        .filter(|fact| &fact.subject == subject)
        .map(|fact| (fact.aspect, fact.evidence))
        .collect();
    let mark = |aspect: &Aspect, seen_now: bool| match held.get(aspect) {
        None => seen_now.then_some(TrustMark::Visible),
        Some(Evidence::Seen) => Some(TrustMark::Confirmed),
        Some(Evidence::Heard) => Some(TrustMark::Heard),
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
        // A creature is never matched to a ground, so a ground has no facts shown here.
        Some(Subject::Ground { .. }) | None => Vec::new(),
    }
}
