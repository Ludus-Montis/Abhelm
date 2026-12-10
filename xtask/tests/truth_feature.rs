//! `cargo xtask truth-feature`: no frontend and not the api enable the `showcase-truth`
//! feature (spec 0275 step 4, Decision 0275-3).

mod support;

use std::path::PathBuf;

use support::{fixture, report, repository, write, xtask};

/// A fixture workspace: the perception crate with the feature, and the three crates the
/// check reads, `abhelm-glyph` depending on perception with `glyph_features`.
fn workspace(test: &str, glyph_features: &str) -> PathBuf {
    let root = fixture(test);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\", \"frontends/*\"]\n",
    );
    let package = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n")
    };
    write(
        &root,
        "crates/abhelm-perception/Cargo.toml",
        &format!(
            "{}\n[features]\nshowcase-truth = []\n",
            package("abhelm-perception")
        ),
    );
    write(
        &root,
        "frontends/abhelm-glyph/Cargo.toml",
        &format!(
            "{}\n[dependencies]\nabhelm-perception = {{ path = \"../../crates/abhelm-perception\", features = [{glyph_features}] }}\n",
            package("abhelm-glyph")
        ),
    );
    write(
        &root,
        "frontends/abhelm-headless/Cargo.toml",
        &package("abhelm-headless"),
    );
    write(
        &root,
        "crates/abhelm-api/Cargo.toml",
        &package("abhelm-api"),
    );
    for crate_root in [
        "crates/abhelm-perception",
        "frontends/abhelm-glyph",
        "frontends/abhelm-headless",
        "crates/abhelm-api",
    ] {
        write(&root, &format!("{crate_root}/src/lib.rs"), "");
    }
    root
}

#[test]
fn no_frontend_and_not_the_api_enable_showcase_truth() {
    let output = xtask("truth-feature", &repository());
    assert!(output.status.success(), "{}", report(&output));
}

#[test]
fn a_frontend_enabling_showcase_truth_fails() {
    let root = workspace("truth_feature_glyph", "\"showcase-truth\"");
    let output = xtask("truth-feature", &root);
    assert_eq!(output.status.code(), Some(1), "{}", report(&output));
    let report = report(&output);
    assert!(report.contains("abhelm-glyph"), "{report}");
    assert!(!report.contains("abhelm-headless"), "{report}");
}

#[test]
fn a_frontend_without_it_passes() {
    let root = workspace("truth_feature_clean", "");
    let output = xtask("truth-feature", &root);
    assert!(output.status.success(), "{}", report(&output));
}
