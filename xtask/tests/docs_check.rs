//! `cargo xtask docs [root]`: every link in `docs/index.md` resolves, and every page under
//! `docs/` is reachable from it (spec 0003 step 4).

mod support;

use support::{fixture, report, repository, write, xtask};

#[test]
fn linked_pages_pass() {
    let root = fixture("docs_linked");
    write(
        &root,
        "docs/index.md",
        "[Pitch](pitch.md) [Site](https://x.org)\n",
    );
    write(
        &root,
        "docs/pitch.md",
        "See [the index](decisions/INDEX.md#top).\n",
    );
    write(&root, "docs/decisions/INDEX.md", "# Index\n");
    let output = xtask("docs", &root);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_broken_link_in_the_index_fails() {
    let root = fixture("docs_broken");
    write(&root, "docs/index.md", "[Gone](gone.md)\n");
    let output = xtask("docs", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains("gone.md"), "{output:?}");
}

#[test]
fn an_orphaned_page_fails() {
    let root = fixture("docs_orphan");
    write(&root, "docs/index.md", "# Docs\n");
    write(&root, "docs/design/lost.md", "# Lost\n");
    let output = xtask("docs", &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("docs/design/lost.md"),
        "{output:?}"
    );
}

#[test]
fn the_repository_docs_pass() {
    let output = xtask("docs", &repository());
    assert!(output.status.success(), "{output:?}");
}
