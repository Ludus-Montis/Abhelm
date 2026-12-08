//! `cargo xtask schema`: the content schema is generated from the annotated raw content
//! types, the committed copy must match, and it gives the loader's verdict on every
//! fixture (spec 0004 step 10; Decisions 0004-7, 0105-1 to 0105-3).

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use abhelm_content::{ContentFile, load};
use jsonschema::Validator;
use serde_json::Value;
use support::{fixture, report, repository, write};

const SCHEMA: &str = "schema/content-file.schema.json";

/// The JSON Schema `format` values; any other is a generator's own (`double`, `int32`).
const STANDARD_FORMATS: [&str; 19] = [
    "date-time",
    "date",
    "time",
    "duration",
    "email",
    "idn-email",
    "hostname",
    "idn-hostname",
    "ipv4",
    "ipv6",
    "uri",
    "uri-reference",
    "iri",
    "iri-reference",
    "uuid",
    "uri-template",
    "json-pointer",
    "relative-json-pointer",
    "regex",
];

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

fn validator() -> Validator {
    jsonschema::validator_for(&committed_schema()).expect("the schema compiles")
}

fn schema_accepts(validator: &Validator, instance: &Value) -> bool {
    validator.is_valid(instance)
}

fn loader_accepts(name: &str, instance: &Value) -> bool {
    let file = ContentFile {
        path: PathBuf::from(format!("content/creatures/{name}.json")),
        text: instance.to_string(),
    };
    load(&[file]).is_ok()
}

/// The JSON files in `directory`, sorted, each with its name and value.
fn json_files(directory: &Path) -> Vec<(PathBuf, Value)> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the directory is read")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no fixtures in {}", directory.display());
    paths
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("the fixture is read");
            let value = serde_json::from_str(&text).expect("the fixture is JSON");
            (path, value)
        })
        .collect()
}

fn fixtures(kind: &str) -> Vec<(PathBuf, Value)> {
    json_files(&repository().join("xtask/tests/fixtures/schema").join(kind))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .expect("a file name")
        .to_string_lossy()
        .into_owned()
}

/// Every committed content file: the JSON files under `content/`, at any depth.
fn content_files(directory: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the directory is read")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            content_files(&path, found);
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
    let creature = stale["$defs"]["Creature"]["properties"]
        .as_object_mut()
        .expect("Creature has properties");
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
fn schema_check_names_a_file_in_schema_that_is_not_generated() {
    let root = fixture("schema_check_names_a_file_in_schema_that_is_not_generated");
    let generated = schema_task(&[], &root);
    assert!(generated.status.success(), "{generated:?}");
    write(&root, "schema/old.schema.json", "{}\n");

    let output = schema_task(&["--check"], &root);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        report(&output).contains("schema/old.schema.json"),
        "{}",
        report(&output)
    );
}

#[test]
fn schema_check_passes_on_the_committed_schema() {
    let output = schema_task(&["--check"], &repository());
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn committed_content_files_pass_the_schema_and_do_not_name_it() {
    let validator = validator();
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
        assert!(
            instance.get("$schema").is_none(),
            "{} names its schema; the editor mapping does that (Decision 0105-3)",
            path.display()
        );
    }
}

#[test]
fn the_editor_maps_the_schema_to_content_files_at_any_depth() {
    let text = std::fs::read_to_string(repository().join(".vscode/settings.json"))
        .expect(".vscode/settings.json is committed");
    let settings: Value = serde_json::from_str(&text).expect("the settings are JSON");
    let mapped = settings["json.schemas"]
        .as_array()
        .expect("json.schemas is a list")
        .iter()
        .any(|mapping| {
            mapping["url"] == format!("./{SCHEMA}")
                && mapping["fileMatch"]
                    .as_array()
                    .is_some_and(|globs| globs.iter().any(|glob| glob == "content/**/*.json"))
        });
    assert!(
        mapped,
        "no mapping of {SCHEMA} to content/**/*.json: {settings}"
    );
}

#[test]
fn valid_and_invalid_fixtures_get_the_same_verdict_from_schema_and_loader() {
    let validator = validator();
    for (kind, expected) in [("valid", true), ("invalid", false)] {
        for (path, instance) in fixtures(kind) {
            let name = stem(&path);
            assert_eq!(
                schema_accepts(&validator, &instance),
                expected,
                "schema on {kind}/{name}"
            );
            assert_eq!(
                loader_accepts(&name, &instance),
                expected,
                "loader on {kind}/{name}"
            );
        }
    }
}

#[test]
fn loader_only_fixtures_pass_the_schema_fail_the_loader_and_say_why() {
    let validator = validator();
    for (path, instance) in fixtures("loader-only") {
        let name = stem(&path);
        assert!(
            schema_accepts(&validator, &instance),
            "schema rejects loader-only/{name}"
        );
        assert!(
            !loader_accepts(&name, &instance),
            "loader accepts loader-only/{name}"
        );
        let why = std::fs::read_to_string(path.with_extension("why")).unwrap_or_default();
        assert!(
            !why.trim().is_empty(),
            "loader-only/{name} needs a {name}.why naming why the schema can't check it"
        );
    }
}

