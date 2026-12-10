//! The identity map from what a percept is believed to be to its percept id (Decision
//! 0137-3). Belief-side state of the port adapter; not in the snapshot yet.

use std::collections::BTreeMap;

use abhelm_api::{
    Aspect, IdentificationTier, Likeness, Percept, PerceptId, SizeComparison, SubjectId,
    TilePosition, TrustMark,
};

/// A percept before it is named: everything the character believes about one thing. Its
/// stored order is believed tile, then subject key, then the rest; a view lists them in
/// reading order (see [`reading_order`]).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Believed {
    pub(crate) at: TilePosition,
    pub(crate) subject: Option<SubjectId>,
    pub(crate) tier: IdentificationTier,
    pub(crate) likeness: Option<Likeness>,
    pub(crate) size_comparison: Option<SizeComparison>,
    pub(crate) facts: BTreeMap<Aspect, TrustMark>,
}

/// The percept ids of the last view, by what each named. A percept keeps its id while it is
/// believed the same from one view to the next; one missing from a view loses it, and a new
/// one is minted when it is perceived again. Holds only the last view's percepts.
#[derive(Debug, Default)]
pub struct PerceptIds {
    next: u64,
    last: BTreeMap<Believed, Vec<PerceptId>>,
}

impl PerceptIds {
    /// Names `believed`, in reading order (row, then column, then subject key): each keeps the id it
    /// had in the last view, or gets a new one in that order. Things believed alike are
    /// indistinguishable, so which of their ids each gets changes nothing in the view.
    pub(crate) fn name(&mut self, mut believed: Vec<Believed>) -> Vec<Percept> {
        believed.sort_by(reading_order);
        let mut last = std::mem::take(&mut self.last);
        let mut named = Vec::with_capacity(believed.len());
        for thing in believed {
            let id = match last.get_mut(&thing).and_then(Vec::pop) {
                Some(kept) => kept,
                None => self.mint(),
            };
            self.last.entry(thing.clone()).or_default().push(id);
            named.push(percept(id, thing));
        }
        named
    }

    fn mint(&mut self) -> PerceptId {
        let id = PerceptId(self.next);
        self.next += 1;
        id
    }
}

/// Row from the north, then column from the west, then subject key, then the rest.
fn reading_order(first: &Believed, second: &Believed) -> std::cmp::Ordering {
    let place = |thing: &Believed| (thing.at.y, thing.at.x);
    place(first)
        .cmp(&place(second))
        .then_with(|| first.cmp(second))
}

fn percept(id: PerceptId, believed: Believed) -> Percept {
    Percept {
        id,
        at: believed.at,
        tier: believed.tier,
        subject: believed.subject,
        likeness: believed.likeness,
        size_comparison: believed.size_comparison,
        facts: believed.facts,
    }
}
