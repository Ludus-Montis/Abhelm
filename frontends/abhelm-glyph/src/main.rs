//! The glyph frontend: a terminal view of what the character believes.
//!
//! It sees the world only through [`abhelm_api`]. Empty until the sim has something to show.

use abhelm_api as _;

fn main() {
    println!(
        "abhelm-glyph {}: nothing to show yet",
        env!("CARGO_PKG_VERSION")
    );
}
