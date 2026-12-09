//! Stage 2, checked: every required field present, seconds converted to ticks. The only
//! content the sim receives.

use std::collections::BTreeMap;

use abhelm_quantities::{Seconds, Ticks};

use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::grounds::{CheckedGround, GroundId, RawGround};
use crate::raw::{CreatureId, RawCreature, RawSeconds, Sourced};
use crate::traits::{TraitId, TraitLevel, TraitRegistry, TraitSet};

/// A creature as the sim receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedCreature {
    /// A line describing the creature.
    pub description: String,
    /// The wind-up of the creature's action.
    pub wind_up: Ticks,
    /// The recovery after the creature's action.
    pub recovery: Ticks,
    /// The traits the creature lists, each at its level, exactly as authored: never the
    /// expanded set, which [`TraitRegistry::expand`] gives at spawn and on every gain or
    /// loss (Decision 0078-2). Every id is registered.
    pub traits: BTreeMap<TraitId, TraitLevel>,
}

/// All checked content, by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckedContent {
    /// The creatures.
    pub creatures: BTreeMap<CreatureId, CheckedCreature>,
    /// The traits: conferrals resolve and are acyclic.
    pub traits: TraitRegistry,
    /// The grounds a tile can be made of.
    pub grounds: BTreeMap<GroundId, CheckedGround>,
}

/// Checks every raw creature against the checked `traits`; those that fail are left out
/// and their errors pushed. Grounds need no check past the raw stage.
pub fn check(
    creatures: BTreeMap<CreatureId, Sourced<RawCreature>>,
    traits: TraitRegistry,
    grounds: BTreeMap<GroundId, Sourced<RawGround>>,
    errors: &mut Vec<ContentError>,
) -> CheckedContent {
    let grounds = grounds
        .into_iter()
        .map(|(id, sourced)| (id, CheckedGround::from(sourced.entry)))
        .collect();
    let mut content = CheckedContent {
        creatures: BTreeMap::new(),
        traits,
        grounds,
    };
    for (id, sourced) in creatures {
        let mut field = FieldCheck {
            id: &id,
            sourced: &sourced,
            errors: &mut *errors,
        };
        let description = field.present("description", sourced.entry.description.clone());
        let wind_up = field.ticks("wind_up", sourced.entry.wind_up);
        let recovery = field.ticks("recovery", sourced.entry.recovery);
        let traits = field.registered(&sourced.entry.traits, &content.traits);
        if let (Some(description), Some(wind_up), Some(recovery), Some(traits)) =
            (description, wind_up, recovery, traits)
        {
            let creature = CheckedCreature {
                description,
                wind_up,
                recovery,
                traits,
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

    /// The listed traits, if every one is registered; a dangling reference at
    /// `traits.<id>` for each that isn't.
    fn registered(
        &mut self,
        listed: &TraitSet,
        registry: &TraitRegistry,
    ) -> Option<BTreeMap<TraitId, TraitLevel>> {
        let mut all_registered = true;
        for id in listed.0.keys() {
            if registry.get(id).is_none() {
                all_registered = false;
                let kind = ContentErrorKind::DanglingReference { id: id.0.clone() };
                self.push(&format!("traits.{}", id.0), kind);
            }
        }
        all_registered.then(|| listed.0.clone())
    }

    fn push(&mut self, field: &str, kind: ContentErrorKind) {
        self.errors.push(ContentError {
            file: self.sourced.file.clone(),
            json_path: JsonPath::creature_field(self.id, field),
            kind,
        });
    }
}
