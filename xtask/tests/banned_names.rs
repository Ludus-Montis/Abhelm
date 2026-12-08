//! `cargo xtask banned-names`: no item, module or file takes a generic name (Decision 0009-1).
//!
//! clippy's `disallowed-names` covers bindings; this covers what it misses (#15).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A fresh source tree under the target's scratch directory, with one file.
fn tree(test: &str, file: &str, source: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&root);
    let path = root.join("crates/abhelm-sim/src").join(file);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("the tree is created");
    std::fs::write(path, source).expect("the file is written");
    root
}

fn banned_names(root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("banned-names")
        .arg(root)
        .output()
        .expect("xtask starts")
}

#[test]
fn a_function_named_helper_fails() {
    // Names are spliced in so this file itself passes the check.
    let source = format!("pub fn {}() -> u8 {{\n    1\n}}\n", "helper");
    let root = tree("function", "lib.rs", &source);
    let output = banned_names(&root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("lib.rs:1: `helper`"), "{report}");
}

#[test]
fn a_module_file_named_utils_fails() {
    let root = tree("file", "utils.rs", "//! Odds and ends.\n");
    let output = banned_names(&root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("`utils`"));
}

#[test]
fn a_glossary_exception_with_a_reason_passes() {
    let source = format!(
        "impl Order {{\n    // glossary-exception: only called as Order::process\n    fn {}(&self) {{}}\n}}\n",
        "process"
    );
    let output = banned_names(&tree("exception", "lib.rs", &source));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn descriptive_names_pass() {
    let source = "pub struct Wound;\npub fn resolve_wound() {}\nlet helper_count = 2;\n";
    let output = banned_names(&tree("clean", "lib.rs", source));
    assert!(output.status.success(), "{output:?}");
}
