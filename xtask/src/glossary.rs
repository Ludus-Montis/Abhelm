//! `cargo xtask glossary [root]`: advisory (Decision 0009-1). Lists the public items in the
//! `src/` of `abhelm-api` and `abhelm-perception` whose name words don't appear in the glossary's
//! "Term" or "In code" column. clippy's `disallowed-names` and `banned-names` match whole
//! names, so a compound such as `CreatureManager` passes them; this catches its `Manager`.
//! It reports and never fails: a word may be fine, and the reviewer decides.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use syn::{Item, Visibility};

use crate::banned_names::collect_rust_files;

const GLOSSARY: &str = "docs/reference/glossary.md";
/// Where the project's vocabulary at the port is named: the crates' sources. Tests and their
/// fixtures are left out; their names describe a case, not the game.
const CHECKED_SOURCES: [&str; 2] = ["crates/abhelm-api/src", "crates/abhelm-perception/src"];
/// The glossary table columns that hold names: "Term" and "In code".
const NAME_COLUMNS: [usize; 2] = [1, 3];

/// A public item whose name holds words the glossary doesn't.
pub struct UnknownWords {
    pub path: PathBuf,
    pub item: String,
    pub words: Vec<String>,
}

/// Every public item with unknown words under `root`, in path order.
pub fn check(root: &Path) -> Result<Vec<UnknownWords>, String> {
    let glossary = std::fs::read_to_string(root.join(GLOSSARY))
        .map_err(|error| format!("{GLOSSARY}: {error}"))?;
    let known = vocabulary(&glossary);
    let mut files = Vec::new();
    for directory in CHECKED_SOURCES {
        collect_rust_files(&root.join(directory), &mut files).map_err(|error| error.to_string())?;
    }
    files.sort();
    let mut findings = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let file =
            syn::parse_file(&source).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut names = Vec::new();
        public_names(&file.items, &mut names);
        for item in names {
            let words: Vec<String> = name_words(&item)
                .into_iter()
                .filter(|word| !is_known(word, &known))
                .map(|word| capitalised(&word))
                .collect();
            if !words.is_empty() {
                findings.push(UnknownWords {
                    path: path.clone(),
                    item,
                    words,
                });
            }
        }
    }
    Ok(findings)
}

/// The lowercase words of the glossary's name columns.
fn vocabulary(glossary: &str) -> BTreeSet<String> {
    glossary
        .lines()
        .filter(|line| line.starts_with('|') && !line.starts_with("|---"))
        .flat_map(|line| {
            let cells: Vec<&str> = line.split('|').collect();
            NAME_COLUMNS
                .iter()
                .filter_map(|&column| cells.get(column).copied())
                .flat_map(name_words)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether `word`, or its singular, is known.
fn is_known(word: &str, known: &BTreeSet<String>) -> bool {
    known.contains(word)
        || word
            .strip_suffix('s')
            .is_some_and(|stem| known.contains(stem))
}

/// The names of the `pub` items in `items`, descending into inline modules.
fn public_names(items: &[Item], names: &mut Vec<String>) {
    for item in items {
        let (visibility, name) = match item {
            Item::Const(item) => (&item.vis, item.ident.to_string()),
            Item::Enum(item) => (&item.vis, item.ident.to_string()),
            Item::Fn(item) => (&item.vis, item.sig.ident.to_string()),
            Item::Static(item) => (&item.vis, item.ident.to_string()),
            Item::Struct(item) => (&item.vis, item.ident.to_string()),
            Item::Trait(item) => (&item.vis, item.ident.to_string()),
            Item::Type(item) => (&item.vis, item.ident.to_string()),
            Item::Union(item) => (&item.vis, item.ident.to_string()),
            Item::Mod(item) => {
                if let Some((_, inner)) = &item.content {
                    public_names(inner, names);
                }
                (&item.vis, item.ident.to_string())
            }
            _ => continue,
        };
        if matches!(visibility, Visibility::Public(_)) {
            names.push(name);
        }
    }
}

/// The lowercase words of a name in any case: `CreatureManager`, `perceived_view`, `MAX_HP`.
fn name_words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut previous_lower = false;
    for character in name.chars() {
        if !character.is_alphanumeric() {
            words.push(std::mem::take(&mut word));
            previous_lower = false;
            continue;
        }
        if character.is_uppercase() && previous_lower {
            words.push(std::mem::take(&mut word));
        }
        previous_lower = character.is_lowercase() || character.is_ascii_digit();
        word.extend(character.to_lowercase());
    }
    words.push(word);
    words.retain(|word| !word.is_empty());
    words
}

fn capitalised(word: &str) -> String {
    let mut characters = word.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(characters).collect()
    })
}

/// Runs the task on `root`; findings never fail it.
pub fn run(root: &Path) -> std::process::ExitCode {
    crate::conclude("glossary", check(root), |finding| {
        let words: Vec<String> = finding
            .words
            .iter()
            .map(|word| format!("`{word}`"))
            .collect();
        let message = format!(
            "{}: `{}`: {} not in {GLOSSARY}",
            crate::relative(&finding.path, root),
            finding.item,
            words.join(", ")
        );
        (message, false)
    })
}
