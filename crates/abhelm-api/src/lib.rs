//! The port: the world as the character understands it, never truth.
//!
//! Frontends depend on this crate only. It is the port of a hexagonal layering (Decision
//! 0039-1): it depends on no truth crate, only on `abhelm-quantities`, and defines what a
//! frontend may say ([`Command`]) and hear ([`Advance`]). `abhelm-perception` implements
//! [`Port`] over the sim; whoever starts a frontend hands it a `dyn Port`.

mod advance;
mod command;
mod port;

pub use advance::{Advance, AdvanceError, PerceivedView, StopCondition, StopReason};
pub use command::{Command, CommandScript};
pub use port::Port;
