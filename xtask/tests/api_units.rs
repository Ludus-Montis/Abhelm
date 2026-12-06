//! `cargo xtask api-units`: no public field of a bare float type in `abhelm-api`; units are
//! types (Decision 0009-2).

mod support;

use std::path::PathBuf;

use support::{fixture, report, repository, write, xtask};

fn api(test: &str, source: &str) -> PathBuf {
    let root = fixture(test);
    write(&root, "crates/abhelm-api/src/lib.rs", source);
    root
}

#[test]
fn a_public_f32_field_fails() {
    let root = api("bare_f32", "pub struct Wound {\n    pub depth: f32,\n}\n");
    let output = xtask("api-units", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("Wound.depth"), "{output:?}");
}

#[test]
fn a_public_f64_inside_another_type_fails() {
    let source =
        "pub mod body {\n    pub struct Wound {\n        pub depths: Vec<f64>,\n    }\n}\n";
    let output = xtask("api-units", &api("nested_f64", source));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("Wound.depths"), "{output:?}");
}

#[test]
fn a_public_quantity_field_passes() {
    let source = "pub struct Metres(f64);\npub struct Wound {\n    pub depth: Metres,\n}\n";
    let output = xtask("api-units", &api("quantity", source));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_private_f32_field_passes() {
    let source = "pub struct Wound {\n    depth: f32,\n}\n";
    let output = xtask("api-units", &api("private", source));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn the_repository_passes() {
    let output = xtask("api-units", &repository());
    assert!(output.status.success(), "{output:?}");
}
