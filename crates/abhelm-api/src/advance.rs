//! When an advance stops, and what it returns.

use std::fmt;

use abhelm_quantities::{Tick, Ticks};

use crate::PerceivedView;

/// When [`Port::advance`](crate::Port::advance) returns. Clock modes (step, continuous) are
/// expressed as stop conditions by the frontend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopCondition {
    /// When the controlled character needs a decision: at once if it already does.
    NeedsDecision,
    /// After this many ticks from the current one, whether or not anything happens then.
    TicksElapsed(Ticks),
    /// On this tick; at once if the clock is already there or past it.
    UntilTick(Tick),
}

/// Why an advance returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopReason {
    /// The controlled character needs a decision.
    NeedsDecision,
    /// The `TicksElapsed` span has passed.
    TicksElapsed,
    /// The `UntilTick` tick has been reached.
    TickReached,
    /// `NeedsDecision` was asked, but there is no controlled character to need one.
    NoControlledCharacter,
    /// `NeedsDecision` was asked, but the controlled character is dead and decides nothing
    /// more (Decision 0341-5).
    ControlledCharacterDead,
}

/// What one advance did: why it stopped, when, and what was perceived.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Advance {
    /// Why it stopped.
    pub reason: StopReason,
    /// The clock when it stopped.
    pub tick: Tick,
    /// What the controlled character perceived.
    pub perceived: PerceivedView,
}

/// A refused or failed advance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvanceError {
    /// A command came while the controlled character was busy, or two came at once.
    NotAwaitingDecision,
    /// A step for a character that has no walking pace.
    CannotWalk,
    /// A tick limit or an action's end would pass the last tick.
    PastLastTick,
    /// The world broke one of its own rules: a bug, never bad input.
    SimFault,
}

impl fmt::Display for AdvanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            AdvanceError::NotAwaitingDecision => {
                "the controlled character is not awaiting a decision"
            }
            AdvanceError::CannotWalk => "the character cannot walk",
            AdvanceError::PastLastTick => "that would pass the last tick",
            AdvanceError::SimFault => "the sim broke one of its own rules",
        })
    }
}

impl std::error::Error for AdvanceError {}
