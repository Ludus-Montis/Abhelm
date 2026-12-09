//! Checking traits: conferrals resolve and never lead back to their trait.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::Sourced;

use super::{CheckedTrait, RawTrait, TraitId, TraitRegistry};

type RawTraits = BTreeMap<TraitId, Sourced<RawTrait>>;

/// Checks every raw trait into the registry, pushing an error at each dangling
/// conferral and one per conferral cycle, at the cycle's least id.
pub fn check(traits: &RawTraits, errors: &mut Vec<ContentError>) -> TraitRegistry {
    for (id, sourced) in traits {
        for conferred in sourced.entry.confers.0.keys() {
            if !traits.contains_key(conferred) {
                errors.push(ContentError {
                    file: sourced.file.clone(),
                    json_path: JsonPath::trait_field(id, &format!("confers.{}", conferred.0)),
                    kind: ContentErrorKind::DanglingReference {
                        id: conferred.0.clone(),
                    },
                });
            }
        }
    }
    for cycle in cycles(traits) {
        let least = &cycle[0];
        errors.push(ContentError {
            file: traits[least].file.clone(),
            json_path: JsonPath::trait_field(least, "confers"),
            kind: ContentErrorKind::TraitCycle { cycle },
        });
    }
    let traits = traits
        .iter()
        .map(|(id, sourced)| {
            let checked = CheckedTrait {
                description: sourced.entry.description.clone(),
                confers: sourced.entry.confers.0.clone(),
                revealed_by: sourced.entry.revealed_by.clone(),
            };
            (id.clone(), checked)
        })
        .collect();
    TraitRegistry::new(traits)
}

/// The conferral cycles, each canonical (rotated to its least id, which is repeated at
/// the end). A depth-first search from every trait in id order visits each trait once,
/// so the work is linear in traits plus conferrals; it finds at least one cycle in every
/// group of traits that confer each other.
fn cycles(traits: &RawTraits) -> BTreeSet<Vec<TraitId>> {
    let mut search = CycleSearch {
        traits,
        done: BTreeSet::new(),
        path: Vec::new(),
        on_path: BTreeSet::new(),
        cycles: BTreeSet::new(),
    };
    for id in traits.keys() {
        search.visit(id);
    }
    search.cycles
}

struct CycleSearch<'a> {
    traits: &'a RawTraits,
    /// Traits whose conferrals have all been searched.
    done: BTreeSet<&'a TraitId>,
    /// The conferral chain being searched, from its start.
    path: Vec<&'a TraitId>,
    /// The same traits as `path`, for lookup.
    on_path: BTreeSet<&'a TraitId>,
    cycles: BTreeSet<Vec<TraitId>>,
}

impl<'a> CycleSearch<'a> {
    fn visit(&mut self, id: &'a TraitId) {
        if self.done.contains(id) {
            return;
        }
        if self.on_path.contains(id) {
            let start = self.path.iter().position(|on_path| *on_path == id);
            let members = self.path[start.unwrap_or(0)..].iter();
            self.cycles
                .insert(canonical_cycle(members.map(|&id| id.clone()).collect()));
            return;
        }
        let Some(sourced) = self.traits.get(id) else {
            return;
        };
        self.path.push(id);
        self.on_path.insert(id);
        for conferred in sourced.entry.confers.0.keys() {
            self.visit(conferred);
        }
        self.path.pop();
        self.on_path.remove(id);
        self.done.insert(id);
    }
}

/// `cycle` rotated to start at its least id, which is repeated at the end, so the same
/// cycle found from any of its members reads the same.
fn canonical_cycle(mut cycle: Vec<TraitId>) -> Vec<TraitId> {
    let least = cycle
        .iter()
        .enumerate()
        .min_by(|(_, left), (_, right)| left.cmp(right))
        .map_or(0, |(index, _)| index);
    cycle.rotate_left(least);
    if let Some(first) = cycle.first().cloned() {
        cycle.push(first);
    }
    cycle
}
