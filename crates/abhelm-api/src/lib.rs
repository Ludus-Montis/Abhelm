//! The port: the world as the character understands it, never truth.
//!
//! Frontends depend on this crate only. It is the port of a hexagonal layering (Decision
//! 0039-1): it depends on no truth crate, only on `abhelm-quantities`, and defines what a
//! frontend may say ([`Command`]) and hear ([`Advance`]). `abhelm-perception` implements
//! [`Port`] over the sim; whoever starts a frontend hands it a `dyn Port`.

mod advance;
mod command;
mod perceived;
mod port;
mod target;

/// The clock's quantities, which commands and advances carry: a frontend names them from here,
/// never from `abhelm-quantities` (arch-check's frontend allow-list).
pub use abhelm_quantities::{Tick, Ticks};
pub use advance::{Advance, AdvanceError, StopCondition, StopReason};
pub use command::{Command, CommandScript, Direction};
pub use perceived::{
    Aspect, Description, Descriptor, IdentificationTier, Likeness, Motion, PartKindId,
    PerceivedElement, PerceivedGround, PerceivedView, Percept, PerceptId, Posture, Recognised,
    SizeComparison, SubjectId, TileInSight, TilePosition, TraitId, TrustMark,
};
pub use port::Port;
pub use target::Target;
