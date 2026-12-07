//! Spec 0004 step 8: staged content loading with templates (Decision 0004-7).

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

fn errors_of(files: &[ContentFile]) -> Vec<ContentError> {
    load(files).expect_err("the load fails").errors
}

#[test]
fn template_chain_flattens_by_field_override() {
    let content = load(&[wolves()]).expect("the wolves load");
    let grey_wolf = &content.creatures[&CreatureId::from("grey_wolf")];
    let beast = &content.creatures[&CreatureId::from("beast")];
    let canine = &content.creatures[&CreatureId::from("canine")];

    // Beast's field, untouched down the chain.
    assert_eq!(grey_wolf.recovery, beast.recovery);
    // Canine's override.
    assert_eq!(grey_wolf.wind_up, canine.wind_up);
    assert_ne!(canine.wind_up, beast.wind_up);
    // Its own override.
    assert_eq!(grey_wolf.description, "A grey wolf.");
    // Seconds became ticks: 0.4 s is 400 ticks of 1 ms.
    assert_eq!(grey_wolf.wind_up, Ticks(400));
}

#[test]
fn errors_in_two_files_are_all_reported_with_file_and_json_path() {
    let errors = errors_of(&[
        file(
            "content/creatures/a.json",
            r#"{ "creatures": { "beast": { "description": "x", "wind_up": 1.0, "recovery": 1.0, "colour": "grey" } } }"#,
        ),
        file(
            "content/creatures/b.json",
            r#"{ "creatures": { "wolf": { "parent": "canine", "description": "x", "wind_up": 1.0, "recovery": 1.0 } } }"#,
        ),
    ]);

    assert_eq!(errors.len(), 2, "{errors:?}");
    let unknown = &errors[0];
    assert_eq!(unknown.file, PathBuf::from("content/creatures/a.json"));
    assert_eq!(
        unknown.json_path,
        JsonPath::from("$.creatures.beast.colour")
    );
    assert!(
        matches!(&unknown.kind, ContentErrorKind::Malformed { message } if message.contains("colour")),
        "{unknown}"
    );
    let dangling = &errors[1];
    assert_eq!(dangling.file, PathBuf::from("content/creatures/b.json"));
    assert_eq!(
        dangling.json_path,
        JsonPath::from("$.creatures.wolf.parent")
    );
    assert_eq!(
        dangling.kind,
        ContentErrorKind::DanglingReference {
            id: "canine".to_owned()
        }
    );
}

#[test]
fn template_cycle_fails_naming_the_cycle() {
    let errors = errors_of(&[file(
        "content/creatures/cycle.json",
        r#"{ "creatures": {
            "a": { "parent": "b", "description": "x", "wind_up": 1.0, "recovery": 1.0 },
            "b": { "parent": "a" }
        } }"#,
    )]);

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].kind,
        ContentErrorKind::TemplateCycle {
            cycle: vec![
                CreatureId::from("a"),
                CreatureId::from("b"),
                CreatureId::from("a")
            ]
        }
    );
    assert!(errors[0].to_string().contains("a → b → a"), "{}", errors[0]);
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
        file(
            "content/creatures/more.json",
            r#"{ "creatures": { "dire_wolf": { "parent": "grey_wolf", "recovery": 1.5 } } }"#,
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
            r#"{ "creatures": { "a": { "parent": "b", "description": "x", "wind_up": 1.0, "recovery": 1.0 } } }"#,
        ),
        file(
            "content/creatures/b.json",
            r#"{ "creatures": { "b": { "parent": "a" }, "c": { "parent": "missing" } } }"#,
        ),
        file(
            "content/creatures/z.json",
            r#"{ "creatures": { "a": { "description": "duplicate" } } }"#,
        ),
    ];
    let mut reversed = files.clone();
    reversed.reverse();

    assert_eq!(errors_of(&files), errors_of(&reversed));
}
