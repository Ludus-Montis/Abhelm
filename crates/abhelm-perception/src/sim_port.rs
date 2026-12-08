//! The adapter from the port to the sim (Decision 0039-1): [`SimPort`] implements
//! [`abhelm_api::Port`] by mapping port commands to sim commands and the sim's result to
//! what the controlled character perceives.

use abhelm_api as port;
use abhelm_sim::action::Action;
use abhelm_sim::sim::{self, Sim};

/// A [`Sim`] behind the port. Whoever starts a frontend builds one and hands it over as a
/// `dyn Port`; the frontend never names the sim.
pub struct SimPort {
    sim: Sim,
}

impl SimPort {
    /// Puts `sim` behind the port.
    pub fn new(sim: Sim) -> Self {
        Self { sim }
    }

    /// The sim behind the port (truth): for perception and tests, never for a frontend.
    pub fn sim(&self) -> &Sim {
        &self.sim
    }
}

impl port::Port for SimPort {
    fn advance(
        &mut self,
        commands: Vec<port::Command>,
        until: port::StopCondition,
    ) -> Result<port::Advance, port::AdvanceError> {
        let commands = commands.into_iter().map(to_sim_command).collect();
        self.sim
            .advance(commands, to_sim_stop_condition(until))
            .map(perceive)
            .map_err(to_port_error)
    }
}

fn to_sim_command(command: port::Command) -> sim::Command {
    match command {
        port::Command::Wait(span) => sim::Command::Act(Action::Wait(span)),
    }
}

fn to_sim_stop_condition(until: port::StopCondition) -> sim::StopCondition {
    match until {
        port::StopCondition::NeedsDecision => sim::StopCondition::NeedsDecision,
        port::StopCondition::TicksElapsed(span) => sim::StopCondition::TicksElapsed(span),
        port::StopCondition::UntilTick(tick) => sim::StopCondition::UntilTick(tick),
    }
}

/// What the controlled character perceived of an advance. Nothing yet beyond why and when
/// it stopped.
fn perceive(advance: sim::Advance) -> port::Advance {
    let reason = match advance.reason {
        sim::StopReason::NeedsDecision => port::StopReason::NeedsDecision,
        sim::StopReason::TicksElapsed => port::StopReason::TicksElapsed,
        sim::StopReason::TickReached => port::StopReason::TickReached,
        sim::StopReason::NoControlledCharacter => port::StopReason::NoControlledCharacter,
    };
    port::Advance {
        reason,
        tick: advance.tick,
        perceived: port::PerceivedView::default(),
    }
}

fn to_port_error(error: sim::AdvanceError) -> port::AdvanceError {
    match error {
        sim::AdvanceError::NotAwaitingDecision => port::AdvanceError::NotAwaitingDecision,
        sim::AdvanceError::TickOverflow(_) => port::AdvanceError::PastLastTick,
        sim::AdvanceError::TickBeforeLast(_) => port::AdvanceError::SimFault,
    }
}
