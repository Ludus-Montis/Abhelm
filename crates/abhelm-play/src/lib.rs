//! The play session: the player's side of a run (Decision 0341-1).
//!
//! It sees only `abhelm-api`, so every frontend can share it without seeing truth. A frontend
//! maps its input to an [`Intent`], gives it to the [`PlaySession`], and draws what the
//! session holds; it keeps no play state of its own.

use abhelm_api::{Advance, AdvanceError, Command, Direction, Port, StopCondition, Ticks};

/// What the player means by an input, before it is a command.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intent {
    /// Step one tile that way.
    Step(Direction),
    /// Do nothing for the span.
    Wait(Ticks),
    /// End the session.
    Quit,
}

/// The player's side of a run: the port, and the last advance it returned.
pub struct PlaySession<P: Port> {
    port: P,
    advance: Advance,
}

impl<P: Port> PlaySession<P> {
    /// Starts a session: advances `port` until the character needs a decision, and holds what
    /// it perceived.
    ///
    /// # Errors
    /// The [`AdvanceError`] the port returns.
    pub fn start(mut port: P) -> Result<Self, AdvanceError> {
        let advance = port.advance(Vec::new(), StopCondition::NeedsDecision)?;
        Ok(Self { port, advance })
    }

    /// Carries out `intent`: gives the port its command and advances until the character
    /// needs a decision again, holding the new advance. Returns whether the session has
    /// ended; a `Quit` ends it without advancing.
    ///
    /// # Errors
    /// The [`AdvanceError`] the port returns; the held advance stays as it was.
    pub fn intend(&mut self, intent: Intent) -> Result<bool, AdvanceError> {
        let command = match intent {
            Intent::Quit => return Ok(true),
            Intent::Step(direction) => Command::Move(direction),
            Intent::Wait(span) => Command::Wait(span),
        };
        self.advance = self
            .port
            .advance(vec![command], StopCondition::NeedsDecision)?;
        Ok(false)
    }

    /// The last advance the port returned.
    pub fn advance(&self) -> &Advance {
        &self.advance
    }

    /// The port the session drives.
    pub fn port(&self) -> &P {
        &self.port
    }
}
