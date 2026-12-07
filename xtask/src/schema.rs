//! `cargo xtask schema [--check] [root]`: writes the content schema generated from the
//! content types to `content/schema/`, or with `--check` fails when the committed copy
//! differs (spec 0004 step 10, Decision 0004-7).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use abhelm_content::schema::{CONTENT_FILE_SCHEMA, content_file_schema};

/// Where the schemas live, under the root.
const SCHEMA_DIRECTORY: &str = "content/schema";

/// Every generated schema: its path under the root, and its text.
fn generated() -> Vec<(PathBuf, String)> {
    let schema = content_file_schema();
    let mut text = serde_json::to_string_pretty(&schema).expect("a JSON value serialises");
    text.push('\n');
    vec![(Path::new(SCHEMA_DIRECTORY).join(CONTENT_FILE_SCHEMA), text)]
}

/// The generated schemas whose committed copy under `root` is missing or differs.
fn stale(root: &Path) -> Vec<PathBuf> {
    generated()
        .into_iter()
        .filter(|(path, text)| std::fs::read_to_string(root.join(path)).ok().as_ref() != Some(text))
        .map(|(path, _)| path)
        .collect()
}

/// Runs the task: `arguments` are `[--check] [root]`.
pub fn run(arguments: &[String], default_root: PathBuf) -> ExitCode {
    let check = arguments.iter().any(|argument| argument == "--check");
    let root = arguments
        .iter()
        .find(|argument| *argument != "--check")
        .map_or(default_root, PathBuf::from);
    if check {
        let stale = stale(&root);
        for path in &stale {
            println!(
                "{}: stale; run `cargo xtask schema` and commit it",
                path.display()
            );
        }
        return if stale.is_empty() {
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
