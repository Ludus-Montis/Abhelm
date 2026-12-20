//! Commands: what a frontend asks of the controlled character.

use abhelm_quantities::{Tick, Ticks};

use crate::{Advance, AdvanceError, Port, StopCondition, Target};

/// A request from a frontend to the sim, for the controlled character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    /// Do nothing for the span; a decision is needed again when it ends.
    Wait(Ticks),
    /// Step one tile; a decision is needed again when the step ends. Never refused: a step
    /// into a held tile or off the map spends its time and stays (Decision 0341-2).
    Move(Direction),
    /// Kill what the target names, if it is a living body in reach when the slay ends
    /// (Decision 0341-5). Never refused, and nothing says whether it found a body: a ground,
    /// a percept no longer perceived or one out of reach spends the time and changes nothing.
    Slay(Target),
}

/// One of the eight ways to step to a neighbouring tile, as `TilePosition` is a place on the
/// grid. North is toward row 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    /// Toward row 0.
    North,
    /// Up and to the right.
    NorthEast,
    /// To the right.
    East,
    /// Down and to the right.
    SouthEast,
    /// Down.
    South,
    /// Down and to the left.
    SouthWest,
    /// To the left.
    West,
    /// Up and to the left.
    NorthWest,
}

/// A run's commands, each given at its tick. Entries are in tick order.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CommandScript {
    /// The commands and the ticks they are given at.
    pub entries: Vec<(Tick, Command)>,
}

impl CommandScript {
    /// Runs the script on `port` from its current state: advances to each entry's tick and
    /// gives its command there, then advances to `last`. The same script on the same state
    /// gives the same run (Decision 0004-5).
    ///
    /// # Errors
    /// The first [`AdvanceError`] the port returns; the run stops there.
    pub fn run(&self, port: &mut dyn Port, last: Tick) -> Result<Advance, AdvanceError> {
        let mut pending = Vec::new();
        for &(tick, command) in &self.entries {
            port.advance(std::mem::take(&mut pending), StopCondition::UntilTick(tick))?;
            pending.push(command);
        }
        port.advance(pending, StopCondition::UntilTick(last))
    }
}
