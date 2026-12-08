//! `cargo xtask schema [--check] [root]`: writes the schemas generated from the content
//! types to `schema/`, or with `--check` fails on each file there that is stale, missing or
//! not generated (spec 0004 step 10; Decisions 0004-7, 0105-3).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_content::schema::{CONTENT_FILE_SCHEMA, content_file_schema};

/// Where the schemas live, under the root (Decision 0105-3).
const SCHEMA_DIRECTORY: &str = "schema";

/// Every generated schema: its path under the root, and its text.
fn generated() -> Vec<(PathBuf, String)> {
    let schema = content_file_schema();
    let mut text = serde_json::to_string_pretty(&schema).expect("a JSON value serialises");
    text.push('\n');
    vec![(Path::new(SCHEMA_DIRECTORY).join(CONTENT_FILE_SCHEMA), text)]
}

/// Each problem `--check` finds under `root`: a path and what is wrong with it.
fn problems(root: &Path) -> Vec<(PathBuf, &'static str)> {
    let generated = generated();
    let mut found: Vec<(PathBuf, &'static str)> = generated
        .iter()
        .filter(|(path, text)| std::fs::read_to_string(root.join(path)).ok().as_ref() != Some(text))
        .map(|(path, _)| {
            (
                path.clone(),
                "stale; run `cargo xtask schema` and commit it",
            )
        })
        .collect();
    let mut committed: Vec<PathBuf> = std::fs::read_dir(root.join(SCHEMA_DIRECTORY))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| Path::new(SCHEMA_DIRECTORY).join(entry.file_name()))
                .collect()
        })
        .unwrap_or_default();
    committed.sort();
    found.extend(
        committed
            .into_iter()
            .filter(|path| generated.iter().all(|(generated, _)| generated != path))
            .map(|path| (path, "not generated; remove it")),
    );
    found
}

/// Runs the task: `arguments` are `[--check] [root]`.
pub fn run(arguments: &[String], default_root: PathBuf) -> ExitCode {
    let check = arguments.iter().any(|argument| argument == "--check");
    let root = arguments
        .iter()
        .find(|argument| *argument != "--check")
        .map_or(default_root, PathBuf::from);
    if check {
        let problems = problems(&root);
        for (path, problem) in &problems {
            println!("{}: {problem}", path.display());
        }
        return if problems.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    for (path, text) in generated() {
        let target = root.join(&path);
        let written = target
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&target, text));
        if let Err(error) = written {
            eprintln!("schema: {}: {error}", path.display());
            return ExitCode::from(2);
        }
        println!("{}", path.display());
    }
    ExitCode::SUCCESS
}
