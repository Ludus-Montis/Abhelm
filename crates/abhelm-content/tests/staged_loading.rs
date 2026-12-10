//! Spec 0004 step 8: staged content loading, composed by reference with no templates
//! (Decisions 0004-7, 0078-1).

use std::path::PathBuf;

use abhelm_content::{ContentError, ContentErrorKind, ContentFile, CreatureId, JsonPath, load};
use abhelm_quantities::Ticks;

fn file(path: &str, text: &str) -> ContentFile {
    ContentFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

fn wolves() -> ContentFile {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/creatures/wolves.json"
    );
    ContentFile::read(PathBuf::from(path)).expect("the committed wolves file reads")
}

/// The body plan the wolves name (spec 0137 step 2).
fn quadruped() -> ContentFile {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/body_plans/quadruped.json"
    );
    ContentFile::read(PathBuf::from(path)).expect("the committed quadruped file reads")
}

/// The traits the wolves list (spec 0078 step 1).
fn fire_traits() -> ContentFile {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/traits/fire.json"
    );
    ContentFile::read(PathBuf::from(path)).expect("the committed fire traits file reads")
}

/// The trait the grey wolf lists, `fears_fire` (spec 0137 step 12).
fn know_your_enemy_traits() -> ContentFile {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/traits/know_your_enemy.json"
    );
    ContentFile::read(PathBuf::from(path)).expect("the committed know-your-enemy traits read")
}

fn errors_of(files: &[ContentFile]) -> Vec<ContentError> {
    load(files).expect_err("the load fails").errors
}

#[test]
fn grey_wolf_loads_with_seconds_converted_to_ticks() {
    let content = load(&[
        wolves(),
        fire_traits(),
        know_your_enemy_traits(),
        quadruped(),
    ])
    .expect("the wolves load");
    let grey_wolf = &content.creatures[&CreatureId::from("grey_wolf")];

    assert_eq!(grey_wolf.description, "A grey wolf.");
    // 0.4 s and 0.6 s are 400 and 600 ticks of 1 ms.
    assert_eq!(grey_wolf.wind_up, Ticks(400));
    assert_eq!(grey_wolf.recovery, Ticks(600));
}

#[test]
fn a_parent_key_is_an_unknown_field() {
    let errors = errors_of(&[file(
        "content/creatures/dire.json",
        r#"{ "creatures": { "dire_wolf": { "parent": "grey_wolf", "description": "x", "wind_up": 1.0, "recovery": 1.0 } } }"#,
    )]);

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.creatures.dire_wolf.parent")
    );
    assert!(
        matches!(&errors[0].kind, ContentErrorKind::Malformed { message } if message.contains("unknown field `parent`")),
        "{}",
        errors[0]
    );
}

#[test]
fn errors_in_two_files_are_all_reported_with_file_and_json_path() {
    let errors = errors_of(&[
        file(
            "content/creatures/a.json",
            r#"{ "creatures": { "wolf": { "description": "x", "wind_up": 1.0, "recovery": 1.0, "colour": "grey" } } }"#,
        ),
        file(
            "content/creatures/b.json",
            r#"{ "creatures": { "fox": { "description": "x", "wind_up": 1.0 } } }"#,
        ),
    ]);

    assert_eq!(errors.len(), 2, "{errors:?}");
    let unknown = &errors[0];
    assert_eq!(unknown.file, PathBuf::from("content/creatures/a.json"));
    assert_eq!(unknown.json_path, JsonPath::from("$.creatures.wolf.colour"));
    assert!(
        matches!(&unknown.kind, ContentErrorKind::Malformed { message } if message.contains("colour")),
        "{unknown}"
    );
    let missing = &errors[1];
    assert_eq!(missing.file, PathBuf::from("content/creatures/b.json"));
    assert_eq!(
        missing.json_path,
        JsonPath::from("$.creatures.fox.recovery")
    );
    assert_eq!(missing.kind, ContentErrorKind::MissingField);
}

#[test]
fn seconds_that_cannot_become_ticks_are_reported_at_their_path() {
    let errors = errors_of(&[file(
        "content/creatures/short.json",
        r#"{ "creatures": { "gnat": { "description": "x", "wind_up": 0.0001, "recovery": 1.0 } } }"#,
    )]);

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].json_path,
        JsonPath::from("$.creatures.gnat.wind_up")
    );
    assert!(matches!(
        errors[0].kind,
        ContentErrorKind::TickConversion(_)
    ));
}

#[test]
fn reversed_file_order_gives_equal_checked_content() {
    let files = vec![
        wolves(),
        fire_traits(),
        know_your_enemy_traits(),
        quadruped(),
        file(
            "content/creatures/more.json",
            r#"{ "creatures": { "dire_wolf": { "description": "A dire wolf.", "wind_up": 0.5, "recovery": 1.5 } } }"#,
        ),
    ];
    let mut reversed = files.clone();
    reversed.reverse();

    assert_eq!(load(&files), load(&reversed));
    assert!(load(&files).is_ok());
}

#[test]
fn reversed_file_order_gives_equal_errors() {
    let files = vec![
        file(
            "content/creatures/a.json",
            r#"{ "creatures": { "a": { "description": "x", "wind_up": 1.0 } } }"#,
        ),
        file(
            "content/creatures/b.json",
            r#"{ "creatures": { "b": { "parent": "a" } } }"#,
        ),
        file(
            "content/creatures/z.json",
            r#"{ "creatures": { "a": { "description": "duplicate", "wind_up": 1.0, "recovery": 1.0 } } }"#,
        ),
    ];
    let mut reversed = files.clone();
    reversed.reverse();

    assert_eq!(errors_of(&files), errors_of(&reversed));
}
