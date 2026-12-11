//! The play session turns an intent into a command and advances the port (spec 0341 step 2).

use abhelm_api::{
    Advance, AdvanceError, Command, Direction, PerceivedView, Port, StopCondition, StopReason, Tick,
};
use abhelm_play::{Intent, PlaySession};

/// A port that records what it is given and answers with a numbered advance.
#[derive(Default)]
struct FakePort {
    calls: Vec<(Vec<Command>, StopCondition)>,
}

impl Port for FakePort {
    fn advance(
        &mut self,
        commands: Vec<Command>,
        until: StopCondition,
    ) -> Result<Advance, AdvanceError> {
        self.calls.push((commands, until));
        Ok(Advance {
            reason: StopReason::NeedsDecision,
            tick: Tick(self.calls.len() as u64),
            perceived: PerceivedView::default(),
        })
    }
}

#[test]
fn a_step_intent_gives_the_port_a_move_and_holds_the_advance() {
    let mut session = PlaySession::start(FakePort::default()).expect("the first advance");
    let ended = session
        .intend(Intent::Step(Direction::East))
        .expect("a step");
    assert!(!ended);
    let held = session.advance().clone();
    assert_eq!(
        session.port().calls.last(),
        Some(&(
            vec![Command::Move(Direction::East)],
            StopCondition::NeedsDecision
        ))
    );
    assert_eq!(held.tick, Tick(2));
}

#[test]
fn quit_ends_the_session_without_advancing() {
    let mut session = PlaySession::start(FakePort::default()).expect("the first advance");
    let ended = session.intend(Intent::Quit).expect("quit");
    assert!(ended);
    assert_eq!(session.port().calls.len(), 1, "only the opening advance");
}
