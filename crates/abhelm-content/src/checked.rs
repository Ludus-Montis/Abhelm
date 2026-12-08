//! Stage 2, checked: every required field present, seconds converted to ticks. The only
//! content the sim receives.

use std::collections::BTreeMap;

use abhelm_quantities::{Seconds, Ticks};

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::raw::{CreatureId, RawCreature, RawSeconds, Sourced};
use crate::traits::TraitRegistry;

/// A creature as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedCreature {
    /// A line describing the creature.
    pub description: String,
    /// The wind-up of the creature's action.
    pub wind_up: Ticks,
    /// The recovery after the creature's action.
    pub recovery: Ticks,
}

/// All checked content, by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckedContent {
    /// The creatures.
    pub creatures: BTreeMap<CreatureId, CheckedCreature>,
    /// The traits: conferrals resolve and are acyclic.
    pub traits: TraitRegistry,
}

/// Checks every raw creature; those that fail are left out and their errors pushed.
pub fn check(
    creatures: BTreeMap<CreatureId, Sourced<RawCreature>>,
    errors: &mut Vec<ContentError>,
) -> CheckedContent {
    let mut content = CheckedContent::default();
    for (id, sourced) in creatures {
        let mut field = FieldCheck {
            id: &id,
            sourced: &sourced,
            errors: &mut *errors,
        };
        let description = field.present("description", sourced.entry.description.clone());
        let wind_up = field.ticks("wind_up", sourced.entry.wind_up);
        let recovery = field.ticks("recovery", sourced.entry.recovery);
        if let (Some(description), Some(wind_up), Some(recovery)) = (description, wind_up, recovery)
        {
            let creature = CheckedCreature {
                description,
                wind_up,
                recovery,
            };
            content.creatures.insert(id, creature);
        }
    }
    content
}

/// Checks one entry's fields, pushing an error at each field's path.
struct FieldCheck<'a> {
    id: &'a CreatureId,
    sourced: &'a Sourced<RawCreature>,
    errors: &'a mut Vec<ContentError>,
}

impl FieldCheck<'_> {
    fn present<T>(&mut self, field: &str, value: Option<T>) -> Option<T> {
        if value.is_none() {
            self.push(field, ContentErrorKind::MissingField);
        }
        value
    }

    /// A duration: present, above zero (Decision 0105-1), and a whole number of ticks.
    fn ticks(&mut self, field: &str, seconds: Option<RawSeconds>) -> Option<Ticks> {
        let RawSeconds(seconds) = self.present(field, seconds)?;
        if seconds == Seconds(0.0) {
            self.push(field, ContentErrorKind::ZeroDuration);
            return None;
        }
        Ticks::try_from_seconds(seconds)
            .map_err(|error| self.push(field, ContentErrorKind::TickConversion(error)))
            .ok()
    }

    fn push(&mut self, field: &str, kind: ContentErrorKind) {
        self.errors.push(ContentError {
            file: self.sourced.file.clone(),
            json_path: JsonPath::creature_field(self.id, field),
            kind,
        });
    }
}
