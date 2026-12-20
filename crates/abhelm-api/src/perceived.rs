//! What the controlled character perceives, as the port carries it (Decision 0137-3): the
//! tiles in sight and one percept per perceived thing. Belief only: no entity id, and no
//! key the character doesn't hold. The port's own types, so a frontend names nothing in a
//! truth crate; how a percept is drawn is each frontend's own reading of it.

use std::collections::{BTreeMap, BTreeSet};

/// What the controlled character perceived when an advance returned.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PerceivedView {
    /// The tile the controlled character is on; none when it is on no tile.
    pub character_at: Option<TilePosition>,
    /// The tiles in sight, row-major.
    pub tiles: Vec<TileInSight>,
    /// What is perceived on them, in order of believed tile, then subject key.
    pub percepts: Vec<Percept>,
}

/// A tile the character sees, and its ground as perceived.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileInSight {
    /// Where it is.
    pub at: TilePosition,
    /// Its ground as the character perceives it (Decision 0341-4); never the ground's key.
    pub ground: PerceivedGround,
}

/// A tile's ground as the character perceives it (Decision 0341-4), recognised as a percept
/// is (Decision 0364-1); its descriptors are its visible traits ([`Descriptor::Trait`]).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PerceivedGround {
    /// What it is taken to be, and what is perceived about it.
    pub recognised: Recognised,
}

/// A tile by integer coordinates: `x` west to east, `y` north to south.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct TilePosition {
    /// Column, from the west edge.
    pub x: u32,
    /// Row, from the north edge.
    pub y: u32,
}

/// Names a percept while it stays perceived as the same thing. Opaque: minted by
/// perception, never derived from anything in truth.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PerceptId(pub u64);

/// One thing the character perceives, as it believes it to be.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Percept {
    /// Names it while it stays perceived as the same thing.
    pub id: PerceptId,
    /// The tile it is believed to be on.
    pub at: TilePosition,
    /// What it is taken to be, and what is perceived about it.
    pub recognised: Recognised,
    /// Whether this is the controlled character themself (Decision 0341-3); exactly one
    /// percept of a view is, when the character is on a tile.
    pub is_self: bool,
}

/// What a thing the character can inspect is taken to be, and how (Decision 0364-1): one
/// shape for a percept, a perceived ground and anything inspectable after them.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Recognised {
    /// How specifically it is identified.
    pub tier: IdentificationTier,
    /// The held subject it is taken to be; none when unknown.
    pub subject: Option<SubjectId>,
    /// On a kind match that is not exact, how it differs from its kind.
    pub likeness: Option<Likeness>,
    /// What it is taken to be, then what is perceived about it (Decision 0297-2).
    pub description: Description,
    /// Each aspect of the matched subject, with how the character holds it.
    pub facts: BTreeMap<Aspect, TrustMark>,
}

/// What a percept or a perceived ground is taken to be, then what is perceived about it, as data a frontend
/// phrases (Decision 0297-2). No prose: the order is decided once, the words are not.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Description {
    /// The held subject it is taken to be; none when nothing held matches.
    pub identified_as: Option<SubjectId>,
    /// What is perceived about it, in class order (size first).
    pub descriptors: Vec<Descriptor>,
}

/// One perceived thing about a percept or a perceived ground, by class.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Descriptor {
    /// Its size, by comparison with a held kind.
    SizeComparison(SizeComparison),
    /// How its body is held (Decision 0341-5).
    Posture(Posture),
    /// Whether its body is moving (Decision 0341-5).
    Motion(Motion),
    /// A trait sight reveals on it, such as a ground's `short`; in key order.
    Trait(TraitId),
}

/// How a perceived body is held, as sight reports it (Decision 0341-5). Lying says nothing
/// of why: a body lying still may be dead, asleep or feigning.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Posture {
    /// Upright on its feet.
    Standing,
    /// On the ground.
    Lying,
}

/// Whether a perceived body is moving, as sight reports it (Decision 0341-5): moving while
/// its action is a step, still otherwise.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Motion {
    /// Partway through a step.
    Moving,
    /// Not stepping.
    Still,
}

/// How specifically a thing is identified.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum IdentificationTier {
    /// Nothing held matches.
    #[default]
    Unknown,
    /// A held classification it fits.
    Category,
    /// A held kind (a creature kind or a ground), exact or as a likeness.
    Kind,
}

/// A kind-tier match that is not exact ("like a rat", "like grass").
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Likeness {
    /// The perceived elements where it differs from its kind.
    pub differing: BTreeSet<PerceivedElement>,
}

/// One perceived element: a trait, a body part kind, or the size.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PerceivedElement {
    /// A trait.
    Trait(TraitId),
    /// A body part kind (its count, where counts differ).
    Part(PartKindId),
    /// The size.
    Size,
}

/// A size shown by comparison: "about the size of a dog".
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SizeComparison {
    /// The held kind whose typical size is nearest.
    pub nearest: SubjectId,
}

/// What a fact is about: one of the subject's traits or part kinds.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Aspect {
    /// A trait.
    Trait(TraitId),
    /// A body part kind.
    Part(PartKindId),
}

/// How a fact shows.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum TrustMark {
    /// Held from seeing.
    Confirmed,
    /// Held but untested.
    Heard,
    /// Perceived on the percept now, with no fact held about it (Decision 0275-5); part of
    /// the view, never stored.
    Visible,
    /// Seen but not understood well enough to describe (`?`); nothing produces it yet (#282).
    Open,
}

macro_rules! key {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub struct $name(pub String);

        impl From<&str> for $name {
            fn from(key: &str) -> Self {
                Self(key.to_owned())
            }
        }
    };
}

key!(
    /// A held subject's content key: a creature kind or a classification.
    SubjectId
);
key!(
    /// A trait's content key.
    TraitId
);
key!(
    /// A body part kind's key (`leg`, `head`).
    PartKindId
);
