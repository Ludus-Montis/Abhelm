//! `cargo xtask arch-check`: a workspace crate depends only on the workspace crates its
//! allow-list names (spec 0003 step 2; the truth/belief split of Decision 0002-1).

mod support;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use support::{fixture, report, repository, write, xtask};

/// A fixture workspace: each member is `(path, workspace crates it depends on)`.
fn workspace(test: &str, members: &[(&str, &[&str])]) -> PathBuf {
    let root = fixture(test);
    let paths: Vec<String> = members
        .iter()
        .map(|(path, _)| format!("\"{path}\""))
        .collect();
    write(
        &root,
        "Cargo.toml",
        &format!(
            "[workspace]\nresolver = \"3\"\nmembers = [{}]\n",
            paths.join(", ")
        ),
    );
    for (path, dependencies) in members {
        let name = Path::new(path)
            .file_name()
            .expect("a name")
            .to_string_lossy();
        let mut manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"
        );
        for dependency in *dependencies {
            let target = members
                .iter()
                .find(|(other, _)| other.ends_with(dependency))
                .expect("the dependency is a member")
                .0;
            let relative = Path::new("../..").join(target);
            writeln!(
                manifest,
                "{dependency} = {{ path = \"{}\" }}",
                relative.display()
            )
            .expect("a String takes the line");
        }
        write(&root, &format!("{path}/Cargo.toml"), &manifest);
        write(&root, &format!("{path}/src/lib.rs"), "");
    }
    root
}

const SIM: (&str, &[&str]) = ("crates/abhelm-sim", &[]);
// The hexagonal layering (Decision 0039-1): the api is the port and depends on no truth
// crate; perception is the adapter that implements it over the sim.
const PERCEPTION: (&str, &[&str]) = ("crates/abhelm-perception", &["abhelm-sim", "abhelm-api"]);
const API: (&str, &[&str]) = ("crates/abhelm-api", &[]);

#[test]
fn a_frontend_depending_on_the_sim_fails_and_names_the_edge() {
    let glyph = ("frontends/abhelm-glyph", &["abhelm-api", "abhelm-sim"][..]);
    let root = workspace("frontend_to_sim", &[SIM, PERCEPTION, API, glyph]);
    let output = xtask("arch-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("abhelm-glyph -> abhelm-sim"),
        "{output:?}"
    );
}

#[test]
fn the_api_depending_on_perception_fails() {
    // The port depends on no adapter: perception implements it (Decision 0039-1).
    let perception = ("crates/abhelm-perception", &["abhelm-sim"][..]);
    let api = ("crates/abhelm-api", &["abhelm-perception"][..]);
    let root = workspace("api_to_perception", &[SIM, perception, api]);
    let output = xtask("arch-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("abhelm-api -> abhelm-perception"),
        "{output:?}"
    );
}

#[test]
fn the_api_depending_on_the_sim_fails() {
    let api = ("crates/abhelm-api", &["abhelm-sim"][..]);
    let root = workspace("api_to_sim", &[SIM, PERCEPTION, api]);
    let output = xtask("arch-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("abhelm-api -> abhelm-sim"),
        "{output:?}"
    );
}

#[test]
fn a_crate_without_an_allow_list_fails() {
    let root = workspace("unlisted", &[SIM, ("crates/abhelm-extra", &[])]);
    let output = xtask("arch-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("abhelm-extra"), "{output:?}");
}

#[test]
fn the_layered_fixture_passes() {
    let glyph = ("frontends/abhelm-glyph", &["abhelm-api"][..]);
    let root = workspace("layered", &[SIM, PERCEPTION, API, glyph]);
    let output = xtask("arch-check", &root);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn the_repository_passes() {
    let output = xtask("arch-check", &repository());
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn the_sim_depending_on_hecs_fails_and_names_the_edge() {
    let storage = ("crates/abhelm-storage", &[][..]);
    let sim = ("crates/abhelm-sim", &["abhelm-storage"][..]);
    let root = workspace("sim_to_hecs", &[storage, sim]);
    let manifest = root.join("crates/abhelm-sim/Cargo.toml");
    let mut text = std::fs::read_to_string(&manifest).expect("the fixture manifest");
    text.push_str("hecs = \"0.10\"\n");
    write(&root, "crates/abhelm-sim/Cargo.toml", &text);
    let output = xtask("arch-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("abhelm-sim -> hecs"), "{output:?}");
}

#[test]
fn storage_depending_on_hecs_passes() {
    let storage = ("crates/abhelm-storage", &[][..]);
    let sim = ("crates/abhelm-sim", &["abhelm-storage"][..]);
    let root = workspace("storage_to_hecs", &[storage, sim]);
    let manifest = root.join("crates/abhelm-storage/Cargo.toml");
    let mut text = std::fs::read_to_string(&manifest).expect("the fixture manifest");
    text.push_str("hecs = \"0.10\"\n");
    write(&root, "crates/abhelm-storage/Cargo.toml", &text);
    let output = xtask("arch-check", &root);
    assert!(output.status.success(), "{output:?}");
}
