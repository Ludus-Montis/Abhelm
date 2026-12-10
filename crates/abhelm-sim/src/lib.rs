//! The headless, deterministic simulation: the world as it is (truth).
//!
//! Built by spec 0004 (core tech). Sim code follows `docs/process/sim-rules.md`.

pub mod action;
pub mod body;
pub mod event_log;
pub mod mind;
pub mod random;
pub mod resolution;
pub mod scheduler;
pub mod sim;
pub mod snapshot;
pub mod space;
pub mod traits;
