//! Stage 2, checked: every required field present, seconds converted to ticks, every
//! reference resolved. The only content the sim receives.

use std::collections::{BTreeMap, BTreeSet};

use abhelm_quantities::{Length, Seconds, Ticks};

use crate::body_plans::{self, BodyPlanId, CheckedBodyPlan};
use crate::classifications::{self, CheckedClassification, ClassificationId};
use crate::error::{ContentError, ContentErrorKind, JsonPath};
use crate::grounds::{CheckedGround, GroundId};
use crate::raw::{CreatureId, RawContent, RawCreature, RawLength, RawSeconds, Sourced};
use crate::traits::{TraitId, TraitLevel, TraitRegistry, TraitSet};

/// A creature as the sim receives it.
#[derive(Debug, Clone, PartialEq)]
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
    /// The body plan the creature is made from; it names an entry of
    /// [`CheckedContent::body_plans`].
    pub body_plan: Option<BodyPlanId>,
    /// The creature's typical size: finite and above zero.
    pub size: Option<Length>,
}

/// All checked content, by id.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CheckedContent {
    /// The creatures.
    pub creatures: BTreeMap<CreatureId, CheckedCreature>,
    /// The traits: conferrals resolve and are acyclic.
    pub traits: TraitRegistry,
    /// The grounds a tile can be made of.
    pub grounds: BTreeMap<GroundId, CheckedGround>,
    /// The body plans: every part's `inside` names a part of the same plan.
    pub body_plans: BTreeMap<BodyPlanId, CheckedBodyPlan>,
    /// The classifications: every trait one requires is registered. Never held by a
    /// creature; `fits` derives them (Decision 0078-3).
    pub classifications: BTreeMap<ClassificationId, CheckedClassification>,
}

/// Checks every raw body plan, then every raw creature against the checked `traits` and
/// the raw plans' ids (so a plan with its own error isn't reported again by each creature
/// naming it), and every classification against `traits`; entries that fail are left out
/// and their errors pushed. Grounds need no check past the raw stage.
pub fn check(
    raw: RawContent,
    traits: TraitRegistry,
    errors: &mut Vec<ContentError>,
) -> CheckedContent {
    let grounds = raw
        .grounds
        .into_iter()
        .map(|(id, sourced)| (id, CheckedGround::from(sourced.entry)))
        .collect();
    let plan_ids: BTreeSet<BodyPlanId> = raw.body_plans.keys().cloned().collect();
    let classifications = classifications::check(raw.classifications, &traits, errors);
    let mut content = CheckedContent {
        creatures: BTreeMap::new(),
        traits,
        grounds,
        body_plans: body_plans::check(raw.body_plans, errors),
        classifications,
    };
    for (id, sourced) in raw.creatures {
        let mut field = FieldCheck {
            id: &id,
            sourced: &sourced,
            errors: &mut *errors,
        };
        if let Some(creature) = field.creature(&content.traits, &plan_ids) {
            content.creatures.insert(id, creature);
        }
    }
    content
}

impl FieldCheck<'_> {
    /// The creature, if every field checks; an error pushed for each that doesn't.
    fn creature(
        &mut self,
        traits: &TraitRegistry,
        plan_ids: &BTreeSet<BodyPlanId>,
    ) -> Option<CheckedCreature> {
        let entry = &self.sourced.entry;
        let description = self.present("description", entry.description.clone());
        let wind_up = self.ticks("wind_up", entry.wind_up);
        let recovery = self.ticks("recovery", entry.recovery);
        let traits = self.registered(&entry.traits, traits);
        let body_plan = self.body_plan(entry.body_plan.as_ref(), plan_ids);
        let size = self.size(entry.size);
        Some(CheckedCreature {
            description: description?,
            wind_up: wind_up?,
            recovery: recovery?,
            traits: traits?,
            body_plan: body_plan.ok()?,
            size: size.ok()?,
        })
    }
}

/// An optional field given but invalid; its error is already pushed.
struct Rejected;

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

    /// The named body plan, if it is one of `plan_ids`, or `None` if none is named; a
    /// dangling reference at `body_plan` for a missing one.
    fn body_plan(
        &mut self,
        named: Option<&BodyPlanId>,
        plan_ids: &BTreeSet<BodyPlanId>,
    ) -> Result<Option<BodyPlanId>, Rejected> {
        let Some(id) = named else { return Ok(None) };
        if plan_ids.contains(id) {
            return Ok(Some(id.clone()));
        }
        let kind = ContentErrorKind::DanglingReference { id: id.0.clone() };
        self.push("body_plan", kind);
        Err(Rejected)
    }

    /// The size, if finite and above zero, or `None` if none is given; an error at `size`
    /// for a bad one.
    fn size(&mut self, size: Option<RawLength>) -> Result<Option<Length>, Rejected> {
        let Some(RawLength(length)) = size else {
            return Ok(None);
        };
        if length.0.is_finite() && length.0 > 0.0 {
            return Ok(Some(length));
        }
        self.push("size", ContentErrorKind::NotASize);
        Err(Rejected)
    }

    fn push(&mut self, field: &str, kind: ContentErrorKind) {
        self.errors.push(ContentError {
            file: self.sourced.file.clone(),
            json_path: JsonPath::creature_field(self.id, field),
            kind,
        });
    }
}
