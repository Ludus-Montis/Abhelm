//! Turns simulation truth into what a character perceives and believes.
//!
//! It is the adapter of a hexagonal layering (Decision 0039-1): it reads [`abhelm_sim`] and
//! implements the port, [`abhelm_api::Port`], in [`sim_port`]. Nothing but a frontend's
//! launcher builds on it.

pub mod sim_port;
