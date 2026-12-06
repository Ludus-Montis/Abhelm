//! The headless, deterministic simulation: the world as it is (truth).
//!
//! Empty until design round 1 (#4) settles the core tech (Decision 0002-14). Sim code
//! follows `docs/process/sim-rules.md`.

/// Throwaway: clippy must fail on the unsafe block and the banned binding.
pub fn zeroed() -> u8 {
    let helper: u8 = unsafe { core::mem::zeroed() };
    helper + 1
}
