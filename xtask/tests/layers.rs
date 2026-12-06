//! Smoke tests for the crate layering (ports and adapters, spec 0003 step 1).
//!
//! Each crate depends on exactly the workspace crates of the layer below it: the sim holds
//! truth, perception turns it into belief, `abhelm-api` is the port, and frontends see only
//! the port. Step 2's arch-check replaces these with a checked allow-list.

use std::path::Path;

/// The `abhelm-*` crates named in the `[dependencies]` table of a member's manifest.
fn workspace_dependencies(member: &str) -> Vec<String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(member)
        .join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest).expect("the member has a manifest");
    manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or_default()
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split(['.', '=', ' ']).next())
        .filter(|name| name.starts_with("abhelm-"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn sim_depends_on_no_workspace_crate() {
    assert!(workspace_dependencies("crates/abhelm-sim").is_empty());
}

#[test]
fn content_depends_on_no_workspace_crate() {
    assert!(workspace_dependencies("crates/abhelm-content").is_empty());
}

#[test]
fn perception_depends_on_the_sim() {
    assert_eq!(
        workspace_dependencies("crates/abhelm-perception"),
        ["abhelm-sim"]
    );
}

#[test]
fn api_depends_on_perception() {
    assert_eq!(
        workspace_dependencies("crates/abhelm-api"),
        ["abhelm-perception"]
    );
}

#[test]
fn glyph_depends_on_the_api_and_not_on_the_sim() {
    assert_eq!(
        workspace_dependencies("frontends/abhelm-glyph"),
        ["abhelm-api"]
    );
}

#[test]
fn headless_depends_on_the_api_and_not_on_the_sim() {
    assert_eq!(
        workspace_dependencies("frontends/abhelm-headless"),
        ["abhelm-api"]
    );
}