#[test]
fn removing_or_nulling_any_entry_field_gets_the_same_verdict_from_schema_and_loader() {
    let validator = validator();
    for (path, instance) in fixtures("valid") {
        let name = stem(&path);
        let Some(sections) = instance.as_object() else {
            continue;
        };
        for (section, entries) in sections {
            let Some(entries) = entries.as_object() else {
                continue;
            };
            for (id, entry) in entries {
                for field in entry.as_object().expect("an entry is an object").keys() {
                    let mut removed = instance.clone();
                    removed[section][id]
                        .as_object_mut()
                        .expect("an entry is an object")
                        .remove(field);
                    let mut nulled = instance.clone();
                    nulled[section][id][field] = Value::Null;
                    for (change, variant) in [("removed", removed), ("null", nulled)] {
                        assert_eq!(
                            schema_accepts(&validator, &variant),
                            loader_accepts(&name, &variant),
                            "{name}: {section}.{id}.{field} {change}: schema and loader disagree"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_zero_wind_up_is_rejected_by_both_and_one_shorter_than_a_tick_by_the_loader_only() {
    let validator = validator();
    let zero = r#"{ "creatures": { "grey_wolf": { "description": "A grey wolf.", "wind_up": 0, "recovery": 0.6 } } }"#;
    let zero: Value = serde_json::from_str(zero).expect("JSON");
    assert!(!schema_accepts(&validator, &zero), "the schema accepts 0");
    assert!(!loader_accepts("grey_wolf", &zero), "the loader accepts 0");

    let gnat = r#"{ "creatures": { "gnat": { "description": "A gnat.", "wind_up": 0.0001, "recovery": 1.0 } } }"#;
    let gnat: Value = serde_json::from_str(gnat).expect("JSON");
    assert!(
        schema_accepts(&validator, &gnat),
        "the schema rejects 0.0001"
    );
    assert!(!loader_accepts("gnat", &gnat), "the loader accepts 0.0001");
}

#[test]
fn schema_names_are_glossary_terms_and_formats_are_standard() {
    let schema = committed_schema();
    let glossary = std::fs::read_to_string(repository().join("docs/reference/glossary.md"))
        .expect("the glossary reads");
    let terms: Vec<String> = glossary
        .lines()
        .filter_map(|line| line.strip_prefix("| "))
        .filter_map(|row| row.split(" |").next())
        .map(|term| term.replace(' ', "").to_lowercase())
        .collect();
    let title = schema["title"].as_str().expect("the schema has a title");
    let mut names = vec![title.to_owned()];
    names.extend(
        schema["$defs"]
            .as_object()
            .expect("the schema has $defs")
            .keys()
            .cloned(),
    );
    for name in names {
        assert!(!name.starts_with("Raw"), "{name} is a Rust name");
        assert!(
            terms.contains(&name.replace(' ', "").to_lowercase()),
            "{name} is not a glossary term"
        );
    }

    let mut formats = Vec::new();
    collect_formats(&schema, &mut formats);
    for format in formats {
        assert!(
            STANDARD_FORMATS.contains(&format.as_str()),
            "non-standard format {format}"
        );
    }
}

fn collect_formats(value: &Value, formats: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(format)) = map.get("format") {
                formats.push(format.clone());
            }
            map.values()
                .for_each(|value| collect_formats(value, formats));
        }
        Value::Array(items) => items
            .iter()
            .for_each(|value| collect_formats(value, formats)),
        _ => {}
    }
}

#[test]
fn schema_rejects_an_unknown_field_as_the_loader_does() {
    let text = r#"{ "creatures": { "grey_wolf": { "description": "A grey wolf.", "wind_up": 0.4, "recovery": 0.6, "colour": "grey" } } }"#;
    let instance: Value = serde_json::from_str(text).expect("JSON");
    let errors: Vec<String> = validator()
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(
        errors.iter().any(|error| error.contains("colour")),
        "the schema accepts an unknown field: {errors:?}"
    );
    assert!(
        !loader_accepts("grey_wolf", &instance),
        "the loader accepts an unknown field"
    );
}

#[test]
fn schema_rejects_a_parent_as_the_loader_does() {
    // Entries compose by reference and inherit nothing (Decision 0078-1).
    let text = r#"{ "creatures": { "dire_wolf": { "parent": "grey_wolf", "description": "A dire wolf.", "wind_up": 0.5, "recovery": 0.7 } } }"#;
    let instance: Value = serde_json::from_str(text).expect("JSON");
    let errors: Vec<String> = validator()
        .iter_errors(&instance)
        .map(|error| error.to_string())
        .collect();
    assert!(
        errors.iter().any(|error| error.contains("parent")),
        "the schema accepts a parent: {errors:?}"
    );
    assert!(
        !loader_accepts("dire_wolf", &instance),
        "the loader accepts a parent"
    );
}
