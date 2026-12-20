//! Fixtures shared by the glyph render tests: the slice's view and its helpers.

#![allow(
    dead_code,
    reason = "each test binary uses only part of the shared fixtures"
)]
#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::collections::{BTreeMap, BTreeSet};

use abhelm_api::{
    Advance, Aspect, Description, Descriptor, IdentificationTier, Likeness, Motion, PartKindId,
    PerceivedElement, PerceivedGround, PerceivedView, Percept, PerceptId, Posture, Recognised,
    SizeComparison, StopReason, SubjectId, Tick, TileInSight, TilePosition, TraitId, TrustMark,
};
use abhelm_glyph::screen::render_at;
use ratatui::buffer::Buffer;

pub const SIZE: (u16, u16) = (80, 24);
pub const WOLF: PerceptId = PerceptId(1);
pub const RAT: PerceptId = PerceptId(2);
pub const SNAKE: PerceptId = PerceptId(3);

pub fn tile(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y }
}

/// The ground near camp: grass, brush in the north-west corner, a lone tree and the camp.
/// A ground the character holds, identified as `key` (Decision 0341-4).
pub fn held_ground(key: &str) -> PerceivedGround {
    PerceivedGround {
        recognised: Recognised {
            tier: IdentificationTier::Kind,
            subject: Some(SubjectId::from(key)),
            description: Description {
                identified_as: Some(SubjectId::from(key)),
                descriptors: Vec::new(),
            },
            ..Recognised::default()
        },
    }
}

pub fn ground_at(at: TilePosition) -> &'static str {
    match (at.x, at.y) {
        (0..=1, 0) | (0..=2, 1) | (0, 2) => "brush",
        (11, 0) => "tree",
        (2, 4) => "camp",
        _ => "grass",
    }
}

pub fn trait_fact(key: &str, mark: TrustMark) -> (Aspect, TrustMark) {
    (Aspect::Trait(TraitId::from(key)), mark)
}

pub fn part_fact(key: &str, mark: TrustMark) -> (Aspect, TrustMark) {
    (Aspect::Part(PartKindId::from(key)), mark)
}

/// A description: identified as `taken_as`, its size compared with `size_of`, standing still.
fn described(taken_as: &str, size_of: &str) -> Description {
    Description {
        identified_as: Some(SubjectId::from(taken_as)),
        descriptors: vec![
            Descriptor::SizeComparison(SizeComparison {
                nearest: SubjectId::from(size_of),
            }),
            Descriptor::Posture(Posture::Standing),
            Descriptor::Motion(Motion::Still),
        ],
    }
}

/// The character themself, perceived on `at` (Decision 0341-3).
pub fn character(at: TilePosition) -> Percept {
    Percept {
        id: PerceptId(99),
        is_self: true,
        at,
        recognised: Recognised {
            tier: IdentificationTier::Unknown,
            subject: None,
            likeness: None,
            description: Description::default(),
            facts: BTreeMap::new(),
        },
    }
}

pub fn wolf() -> Percept {
    use TrustMark::Confirmed;
    Percept {
        id: WOLF,
        is_self: false,
        at: tile(15, 1),
        recognised: Recognised {
            tier: IdentificationTier::Kind,
            subject: Some(SubjectId::from("grey_wolf")),
            likeness: None,
            description: Description {
                identified_as: Some(SubjectId::from("grey_wolf")),
                descriptors: vec![
                    Descriptor::SizeComparison(SizeComparison {
                        nearest: SubjectId::from("grey_wolf"),
                    }),
                    Descriptor::Posture(Posture::Standing),
                    Descriptor::Motion(Motion::Still),
                ],
            },
            facts: BTreeMap::from([
                trait_fact("fears_fire", Confirmed),
                trait_fact("furred", Confirmed),
                part_fact("head", Confirmed),
                part_fact("leg", Confirmed),
                part_fact("tail", Confirmed),
            ]),
        },
    }
}

pub fn giant_rat() -> Percept {
    use TrustMark::{Confirmed, Heard};
    Percept {
        id: RAT,
        is_self: false,
        at: tile(17, 3),
        recognised: Recognised {
            tier: IdentificationTier::Kind,
            subject: Some(SubjectId::from("rat")),
            likeness: Some(Likeness {
                differing: BTreeSet::from([PerceivedElement::Size]),
            }),
            description: described("rat", "dog"),
            facts: BTreeMap::from([
                trait_fact("carries_sickness", Heard),
                trait_fact("flees_when_cornered", Heard),
                trait_fact("furred", Confirmed),
                part_fact("head", Confirmed),
                part_fact("leg", Confirmed),
                part_fact("tail", Confirmed),
            ]),
        },
    }
}

pub fn snake() -> Percept {
    Percept {
        id: SNAKE,
        is_self: false,
        at: tile(16, 5),
        recognised: Recognised {
            tier: IdentificationTier::Category,
            subject: Some(SubjectId::from("reptile")),
            likeness: None,
            description: described("reptile", "human"),
            facts: BTreeMap::from([
                trait_fact("scaled", TrustMark::Heard),
                part_fact("head", TrustMark::Open),
            ]),
        },
    }
}

/// The slice's view: 20 by 6 tiles in sight, the character at (7, 3), three creatures.
pub fn slice_view() -> Advance {
    let tiles = (0..6)
        .flat_map(|y| (0..20).map(move |x| tile(x, y)))
        .map(|at| TileInSight {
            at,
            ground: held_ground(ground_at(at)),
        })
        .collect();
    Advance {
        reason: StopReason::NeedsDecision,
        tick: Tick(10),
        perceived: PerceivedView {
            character_at: Some(tile(7, 3)),
            tiles,
            percepts: vec![wolf(), giant_rat(), snake(), character(tile(7, 3))],
        },
    }
}

pub fn rendered(selected: Option<PerceptId>) -> Buffer {
    render_at(SIZE, "near-camp", &slice_view(), selected).expect("renders")
}

/// The cells of the row holding `label`, from the label on.
pub fn row_after<'buffer>(
    buffer: &'buffer Buffer,
    label: &str,
) -> Vec<&'buffer ratatui::buffer::Cell> {
    let width = usize::from(buffer.area.width);
    buffer
        .content()
        .chunks(width)
        .find_map(|row| {
            let line: String = row.iter().map(ratatui::buffer::Cell::symbol).collect();
            let start = line.find(label)?;
            Some(
                row.iter()
                    .skip(line[..start].chars().count() + label.len())
                    .collect(),
            )
        })
        .expect("the label is on screen")
}
