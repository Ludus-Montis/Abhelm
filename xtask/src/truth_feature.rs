//! `cargo xtask truth-feature`: no frontend and not the api enable the `showcase-truth`
//! feature, the truth sidecar's (spec 0275 step 4, Decision 0275-3). Reads each crate's
//! resolved features with `cargo tree -e features`, so a feature enabled through any
//! dependency is caught, not only one named in its manifest.

use std::path::Path;
use std::process::Command;

/// The feature that builds `truth_of` into perception.
pub const FEATURE: &str = "showcase-truth";

/// The crates that must never build with it: the frontends and the port.
pub const GUARDED: [&str; 3] = ["abhelm-glyph", "abhelm-headless", "abhelm-api"];

/// The guarded crates under `root`'s workspace whose feature tree includes [`FEATURE`].
///
/// # Errors
/// A message if `cargo tree` can't run or fails for a crate.
pub fn check(root: &Path) -> Result<Vec<&'static str>, String> {
    let manifest = root.join("Cargo.toml");
    let mut enabling = Vec::new();
    for package in GUARDED {
        let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
            .args(["tree", "-e", "features", "--prefix", "none", "-p", package])
            .arg("--manifest-path")
            .arg(&manifest)
            .output()
            .map_err(|error| format!("cargo tree: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "cargo tree -p {package}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        if String::from_utf8_lossy(&output.stdout).contains(&format!("\"{FEATURE}\"")) {
            enabling.push(package);
        }
    }
    Ok(enabling)
}
