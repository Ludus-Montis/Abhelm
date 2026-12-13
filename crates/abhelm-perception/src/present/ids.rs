//! The identity map from what a percept is believed to be to its percept id (Decision
//! 0137-3). Belief-side state of the port adapter; not in the snapshot yet.

use std::collections::BTreeMap;

use abhelm_api::{Percept, PerceptId, Recognised, TilePosition};

/// A percept before it is named: everything the character believes about one thing. A view
/// lists them in reading order (see [`reading_order`]).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Believed {
    pub(crate) at: TilePosition,
    pub(crate) recognised: Recognised,
    pub(crate) is_self: bool,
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
    /// Names `believed`, in reading order (row, then column, then subject key): each keeps
    /// the id it had in the last view, or gets a new one in that order. Things believed alike
    /// are indistinguishable, so which of their ids each gets changes nothing in the view.
    /// Each percept comes back beside the tag its believed thing came with (the sim port's
    /// is its entity, for the truth sidecar; Decision 0275-3); the sort is stable.
    pub(crate) fn name_tagged<T>(&mut self, mut believed: Vec<(Believed, T)>) -> Vec<(Percept, T)> {
        believed.sort_by(|(first, _), (second, _)| reading_order(first, second));
        let mut last = std::mem::take(&mut self.last);
        let mut named = Vec::with_capacity(believed.len());
        for (thing, tag) in believed {
            let id = match last.get_mut(&thing).and_then(Vec::pop) {
                Some(kept) => kept,
                None => self.mint(),
            };
            self.last.entry(thing.clone()).or_default().push(id);
            named.push((percept(id, thing), tag));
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
    fn place(thing: &Believed) -> (u32, u32, &Option<abhelm_api::SubjectId>) {
        (thing.at.y, thing.at.x, &thing.recognised.subject)
    }
    place(first)
        .cmp(&place(second))
        .then_with(|| first.cmp(second))
}

fn percept(id: PerceptId, believed: Believed) -> Percept {
    Percept {
        id,
        at: believed.at,
        recognised: believed.recognised,
        is_self: believed.is_self,
    }
}

#[cfg(test)]
mod tests {
    use abhelm_api::{IdentificationTier, SubjectId};

    use super::*;

    fn at(subject: &str, x: u32, y: u32) -> Believed {
        Believed {
            at: TilePosition { x, y },
            recognised: Recognised {
                tier: IdentificationTier::Kind,
                subject: Some(SubjectId::from(subject)),
                ..Recognised::default()
            },
            is_self: false,
        }
    }

    /// A wolf, a rat and a snake on three rows, the column order opposite to the row order.
    fn three_rows() -> Vec<Believed> {
        vec![at("grey_wolf", 6, 0), at("rat", 2, 1), at("reptile", 4, 2)]
    }

    #[test]
    fn percepts_are_minted_and_listed_in_reading_order() {
        let name = |believed: Vec<Believed>| -> Vec<Percept> {
            let tagged = believed.into_iter().map(|thing| (thing, ())).collect();
            let named = PerceptIds::default().name_tagged(tagged);
            named.into_iter().map(|(percept, ())| percept).collect()
        };
        let forward = name(three_rows());
        let mut reversed = three_rows();
        reversed.reverse();
        let reversed = name(reversed);

        let placed: Vec<(u32, u64)> = forward.iter().map(|p| (p.at.y, p.id.0)).collect();
        assert_eq!(
            placed,
            vec![(0, 0), (1, 1), (2, 2)],
            "row first, ids in that order"
        );
        assert_eq!(forward, reversed);
    }
}
