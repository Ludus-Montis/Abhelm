//! `cargo xtask schema`: the content schema is generated from the content types, the
//! committed copy must match, and it accepts and rejects what the loader does (spec 0004
//! step 10, Decision 0004-7).

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use abhelm_content::{ContentFile, load};
use serde_json::Value;
use support::{fixture, report, repository, write};

const SCHEMA: &str = "content/schema/content-file.schema.json";

fn schema_task(arguments: &[&str], root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("schema")
        .args(arguments)
        .arg(root)
        .output()
        .expect("xtask starts")
}

fn committed_schema() -> Value {
    let text = std::fs::read_to_string(repository().join(SCHEMA)).expect("the schema is committed");
    serde_json::from_str(&text).expect("the schema is JSON")
}

/// Every committed content file: the JSON files under `content/`, outside `content/schema/`.
fn content_files(directory: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the directory is read")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "schema") {
                content_files(&path, found);
            }
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            found.push(path);
        }
    }
}

#[test]
fn schema_check_names_a_stale_schema_file() {
    let root = fixture("schema_check_names_a_stale_schema_file");
    let generated = schema_task(&[], &root);
    assert!(generated.status.success(), "{generated:?}");

    // The committed copy predates a new field: the generated schema has one the copy lacks.
    let mut stale = committed_schema();
    let creature = stale["$defs"]["RawCreature"]["properties"]
        .as_object_mut()
        .expect("RawCreature has properties");
    assert!(creature.remove("recovery").is_some(), "{stale}");
    write(
        &root,
        SCHEMA,
        &serde_json::to_string_pretty(&stale).expect("JSON"),
    );

    let output = schema_task(&["--check"], &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(report(&output).contains(SCHEMA), "{}", report(&output));
}

#[test]
fn schema_check_passes_on_the_committed_schema() {
    let output = schema_task(&["--check"], &repository());
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn committed_content_files_pass_the_schema() {
    let validator = jsonschema::validator_for(&committed_schema()).expect("the schema compiles");
    let mut files = Vec::new();
    content_files(&repository().join("content"), &mut files);
    assert!(!files.is_empty(), "no content files found");
    for path in files {
        let text = std::fs::read_to_string(&path).expect("the file is read");
        let instance: Value = serde_json::from_str(&text).expect("the file is JSON");
        let errors: Vec<String> = validator
            .iter_errors(&instance)
            .map(|error| error.to_string())
            .collect();
        assert!(errors.is_empty(), "{}: {errors:?}", path.display());
        assert_eq!(
            instance["$schema"],
            "../schema/content-file.schema.json",
            "{} names its schema",
            path.display()
        );
    }
}

#[test]
fn schema_rejects_an_unknown_field_as_the_loader_does() {
    let text = r#"{
  "$schema": "../schema/content-file.schema.json",
  "creatures": {
    "grey_wolf": { "description": "A grey wolf.", "wind_up": 0.4, "recovery": 0.6, "colour": "grey" }
  }
}"#;
    let instance: Value = serde_json::from_str(text).expect("JSON");
    let validator = jsonschema::validator_for(&committed_schema()).expect("the schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(
        errors.iter().any(|error| error.contains("colour")),
        "the schema accepts an unknown field: {errors:?}"
    );

    let file = ContentFile {
        path: PathBuf::from("content/creatures/grey_wolf.json"),
        text: text.to_owned(),
    };
    assert!(
        load(&[file]).is_err(),
        "the loader accepts an unknown field"
    );
}

#[test]
fn schema_rejects_a_parent_as_the_loader_does() {
    // Entries compose by reference and inherit nothing (Decision 0078-1).
    let text = r#"{
  "creatures": {
    "dire_wolf": { "parent": "grey_wolf", "description": "A dire wolf.", "wind_up": 0.5, "recovery": 0.7 }
  }
}"#;
    let instance: Value = serde_json::from_str(text).expect("JSON");
    let validator = jsonschema::validator_for(&committed_schema()).expect("the schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(
        errors.iter().any(|error| error.contains("parent")),
        "the schema accepts a parent: {errors:?}"
    );
    let file = ContentFile {
        path: PathBuf::from("content/creatures/dire_wolf.json"),
        text: text.to_owned(),
    };
    assert!(load(&[file]).is_err(), "the loader accepts a parent");
}
