//! The launcher (Decision 0026-1): the composition root a frontend starts from.
//!
//! It loads a [`Scenario`] (a seed, a detail map, the starting actors and a command script) and the
//! content its actors reference ([`load_content`]). It builds the sim with each creature
//! spawned with its traits expanded and placed on its tile, puts it behind the port as a
//! [`SimPort`](abhelm_perception::sim_port::SimPort), runs the script through `dyn Port`, and
//! returns a [`RunRecord`]: the end snapshot, its
//! digest and each actor's resolutions. It sees truth, so only a frontend's binary root file
//! may name it (`xtask arch-check`); the frontend's own code sees only `abhelm-api`.

mod body_copy;
mod content_root;
mod knowledge;
mod map;
mod perception;
mod run_record;
mod scenario;
mod spawning;
#[cfg(feature = "showcase-truth")]
mod truth;

pub use content_root::{content_root, running_content_root};
pub use knowledge::{KnowledgeError, ScenarioAspect, ScenarioEvidence, ScenarioFact};
pub use map::{ScenarioMap, ScenarioPosition};
pub use run_record::{RunRecord, build, run, start};
pub use scenario::{
    Scenario, ScenarioActor, ScenarioCharacter, ScenarioCommand, ScenarioDirection, ScenarioError,
    ScriptEntry,
};
pub use spawning::load_content;
#[cfg(feature = "showcase-truth")]
pub use truth::truth;
