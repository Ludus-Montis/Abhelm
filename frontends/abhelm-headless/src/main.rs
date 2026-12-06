//! Runs the simulation without a view, for scenarios and replays.
//!
//! It sees the world only through [`abhelm_api`]. Empty until the sim has something to show.

use abhelm_api as _;

fn main() {
    println!(
        "abhelm-headless {}: nothing to show yet",
        env!("CARGO_PKG_VERSION")
    );
}
