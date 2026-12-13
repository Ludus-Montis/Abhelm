//! Spec 0344 step 4: a frontend finds `content/` beside its executable, else in the working
//! directory (Decision 0344-1).

#![expect(
    clippy::expect_used,
    reason = "the helpers panic on a broken fixture: a failed test is the point (Decision 0009-3)"
)]

use std::path::PathBuf;

use abhelm_scenario::{ScenarioError, content_root};

/// A fresh folder, with a `content/` in it when `with_content`.
fn folder(name: &str, with_content: bool) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("abhelm-content-root-{}-{name}", std::process::id()));
    drop(std::fs::remove_dir_all(&path));
    std::fs::create_dir_all(&path).expect("the folder is made");
    if with_content {
        std::fs::create_dir(path.join("content")).expect("content/ is made");
    }
    path
}

#[test]
fn content_beside_the_executable_is_the_root_when_the_working_directory_has_none() {
    let exe = folder("beside-only-exe", true);
    let working = folder("beside-only-working", false);
    assert_eq!(
        content_root(&exe, &working).expect("found"),
        exe.join("content")
    );
}

#[test]
fn the_executables_folder_wins_when_both_have_content() {
    let exe = folder("both-exe", true);
    let working = folder("both-working", true);
    assert_eq!(
        content_root(&exe, &working).expect("found"),
        exe.join("content")
    );
}

#[test]
fn the_working_directory_is_used_when_only_it_has_content() {
    let exe = folder("cwd-exe", false);
    let working = folder("cwd-working", true);
    assert_eq!(
        content_root(&exe, &working).expect("found"),
        working.join("content")
    );
}

#[test]
fn the_error_names_both_folders_when_neither_has_content() {
    let exe = folder("none-exe", false);
    let working = folder("none-working", false);
    let refused = content_root(&exe, &working).expect_err("neither has content/");
    assert!(
        matches!(refused, ScenarioError::NoContent { .. }),
        "{refused:?}"
    );
    let message = refused.to_string();
    for looked in [&exe, &working] {
        assert!(message.contains(&looked.display().to_string()), "{message}");
    }
}
