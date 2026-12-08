//! `cargo xtask size-check`: no file over 300 lines in the sim, storage, perception and api crates;
//! elsewhere a long file is only reported (spec 0003 step 2).

mod support;

use support::{fixture, report, repository, write, xtask};

fn lines(count: usize) -> String {
    "// line\n".repeat(count)
}

#[test]
fn a_301_line_file_in_the_sim_fails() {
    let root = fixture("sim_301");
    write(&root, "crates/abhelm-sim/src/lib.rs", &lines(301));
    let output = xtask("size-check", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("crates/abhelm-sim/src/lib.rs: 301 lines"),
        "{output:?}"
    );
}

#[test]
fn a_300_line_file_in_the_sim_passes() {
    let root = fixture("sim_300");
    write(&root, "crates/abhelm-sim/src/lib.rs", &lines(300));
    let output = xtask("size-check", &root);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_301_line_file_in_a_frontend_is_only_reported() {
    let root = fixture("frontend_301");
    write(&root, "frontends/abhelm-glyph/src/main.rs", &lines(301));
    let output = xtask("size-check", &root);
    assert!(output.status.success(), "{output:?}");
    assert!(
        report(&output).contains("frontends/abhelm-glyph/src/main.rs: 301 lines"),
        "{output:?}"
    );
}

#[test]
fn the_repository_passes() {
    let output = xtask("size-check", &repository());
    assert!(output.status.success(), "{output:?}");
}
