//! The launcher (Decision 0026-1): the composition root a frontend starts from.
//!
//! It loads a [`Scenario`] (a seed, the starting actors and a command script), builds the
//! sim and puts it behind the port as a [`SimPort`](abhelm_perception::sim_port::SimPort),
//! runs the script through `dyn Port`, and returns a [`RunRecord`]: the end snapshot, its
//! digest and each actor's resolutions. It sees truth, so only a frontend's binary root file
//! may name it (`xtask arch-check`); the frontend's own code sees only `abhelm-api`.

mod run_record;
mod scenario;

pub use run_record::{RunRecord, run};
pub use scenario::{Scenario, ScenarioActor, ScenarioCommand, ScenarioError, ScriptEntry};
