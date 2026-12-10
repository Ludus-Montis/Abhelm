//! `cargo xtask glossary [root]`: advisory. Reports the name words of the public items in
//! the `src/` of `abhelm-api` and `abhelm-perception` that the glossary doesn't hold
//! (Decision 0009-1). Tests and their fixtures are not checked.

mod support;

use support::{fixture, report, write, xtask};

const GLOSSARY: &str = "# Glossary

| Term | Meaning | In code | Side | Avoid | Source |
|---|---|---|---|---|---|
| Creature | A living body | `Creature` | truth | mob | 05 |
| Perceived view | What a frontend renders | `PerceivedView` (proposed) | belief | snapshot | 08 |
";

#[test]
fn an_unknown_word_in_a_compound_name_is_reported_and_passes() {
    let root = fixture("glossary_manager");
    write(&root, "docs/reference/glossary.md", GLOSSARY);
    write(
        &root,
        "crates/abhelm-api/src/lib.rs",
        "pub struct CreatureManager;\npub struct PerceivedView;\nstruct HiddenHelper;\n",
    );
    let output = xtask("glossary", &root);
    assert!(output.status.success(), "{output:?}");
    let report = report(&output);
    assert!(report.contains("`Manager`"), "{output:?}");
    assert!(report.contains("CreatureManager"), "{output:?}");
    assert!(!report.contains("`Creature`"), "{output:?}");
    assert!(!report.contains("PerceivedView"), "{output:?}");
    assert!(!report.contains("Hidden"), "{output:?}");
}

#[test]
fn known_words_report_nothing() {
    let root = fixture("glossary_known");
    write(&root, "docs/reference/glossary.md", GLOSSARY);
    write(
        &root,
        "crates/abhelm-perception/src/lib.rs",
        "pub mod view { pub fn perceived_creatures() {} }\n",
    );
    let output = xtask("glossary", &root);
    assert!(output.status.success(), "{output:?}");
    assert!(report(&output).is_empty(), "{output:?}");
}

#[test]
fn names_in_tests_are_not_checked() {
    let root = fixture("glossary_tests");
    write(&root, "docs/reference/glossary.md", GLOSSARY);
    write(
        &root,
        "crates/abhelm-perception/tests/fixtures/shapes.rs",
        "pub const FOUR_LEGS: u32 = 4;\npub fn snake() {}\n",
    );
    write(
        &root,
        "crates/abhelm-api/tests/view.rs",
        "pub struct ViewFixture;\n",
    );
    let output = xtask("glossary", &root);
    assert!(output.status.success(), "{output:?}");
    assert!(report(&output).is_empty(), "{output:?}");
}
