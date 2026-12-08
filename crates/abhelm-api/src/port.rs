//! The port trait: how a frontend advances the world (Decision 0004-5).

use crate::{Advance, AdvanceError, Command, StopCondition};

/// The world, as a frontend drives it: give commands, run until a stop condition holds.
pub trait Port {
    /// Applies `commands` now, then runs the world until `until` holds, and returns what the
    /// controlled character perceived.
    ///
    /// # Errors
    /// [`AdvanceError`]; a refused command or tick limit changes nothing.
    fn advance(
        &mut self,
        commands: Vec<Command>,
        until: StopCondition,
    ) -> Result<Advance, AdvanceError>;
}
