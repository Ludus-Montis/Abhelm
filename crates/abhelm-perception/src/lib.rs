//! Turns simulation truth into what a character perceives and believes.
//!
//! It is the adapter of a hexagonal layering (Decision 0039-1): it reads [`abhelm_sim`] and
//! implements the port, [`abhelm_api::Port`], in [`sim_port`]. Perception runs as stages,
//! sense → recognise → present; [`sense`] is the first,
//! [`recognise`] the second and [`present`] the third. Nothing but a frontend's
//! launcher builds on it.

pub mod present;
pub mod recognise;
pub mod sense;
pub mod sim_port;
#[cfg(feature = "showcase-truth")]
pub mod truth;
