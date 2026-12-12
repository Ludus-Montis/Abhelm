//! Spec 0004 step 6, the port (Decision 0039-1): a command script drives any `Port`, and
//! port errors explain themselves. A recording port stands in for the sim, which this crate
//! cannot see.

use abhelm_api::{
    Advance, AdvanceError, Command, CommandScript, PerceivedView, Port, StopCondition, StopReason,
};
use abhelm_quantities::{Tick, Ticks};

/// Records every advance it is asked for, and refuses the one numbered `refuse`, if any.
#[derive(Default)]
struct RecordingPort {
    advances: Vec<(Vec<Command>, StopCondition)>,
    refuse: Option<usize>,
}

impl Port for RecordingPort {
    fn advance(
        &mut self,
        commands: Vec<Command>,
        until: StopCondition,
    ) -> Result<Advance, AdvanceError> {
        let number = self.advances.len();
        self.advances.push((commands, until));
        if self.refuse == Some(number) {
            return Err(AdvanceError::NotAwaitingDecision);
        }
        Ok(Advance {
            reason: StopReason::TickReached,
            tick: Tick(0),
            perceived: PerceivedView::default(),
        })
    }
}

fn script() -> CommandScript {
    CommandScript {
        entries: vec![
            (Tick(0), Command::Wait(Ticks(250))),
            (Tick(250), Command::Wait(Ticks(1000))),
        ],
    }
}

#[test]
fn a_script_gives_each_command_at_its_tick_then_runs_to_the_last() {
    let mut port = RecordingPort::default();

    script().run(&mut port, Tick(3000)).unwrap();

    assert_eq!(
        port.advances,
        vec![
            (Vec::new(), StopCondition::UntilTick(Tick(0))),
            (
                vec![Command::Wait(Ticks(250))],
                StopCondition::UntilTick(Tick(250))
            ),
            (
                vec![Command::Wait(Ticks(1000))],
                StopCondition::UntilTick(Tick(3000))
            ),
        ]
    );
}

#[test]
fn a_refused_advance_stops_the_script_there() {
    let mut port = RecordingPort {
        refuse: Some(1),
        ..RecordingPort::default()
    };

    let refused = script().run(&mut port, Tick(3000));

    assert_eq!(refused, Err(AdvanceError::NotAwaitingDecision));
    assert_eq!(port.advances.len(), 2, "nothing runs after the refusal");
}

#[test]
fn every_port_error_says_what_went_wrong() {
    let messages: Vec<String> = [
        AdvanceError::NotAwaitingDecision,
        AdvanceError::PastLastTick,
        AdvanceError::SimFault,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();

    assert!(messages.iter().all(|message| !message.is_empty()));
    assert_ne!(messages[0], messages[1]);
    assert_ne!(messages[1], messages[2]);
    assert_ne!(messages[0], messages[2]);
}

#[test]
fn a_step_without_a_walking_pace_says_so() {
    let message = AdvanceError::CannotWalk.to_string();

    assert!(!message.is_empty());
    assert_ne!(message, AdvanceError::SimFault.to_string());
}
