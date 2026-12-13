//! Presentation, stage 3 of perception (sense → recognise → present): what crosses the port.
//! An *anti-corruption layer* (Decision 0039-1): it maps the tiles in sight with their
//! recognised grounds (Decision 0341-4) and each recognised thing onto the port's own
//! types, and names each percept through the [`PerceptIds`] identity map (Decision
//! 0137-3). No entity id reaches it.

mod ids;

use std::collections::BTreeMap;

use abhelm_api as port;
use abhelm_sim::mind::{Aspect, SubjectId};
use abhelm_sim::space::{DetailMap, GroundId, TilePosition};

use crate::recognise::{
    IdentificationTier, PerceivedElement, Recognised, RecognisedGround, TrustMark,
};
use ids::Believed;
pub use ids::PerceptIds;

/// The view from `character_at` of `tiles` on `map`, each with its ground as `grounds`
/// recognised it (a ground missing there is described by nothing), and of each thing
/// recognised on its tile (flagged when it is the character themself), its percepts named
/// by `ids`; beside it, each percept's id with the tag its thing came with (the sim port's
/// is its entity, read only by the truth sidecar, Decision 0275-3). Bounded by the tiles in
/// sight plus the perceived things.
pub fn view<T>(
    map: &DetailMap,
    character_at: Option<TilePosition>,
    tiles: &[TilePosition],
    grounds: &BTreeMap<GroundId, RecognisedGround>,
    recognised: impl IntoIterator<Item = (TilePosition, Recognised, bool, T)>,
    ids: &mut PerceptIds,
) -> (port::PerceivedView, Vec<(port::PerceptId, T)>) {
    let tiles = tiles
        .iter()
        .filter_map(|at| {
            let ground = grounds.get(map.ground(*at)?);
            Some(port::TileInSight {
                at: position(*at),
                ground: ground.map(perceived_ground).unwrap_or_default(),
            })
        })
        .collect();
    let believed = recognised
        .into_iter()
        .map(|(at, recognised, is_self, tag)| (believed(at, recognised, is_self), tag))
        .collect();
    let (percepts, tags) = ids
        .name_tagged(believed)
        .into_iter()
        .map(|(percept, tag)| {
            let id = percept.id;
            (percept, (id, tag))
        })
        .unzip();
    let view = port::PerceivedView {
        character_at: character_at.map(position),
        tiles,
        percepts,
    };
    (view, tags)
}

fn believed(at: TilePosition, recognised: Recognised, is_self: bool) -> Believed {
    Believed {
        at: position(at),
        subject: recognised.subject.map(subject),
        tier: tier(recognised.tier),
        likeness: recognised.likeness.map(|likeness| port::Likeness {
            differing: likeness.differing.into_iter().map(element).collect(),
        }),
        size_comparison: recognised
            .size_comparison
            .map(|comparison| port::SizeComparison {
                nearest: subject(comparison.nearest),
            }),
        facts: recognised
            .facts
            .into_iter()
            .filter_map(|(aspect, mark)| Some((fact_aspect(aspect)?, trust(mark))))
            .collect(),
        is_self,
    }
}

fn perceived_ground(ground: &RecognisedGround) -> port::PerceivedGround {
    port::PerceivedGround {
        description: port::Description {
            identified_as: ground.identified_as.clone().map(subject),
            descriptors: ground
                .descriptors
                .iter()
                .map(|id| port::Descriptor::Trait(port::TraitId(id.0.clone())))
                .collect(),
        },
    }
}

fn position(at: TilePosition) -> port::TilePosition {
    port::TilePosition { x: at.x, y: at.y }
}

fn subject(id: SubjectId) -> port::SubjectId {
    port::SubjectId(id.0)
}

fn tier(tier: IdentificationTier) -> port::IdentificationTier {
    match tier {
        IdentificationTier::Unknown => port::IdentificationTier::Unknown,
        IdentificationTier::Category => port::IdentificationTier::Category,
        IdentificationTier::Kind => port::IdentificationTier::Kind,
    }
}

fn element(element: PerceivedElement) -> port::PerceivedElement {
    match element {
        PerceivedElement::Trait(id) => port::PerceivedElement::Trait(port::TraitId(id.0)),
        PerceivedElement::Part(kind) => port::PerceivedElement::Part(port::PartKindId(kind.0)),
        PerceivedElement::Size => port::PerceivedElement::Size,
    }
}

/// A trait or a part; recognition itself is no fact a percept shows.
fn fact_aspect(aspect: Aspect) -> Option<port::Aspect> {
    match aspect {
        Aspect::Trait(id) => Some(port::Aspect::Trait(port::TraitId(id.0))),
        Aspect::Part(kind) => Some(port::Aspect::Part(port::PartKindId(kind.0))),
        Aspect::Recognition => None,
    }
}

fn trust(mark: TrustMark) -> port::TrustMark {
    match mark {
        TrustMark::Confirmed => port::TrustMark::Confirmed,
        TrustMark::Heard => port::TrustMark::Heard,
        TrustMark::Visible => port::TrustMark::Visible,
        TrustMark::Open => port::TrustMark::Open,
    }
}
