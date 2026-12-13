//! The perceived view as plain JSON (spec 0275 step 1): a *memento* of what the frontend was
//! shown, mapped here from [`PerceivedView`] so the api stays free of serde. Keys and marks
//! are snake case; only what the character holds is named (Decision 0137-3).

use abhelm_api::{
    Aspect, Descriptor, IdentificationTier, Motion, PerceivedElement, PerceivedView, Percept,
    Posture, TilePosition, TrustMark,
};
use serde_json::{Map, Value, json};

/// One perceived view as JSON: where the character is, and each percept.
pub fn view(perceived: &PerceivedView) -> Value {
    json!({
        "character_at": perceived.character_at.map(position),
        "percepts": perceived.percepts.iter().map(percept).collect::<Vec<_>>(),
    })
}

fn position(at: TilePosition) -> Value {
    json!({ "x": at.x, "y": at.y })
}

fn percept(percept: &Percept) -> Value {
    // `BTreeMap` and `BTreeSet` iterate in key order, so the bytes are stable.
    let facts: Map<String, Value> = percept
        .recognised
        .facts
        .iter()
        .map(|(aspect, mark)| (aspect_key(aspect), json!(mark_name(*mark))))
        .collect();
    json!({
        "at": position(percept.at),
        "is_self": percept.is_self,
        "tier": tier_name(percept.recognised.tier),
        "subject": percept.recognised.subject.as_ref().map(|subject| subject.0.as_str()),
        "likeness": percept.recognised.likeness.as_ref().map(|likeness| json!({
            "differing": likeness.differing.iter().map(element_key).collect::<Vec<_>>(),
        })),
        "description": json!({
            "identified_as": percept.recognised.description.identified_as.as_ref().map(|subject| subject.0.as_str()),
            "descriptors": percept.recognised.description.descriptors.iter().map(descriptor).collect::<Vec<_>>(),
        }),
        "facts": facts,
    })
}

fn descriptor(descriptor: &Descriptor) -> Value {
    match descriptor {
        Descriptor::SizeComparison(size) => json!({ "size_comparison": size.nearest.0 }),
        Descriptor::Posture(posture) => json!({ "posture": posture_key(*posture) }),
        Descriptor::Motion(motion) => json!({ "motion": motion_key(*motion) }),
        Descriptor::Trait(id) => json!({ "trait": id.0 }),
    }
}

fn posture_key(posture: Posture) -> &'static str {
    match posture {
        Posture::Standing => "standing",
        Posture::Lying => "lying",
    }
}

fn motion_key(motion: Motion) -> &'static str {
    match motion {
        Motion::Moving => "moving",
        Motion::Still => "still",
    }
}

fn aspect_key(aspect: &Aspect) -> String {
    match aspect {
        Aspect::Trait(key) => format!("trait:{}", key.0),
        Aspect::Part(key) => format!("part:{}", key.0),
    }
}

fn element_key(element: &PerceivedElement) -> String {
    match element {
        PerceivedElement::Trait(key) => format!("trait:{}", key.0),
        PerceivedElement::Part(key) => format!("part:{}", key.0),
        PerceivedElement::Size => "size".to_owned(),
    }
}

fn tier_name(tier: IdentificationTier) -> &'static str {
    match tier {
        IdentificationTier::Unknown => "unknown",
        IdentificationTier::Category => "category",
        IdentificationTier::Kind => "kind",
    }
}

fn mark_name(mark: TrustMark) -> &'static str {
    match mark {
        TrustMark::Confirmed => "confirmed",
        TrustMark::Heard => "heard",
        TrustMark::Visible => "visible",
        TrustMark::Open => "open",
    }
}
