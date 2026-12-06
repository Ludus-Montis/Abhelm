//! Fixture trees for the xtask's checks: each test writes a small workspace under the
//! target's scratch directory and runs a task against it.

#![allow(dead_code, reason = "each test crate uses part of the support module")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The repository root.
pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A fresh, empty fixture directory named after the test.
pub fn fixture(test: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the fixture is created");
    root
}

/// Writes `contents` at `relative` under `root`, creating its directories.
pub fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("the directory is created");
    std::fs::write(path, contents).expect("the file is written");
}

/// Runs `cargo xtask <task> <root>`.
pub fn xtask(task: &str, root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg(task)
        .arg(root)
        .output()
        .expect("xtask starts")
}

/// The task's standard output.
pub fn report(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}
