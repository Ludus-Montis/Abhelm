//! Stage 2, flattened: templates resolved by field override down each `parent` chain
//! (prototype inheritance).

use std::collections::BTreeMap;

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::{CreatureId, RawCreature, Sourced};

/// Why an entry's chain can't be flattened.
enum ChainBreak {
    /// `from` names a parent that doesn't exist.
    Dangling {
        from: CreatureId,
        parent: CreatureId,
    },
    /// The chain loops; the first id is repeated at the end.
    Cycle(Vec<CreatureId>),
}

/// Flattens every creature through its template chain.
///
/// Each error is reported once: a dangling parent at the entry that names it, a cycle at
/// its first id in id order. Entries whose chain passes through either are left out.
pub fn flatten(
    creatures: &BTreeMap<CreatureId, Sourced<RawCreature>>,
    errors: &mut Vec<ContentError>,
) -> BTreeMap<CreatureId, Sourced<RawCreature>> {
    let mut flattened = BTreeMap::new();
    for (id, sourced) in creatures {
        match chain(creatures, id) {
            Ok(chain) => {
                let entry = chain
                    .iter()
                    .rev()
                    .fold(RawCreature::default(), |template, child| {
                        template.overridden_by(child)
                    });
                let file = sourced.file.clone();
                flattened.insert(id.clone(), Sourced { file, entry });
            }
            Err(ChainBreak::Dangling { from, parent }) if &from == id => {
                errors.push(error_at(
                    sourced,
                    id,
                    ContentErrorKind::DanglingReference { id: parent.0 },
                ));
            }
            Err(ChainBreak::Cycle(cycle)) if cycle.first() == Some(id) => {
                errors.push(error_at(
                    sourced,
                    id,
                    ContentErrorKind::TemplateCycle { cycle },
                ));
            }
            Err(_) => {}
        }
    }
    flattened
}

/// The entries from `id` up to its root template, `id` first.
///
/// Bounded: a chain longer than the number of entries has repeated one, which is a cycle.
fn chain<'a>(
    creatures: &'a BTreeMap<CreatureId, Sourced<RawCreature>>,
    id: &CreatureId,
) -> Result<Vec<&'a RawCreature>, ChainBreak> {
    let mut ids = vec![id.clone()];
    let mut entries = Vec::new();
    let mut current = id.clone();
    while let Some(sourced) = creatures.get(&current) {
        entries.push(&sourced.entry);
        let Some(parent) = &sourced.entry.parent else {
            return Ok(entries);
        };
        if let Some(start) = ids.iter().position(|seen| seen == parent) {
            return Err(ChainBreak::Cycle(canonical_cycle(ids.split_off(start))));
        }
        if !creatures.contains_key(parent) {
            return Err(ChainBreak::Dangling {
                from: current,
                parent: parent.clone(),
            });
        }
        ids.push(parent.clone());
        current = parent.clone();
    }
    Ok(entries)
}

/// The cycle rotated to start at its least id, with that id repeated at the end, so the
/// same cycle reads the same from whichever entry found it.
pub(crate) fn canonical_cycle<Id: Ord + Clone>(mut members: Vec<Id>) -> Vec<Id> {
    let least = members
        .iter()
        .enumerate()
        .min_by(|(_, left), (_, right)| left.cmp(right))
        .map_or(0, |(index, _)| index);
    members.rotate_left(least);
    if let Some(first) = members.first().cloned() {
        members.push(first);
    }
    members
}

fn error_at(
    sourced: &Sourced<RawCreature>,
    id: &CreatureId,
    kind: ContentErrorKind,
) -> ContentError {
    ContentError {
        file: sourced.file.clone(),
        json_path: JsonPath::creature_field(id, "parent"),
        kind,
    }
}
