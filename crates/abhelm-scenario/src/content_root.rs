//! Where a frontend finds `content/` (Decision 0344-1): an ordered search path.

use std::path::{Path, PathBuf};

use crate::ScenarioError;

/// The `content/` folder a frontend loads: the one beside its executable, else the working
/// directory's (a source checkout run through `cargo run`).
///
/// # Errors
/// [`ScenarioError::NoContent`], naming both folders it looked in, when neither holds one.
pub fn content_root(exe_dir: &Path, working_dir: &Path) -> Result<PathBuf, ScenarioError> {
    [exe_dir, working_dir]
        .into_iter()
        .map(|folder| folder.join("content"))
        .find(|candidate| candidate.is_dir())
        .ok_or_else(|| ScenarioError::NoContent {
            exe_dir: exe_dir.to_path_buf(),
            working_dir: working_dir.to_path_buf(),
        })
}

/// [`content_root`] for the running executable and the process's working directory.
///
/// # Errors
/// [`ScenarioError::Io`] if either can't be found, else as [`content_root`].
pub fn running_content_root() -> Result<PathBuf, ScenarioError> {
    let exe = std::env::current_exe().map_err(ScenarioError::Io)?;
    let working = std::env::current_dir().map_err(ScenarioError::Io)?;
    content_root(exe.parent().unwrap_or(&working), &working)
}
