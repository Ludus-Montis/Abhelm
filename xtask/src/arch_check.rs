//! `cargo xtask arch-check [root]`: fails when a workspace crate depends on a workspace
//! crate outside its allow-list (spec 0003 step 2).
//!
//! The allow-lists are data, below. The layering is hexagonal (Decision 0039-1): the sim
//! holds truth; `abhelm-api` is the port, which depends on no truth crate; perception is the
//! adapter that implements the port over the sim; frontends see only the port (Decision
//! 0002-1, `docs/design/08-architecture-implications.md`). Every dependency kind counts, dev and
//! build included: a frontend's tests must not see truth either. External crates are
//! cargo-deny's concern, except the few confined to one crate below (the storage library
//! stays behind its facade, Decision 0004-1).
//!
//! A launcher is the composition root a frontend starts from (Decision 0026-1): it builds
//! the sim and its port and hands the frontend a `dyn Port`. A frontend may depend on one,
//! but only its binary's root file may name it; its library and tests see only the port.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::banned_names::collect_rust_files;

/// The workspace crates each named crate may depend on.
const ALLOW_LIST: [(&str, &[&str]); 10] = [
    ("abhelm-storage", &[]),
    ("abhelm-quantities", &[]),
    // Trait types and expansion, shared by content and the sim (Decision 0044-1).
    ("abhelm-traits", &[]),
    (
        "abhelm-sim",
        &["abhelm-storage", "abhelm-quantities", "abhelm-traits"],
    ),
    ("abhelm-content", &["abhelm-quantities", "abhelm-traits"]),
    (
        "abhelm-perception",
        &["abhelm-sim", "abhelm-api", "abhelm-quantities"],
    ),
    ("abhelm-api", &["abhelm-quantities"]),
    // Belief-side: sees only the port, so any frontend may share it (Decision 0341-1).
    ("abhelm-play", &["abhelm-api"]),
    (
        "abhelm-scenario",
        &[
            "abhelm-sim",
            "abhelm-perception",
            "abhelm-api",
            "abhelm-quantities",
            "abhelm-content",
            "abhelm-traits",
        ],
    ),
    ("xtask", &["abhelm-content"]),
];
/// External crates only the named workspace crates may depend on.
const CONFINED: [(&str, &[&str]); 1] = [("hecs", &["abhelm-storage"])];
/// The directory whose crates are frontends.
const FRONTENDS: &str = "frontends";
/// The workspace crates a frontend may depend on: the port, the belief-side crates (which
/// depend only on the port and each other, by their own allow-lists) and the launchers.
const FRONTEND_ALLOW_LIST: &[&str] = &["abhelm-api", "abhelm-play", "abhelm-scenario"];
/// The launchers: crates only a frontend's binary root file may name (Decision 0026-1).
const LAUNCHERS: [&str; 1] = ["abhelm-scenario"];

/// A breach of the layering.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Violation {
    /// `from` depends on `to`, which its allow-list doesn't name.
    Edge {
        from: String,
        to: String,
        allowed: &'static [&'static str],
    },
    /// `from` depends on `to`, an external crate confined to `owners`.
    Confined {
        from: String,
        to: String,
        owners: &'static [&'static str],
    },
    /// A crate that is neither in the allow-list table nor a frontend.
    Unlisted { name: String },
    /// A frontend file other than its binary's root names a launcher.
    LauncherOutsideBinary {
        frontend: String,
        launcher: &'static str,
        path: PathBuf,
    },
}

/// One workspace member, as `cargo metadata` describes it.
struct Member {
    name: String,
    is_frontend: bool,
    dependencies: Vec<String>,
    /// The package's directory.
    directory: PathBuf,
    /// The root source files of its binary targets.
    binary_roots: Vec<PathBuf>,
}

