//! A creature's body (Decision 0078-3): the parts it owns and its size. A scenario copies a
//! creature's body plan into it at spawn; from then on the creature owns it, and nothing
//! points back at the plan. Sensing reads it (Decision 0137-4): a part shows only to the
//! senses that reveal it. A body can die: [`Dead`] is a state on the same entity, and it
//! lies ([`Posture`]).

use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::Length;
use abhelm_traits::Sense;

/// A part of a body by its key in the plan it was copied from (`heart`, `front_left_leg`):
/// content's `PartId`, as the sim holds it without depending on content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartId(pub String);

impl From<&str> for PartId {
    fn from(id: &str) -> Self {
        PartId(id.to_owned())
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

/// One part of a body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// What kind of part it is.
    pub kind: PartKindId,
    /// The part of the same body it sits within, if any. A chain of `inside` may loop
    /// (content doesn't check it), so a walk upwards must bound itself.
    pub inside: Option<PartId>,
    /// The senses that can reveal it; none means only knowledge can supply it.
    pub revealed_by: BTreeSet<Sense>,
}

/// The parts a creature owns and its size: a component of its entity. A creature whose
/// entry names no plan and no size has none.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
    /// Its parts, by id.
    pub parts: BTreeMap<PartId, Part>,
    /// How big it is, if content says.
    pub size: Option<Length>,
}

/// A body's state once it has died (a component; Decision 0341-5, design 09): the same
/// entity stays where it was, stops acting and lies. Sight never reports it as such.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dead;

/// How a body is held (Decision 0341-5). A body stands unless something lays it down, so
/// only a lying body holds the component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Posture {
    /// Upright on its feet.
    #[default]
    Standing,
    /// On the ground.
    Lying,
}
