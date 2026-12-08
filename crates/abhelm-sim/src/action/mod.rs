//! Actions: something an actor does over time (`docs/design/03-time-and-turns.md`).
//!
//! Spec 0004 step 6 starts with one, [`Action::Wait`], so actors have something to
//! schedule. Wind-up, resolve and recovery phases come with the combat design.

use abhelm_quantities::Ticks;

/// Something an actor does over time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Does nothing for the span, then is ready again.
    Wait(Ticks),
}

impl Action {
    /// How long the action takes, from starting it until the actor is ready again.
    pub fn duration(self) -> Ticks {
        match self {
            Action::Wait(span) => span,
        }
    }
}

/// The action an actor takes again each time it is ready (a component).
///
/// A placeholder: until speed derivation (`docs/design/03`) lands, an actor that isn't the
/// controlled character repeats one action of fixed duration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RepeatAction(pub Action);