/// Every violation in the workspace at `root`, sorted.
pub fn check(root: &Path) -> Result<Vec<Violation>, String> {
    let members = members(root)?;
    let names: Vec<&str> = members.iter().map(|member| member.name.as_str()).collect();
    let mut violations = Vec::new();
    for member in &members {
        let Some(allowed) = allow_list(member) else {
            violations.push(Violation::Unlisted {
                name: member.name.clone(),
            });
            continue;
        };
        for dependency in &member.dependencies {
            if let Some(owners) = confined_to(dependency)
                && !owners.contains(&member.name.as_str())
            {
                violations.push(Violation::Confined {
                    from: member.name.clone(),
                    to: dependency.clone(),
                    owners,
                });
            }
            if names.contains(&dependency.as_str()) && !allowed.contains(&dependency.as_str()) {
                violations.push(Violation::Edge {
                    from: member.name.clone(),
                    to: dependency.clone(),
                    allowed,
                });
            }
        }
    }
    for member in members.iter().filter(|member| member.is_frontend) {
        violations.extend(launcher_violations(member)?);
    }
    violations.sort();
    violations.dedup();
    Ok(violations)
}

/// Each file of the frontend `member`, outside its binaries' root files, that names a
/// launcher it depends on.
fn launcher_violations(member: &Member) -> Result<Vec<Violation>, String> {
    let launchers: Vec<&'static str> = LAUNCHERS
        .into_iter()
        .filter(|launcher| member.dependencies.iter().any(|name| name == launcher))
        .collect();
    if launchers.is_empty() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    collect_rust_files(&member.directory, &mut files)
        .map_err(|error| format!("{}: {error}", member.directory.display()))?;
    files.sort();
    let mut violations = Vec::new();
    for path in files {
        if member.binary_roots.contains(&path) {
            continue;
        }
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        for launcher in &launchers {
            if names_crate(&source, launcher) {
                violations.push(Violation::LauncherOutsideBinary {
                    frontend: member.name.clone(),
                    launcher,
                    path: path
                        .strip_prefix(&member.directory)
                        .unwrap_or(&path)
                        .to_path_buf(),
                });
            }
        }
    }
    Ok(violations)
}

/// Whether `source` names the crate `name` (as its identifier, with `_` for `-`).
fn names_crate(source: &str, name: &str) -> bool {
    let identifier = name.replace('-', "_");
    source
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == identifier)
}

fn confined_to(dependency: &str) -> Option<&'static [&'static str]> {
    CONFINED
        .iter()
        .find(|(name, _)| *name == dependency)
        .map(|(_, owners)| *owners)
}

fn allow_list(member: &Member) -> Option<&'static [&'static str]> {
    if member.is_frontend {
        return Some(FRONTEND_ALLOW_LIST);
    }
    ALLOW_LIST
        .iter()
        .find(|(name, _)| *name == member.name)
        .map(|(_, allowed)| *allowed)
}

/// The workspace members, from `cargo metadata --no-deps`.
fn members(root: &Path) -> Result<Vec<Member>, String> {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let metadata: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cargo metadata output: {error}"))?;
    let workspace_root = Path::new(metadata["workspace_root"].as_str().unwrap_or_default());
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    Ok(packages
        .iter()
        .map(|package| {
            let manifest = Path::new(package["manifest_path"].as_str().unwrap_or_default());
            Member {
                name: package["name"].as_str().unwrap_or_default().to_owned(),
                is_frontend: manifest
                    .strip_prefix(workspace_root)
                    .is_ok_and(|relative| relative.starts_with(FRONTENDS)),
                directory: manifest.parent().unwrap_or(workspace_root).to_path_buf(),
                binary_roots: binary_roots(package),
                dependencies: package["dependencies"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|dependency| dependency["name"].as_str())
                    .map(str::to_owned)
                    .collect(),
            }
        })
        .collect())
}

/// The root source files of `package`'s binary targets, from `cargo metadata`.
fn binary_roots(package: &Value) -> Vec<PathBuf> {
    package["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|target| {
            target["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
        })
        .filter_map(|target| target["src_path"].as_str())
        .map(PathBuf::from)
        .collect()
}
