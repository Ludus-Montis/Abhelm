//! The sim, perception and api crates' lint tables (spec 0003 step 2): no unordered
//! collections (sim rules) and the panic policy of Decision 0009-3, checked by running
//! clippy on a fixture that copies the real `abhelm-sim` manifest and `clippy.toml`.

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{fixture, repository, write};

fn copy(root: &Path, relative: &str) -> String {
    std::fs::read_to_string(repository().join(relative)).unwrap_or_else(|_| {
        panic!("{relative} is readable from {}", root.display());
    })
}

/// `manifest` without its dependency tables: the fixture checks the lint tables alone, and
/// holds none of the crates the sim depends on.
fn without_dependencies(manifest: &str) -> String {
    let mut kept = String::new();
    let mut in_dependencies = false;
    for line in manifest.lines() {
        if line.starts_with('[') {
            in_dependencies = line.ends_with("dependencies]");
        }
        if !in_dependencies {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// A one-crate workspace holding the real `abhelm-sim` manifest (its lint tables, without
/// dependencies) and `source` as its lib.
fn sim(test: &str, source: &str) -> PathBuf {
    let root = fixture(test);
    let manifest = copy(&root, "Cargo.toml");
    let members = manifest
        .lines()
        .find(|line| line.starts_with("members"))
        .expect("the workspace lists its members");
    write(
        &root,
        "Cargo.toml",
        &manifest.replace(members, "members = [\"crates/abhelm-sim\"]"),
    );
    for file in ["clippy.toml", "rust-toolchain.toml"] {
        write(&root, file, &copy(&root, file));
    }
    let sim_manifest = "crates/abhelm-sim/Cargo.toml";
    write(
        &root,
        sim_manifest,
        &without_dependencies(&copy(&root, sim_manifest)),
    );
    write(&root, "crates/abhelm-sim/src/lib.rs", source);
    root
}

/// Clippy on all targets, without `-D warnings`: a failure means the lint is denied.
fn clippy(root: &Path) -> Output {
    Command::new("cargo")
        .args([
            "clippy",
            "--offline",
            "--all-targets",
            "--quiet",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .expect("cargo starts")
}

fn diagnostics(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_hash_map_in_the_sim_fails() {
    let source = "//! Fixture.\nuse std::collections::HashMap;\n\n/// A count.\npub fn count() -> usize {\n    HashMap::<u8, u8>::new().len()\n}\n";
    let output = clippy(&sim("hash_map", source));
    assert!(!output.status.success(), "{output:?}");
    assert!(
        diagnostics(&output).contains("disallowed_types"),
        "{output:?}"
    );
}

#[test]
fn an_unwrap_in_sim_code_fails() {
    let source = "//! Fixture.\n\n/// The first value.\n///\n/// # Panics\n/// On an empty slice.\npub fn first(values: &[u8]) -> u8 {\n    values.first().copied().unwrap()\n}\n";
    let output = clippy(&sim("unwrap", source));
    assert!(!output.status.success(), "{output:?}");
    assert!(diagnostics(&output).contains("unwrap_used"), "{output:?}");
}

#[test]
fn an_unwrap_in_a_test_passes() {
    let source = "//! Fixture.\n\n/// The first value.\npub fn first(values: &[u8]) -> Option<u8> {\n    values.first().copied()\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn the_first_of_one_is_it() {\n        assert_eq!(super::first(&[1]).unwrap(), 1);\n    }\n}\n";
    let output = clippy(&sim("unwrap_in_test", source));
    assert!(output.status.success(), "{output:?}");
    assert!(!diagnostics(&output).contains("warning"), "{output:?}");
}
