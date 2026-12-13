//! Actions: something an actor does over time (`docs/design/03-time-and-turns.md`).
//!
//! Spec 0004 step 6 starts with one, [`Action::Wait`], so actors have something to
//! schedule. Wind-up, resolve and recovery phases come with the combat design.

use abhelm_quantities::{Length, Seconds, Speed, Ticks};
use abhelm_storage::EntityId;

use crate::space::Direction;

/// How long a slay takes, authored until anatomy and combat give it a cause (Decision
/// 0341-5): one second.
pub const SLAY_DURATION: Ticks = Ticks(1000);

/// Something an actor does over time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Does nothing for the span, then is ready again.
    Wait(Ticks),
    /// Moves one tile, resolving at its end (Decision 0341-2): the mover enters the tile if
    /// it is on the map and holds nothing, and otherwise stays.
    Step(Direction),
    /// Kills, resolving at its end (Decision 0341-5): a living body on the actor's tile or an
    /// adjacent one gains the `Dead` state. Anything else, or nothing named, changes nothing;
    /// the time is spent either way.
    Slay(Option<EntityId>),
}

/// An actor cannot take the action: a step needs a walking pace, and it has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CannotWalk;

impl Action {
    /// How long the action takes, from starting it until the actor is ready again. A step is
    /// `step_length` over the actor's `pace`.
    ///
    /// # Errors
    /// [`CannotWalk`] for a step with no pace, or one that is zero, negative or too long to
    /// be a duration.
    pub fn duration(
        self,
        pace: Option<WalkingPace>,
        step_length: impl FnOnce(Direction) -> Length,
    ) -> Result<Ticks, CannotWalk> {
        match self {
            Action::Wait(span) => Ok(span),
            Action::Slay(_) => Ok(SLAY_DURATION),
            Action::Step(direction) => {
                let WalkingPace(pace) = pace.ok_or(CannotWalk)?;
                let seconds: Seconds = step_length(direction) / pace;
                Ticks::try_from_seconds(seconds).map_err(|_| CannotWalk)
            }
        }
    }
}

/// How fast an actor walks (a component), authored for now (Decision 0341-2).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WalkingPace(pub Speed);

/// The action the controlled character has started and not yet finished (a component). Only
/// an action that does something on resolving (a step, a slay) needs it; a wait leaves none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Underway(pub Action);

/// The action an actor takes again each time it is ready (a component).
///
/// A placeholder: until speed derivation (`docs/design/03`) lands, an actor that isn't the
/// controlled character repeats one action of fixed duration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RepeatAction(pub Action);
