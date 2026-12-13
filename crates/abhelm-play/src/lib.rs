//! The play session: the player's side of a run (Decision 0341-1).
//!
//! It sees only `abhelm-api`, so every frontend can share it without seeing truth. A frontend
//! maps its input to an [`Intent`], gives it to the [`PlaySession`], and draws what the
//! session holds; it keeps no play state of its own.

mod target;

use abhelm_api::{Advance, AdvanceError, Command, Direction, Port, StopCondition, Target, Ticks};
pub use target::{LookCursor, TileStack};

/// What the player means by an input, before it is a command.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intent {
    /// Step one tile that way.
    Step(Direction),
    /// Do nothing for the span.
    Wait(Ticks),
    /// Move the look cursor one tile that way; it stays where it is if that tile is out of
    /// sight. Advances nothing.
    Look(Direction),
    /// Rest the target on the next entry of the cursor tile's stack. Advances nothing.
    Cycle,
    /// End the session.
    Quit,
}

/// The player's side of a run: the port, the last advance it returned, the look cursor and
/// the target it rests on.
pub struct PlaySession<P: Port> {
    port: P,
    advance: Advance,
    cursor: Option<LookCursor>,
    target: Option<Target>,
}

impl<P: Port> PlaySession<P> {
    /// Starts a session: advances `port` until the character needs a decision, and holds what
    /// it perceived.
    ///
    /// # Errors
    /// The [`AdvanceError`] the port returns.
    pub fn start(mut port: P) -> Result<Self, AdvanceError> {
        let advance = port.advance(Vec::new(), StopCondition::NeedsDecision)?;
        let mut session = Self {
            port,
            advance,
            cursor: None,
            target: None,
        };
        session.reset_to_self();
        Ok(session)
    }

    /// Puts the cursor on the self percept, which is then the target.
    fn reset_to_self(&mut self) {
        let view = &self.advance.perceived;
        self.cursor = LookCursor::on_self(view);
        self.target = view
            .percepts
            .iter()
            .find(|percept| percept.is_self)
            .map(|percept| Target::Percept(percept.id));
    }

    /// Keeps the target while it is still in its cursor tile's stack; otherwise falls back to
    /// that stack's first entry, or to the self percept when the tile is out of sight.
    fn settle(&mut self) {
        let stack = self.stack();
        if stack.entries.is_empty() {
            self.reset_to_self();
        } else if !self.target.is_some_and(|t| stack.entries.contains(&t)) {
            self.target = stack.entries.first().copied();
        }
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
            Intent::Look(direction) => {
                if let Some(cursor) = self.cursor {
                    let moved = cursor.moved(direction, &self.advance.perceived);
                    if moved != cursor {
                        self.cursor = Some(moved);
                        self.target = None;
                        self.settle();
                    }
                }
                return Ok(false);
            }
            Intent::Cycle => {
                let stack = self.stack();
                let next = self
                    .target
                    .and_then(|t| stack.entries.iter().position(|e| *e == t))
                    .map_or(0, |i| (i + 1) % stack.entries.len().max(1));
                self.target = stack.entries.get(next).copied();
                return Ok(false);
            }
            Intent::Step(direction) => Command::Move(direction),
            Intent::Wait(span) => Command::Wait(span),
        };
        self.advance = self
            .port
            .advance(vec![command], StopCondition::NeedsDecision)?;
        self.settle();
        Ok(false)
    }

    /// The tile the player is looking at; none when the character is on no tile.
    pub fn cursor(&self) -> Option<LookCursor> {
        self.cursor
    }

    /// Everything perceived on the cursor's tile (Decision 0341-3).
    pub fn stack(&self) -> TileStack {
        self.cursor.map_or(
            TileStack {
                entries: Vec::new(),
            },
            |cursor| TileStack::of(&self.advance.perceived, cursor.at),
        )
    }

    /// What a command acts on and Inspect shows: the stack entry the cursor rests on.
    pub fn target(&self) -> Option<Target> {
        self.target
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
