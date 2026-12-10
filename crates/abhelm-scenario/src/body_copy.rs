//! A creature's body copied from its content entry at spawn (Decision 0078-3, spec 0137
//! step 6a): its plan's parts and its size. The sim then owns the copy.

use std::collections::BTreeMap;

use abhelm_content::{CheckedBodyPlan, CheckedContent, CheckedCreature};
use abhelm_sim::body::{Body, Part, PartId, PartKindId};

/// The body `creature` spawns with, or none if its entry names no plan and no size. A plan
/// content doesn't hold can't occur: the load refuses it.
pub(crate) fn copied_body(creature: &CheckedCreature, content: &CheckedContent) -> Option<Body> {
    let plan = creature
        .body_plan
        .as_ref()
        .and_then(|plan| content.body_plans.get(plan));
    if plan.is_none() && creature.size.is_none() {
        return None;
    }
    Some(Body {
        parts: plan.map(copied_parts).unwrap_or_default(),
        size: creature.size,
    })
}

fn copied_parts(plan: &CheckedBodyPlan) -> BTreeMap<PartId, Part> {
    plan.parts
        .iter()
        .map(|(id, part)| {
            let copy = Part {
                kind: PartKindId::from(part.kind.key()),
                inside: part.inside.as_ref().map(|inside| PartId(inside.0.clone())),
                revealed_by: part.revealed_by.clone(),
            };
            (PartId(id.0.clone()), copy)
        })
        .collect()
}
