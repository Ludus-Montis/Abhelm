//! The sim's own side of the entry contract (Decision 0004-5): what [`Sim::advance`] takes
//! and returns. Truth-side twins of the port's types (Decision 0039-1).
//!
//! [`Sim::advance`]: super::Sim::advance

use std::fmt;

use abhelm_quantities::{Tick, Ticks};

use crate::action::{Action, CannotWalk};
use crate::event_log::TickBeforeLast;
use crate::scheduler::TickOverflow;

/// A request to the sim, for the controlled character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    /// The controlled character starts `Action`; it needs a decision again when it ends.
    Act(Action),
}

/// When [`Sim::advance`](super::Sim::advance) returns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopCondition {
    /// When the controlled character needs a decision: at once if it already does.
    NeedsDecision,
    /// After this many ticks from the current one, whether or not an actor is ready then.
    TicksElapsed(Ticks),
    /// On this tick; at once if the clock is already there or past it.
    UntilTick(Tick),
}

/// Why [`Sim::advance`](super::Sim::advance) returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopReason {
    /// The controlled character needs a decision.
    NeedsDecision,
    /// The `TicksElapsed` span has passed.
    TicksElapsed,
    /// The `UntilTick` tick has been reached.
    TickReached,
    /// `NeedsDecision` was asked, but no controlled character is in the world to need one.
    NoControlledCharacter,
    /// `NeedsDecision` was asked, but the controlled character is dead and decides nothing
    /// more (Decision 0341-5).
    ControlledCharacterDead,
}

/// What one [`Sim::advance`](super::Sim::advance) call did: why it stopped, and when.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Advance {
    pub reason: StopReason,
    /// The clock when it stopped.
    pub tick: Tick,
}

/// A refused or failed [`Sim::advance`](super::Sim::advance). Bad input never panics the
/// sim (Decision 0009-3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvanceError {
    /// An `Act` came while the controlled character was busy, or two came at once. Nothing
    /// changed.
    NotAwaitingDecision,
    /// A `Step` for a character with no walking pace. Nothing changed.
    CannotWalk,
    /// A tick limit or an action's end would pass the last tick (Decision 0106-1).
    TickOverflow(TickOverflow),
    /// The event log refused an entry: a batch ran at a tick before the last logged one.
    TickBeforeLast(TickBeforeLast),
}

impl From<CannotWalk> for AdvanceError {
    fn from(_: CannotWalk) -> Self {
        AdvanceError::CannotWalk
    }
}

impl From<TickOverflow> for AdvanceError {
    fn from(overflow: TickOverflow) -> Self {
        AdvanceError::TickOverflow(overflow)
    }
}

impl From<TickBeforeLast> for AdvanceError {
    fn from(refused: TickBeforeLast) -> Self {
        AdvanceError::TickBeforeLast(refused)
    }
}

impl fmt::Display for AdvanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdvanceError::NotAwaitingDecision => {
                write!(
                    formatter,
                    "the controlled character is not awaiting a decision"
                )
            }
            AdvanceError::CannotWalk => write!(formatter, "the character has no walking pace"),
            AdvanceError::TickOverflow(overflow) => overflow.fmt(formatter),
            AdvanceError::TickBeforeLast(refused) => write!(
                formatter,
                "event at {:?} is before the last logged at {:?}",
                refused.appended, refused.last
            ),
        }
    }
}

impl std::error::Error for AdvanceError {}
