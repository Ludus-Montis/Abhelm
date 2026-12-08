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

use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// The workspace crates each named crate may depend on.
const ALLOW_LIST: [(&str, &[&str]); 7] = [
    ("abhelm-storage", &[]),
    ("abhelm-quantities", &[]),
    ("abhelm-sim", &["abhelm-storage", "abhelm-quantities"]),
    ("abhelm-content", &["abhelm-quantities"]),
    (
        "abhelm-perception",
        &["abhelm-sim", "abhelm-api", "abhelm-quantities"],
    ),
    ("abhelm-api", &["abhelm-quantities"]),
    ("xtask", &["abhelm-content"]),
];
/// External crates only the named workspace crates may depend on.
const CONFINED: [(&str, &[&str]); 1] = [("hecs", &["abhelm-storage"])];
/// The directory whose crates are frontends.
const FRONTENDS: &str = "frontends";
/// The workspace crates a frontend may depend on.
const FRONTEND_ALLOW_LIST: &[&str] = &["abhelm-api"];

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
}

/// One workspace member, as `cargo metadata` describes it.
struct Member {
    name: String,
    is_frontend: bool,
    dependencies: Vec<String>,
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
    violations.sort();
    violations.dedup();
    Ok(violations)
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
        .map(|package| Member {
            name: package["name"].as_str().unwrap_or_default().to_owned(),
            is_frontend: Path::new(package["manifest_path"].as_str().unwrap_or_default())
                .strip_prefix(workspace_root)
                .is_ok_and(|relative| relative.starts_with(FRONTENDS)),
            dependencies: package["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|dependency| dependency["name"].as_str())
                .map(str::to_owned)
                .collect(),
        })
        .collect())
}
