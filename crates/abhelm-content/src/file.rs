//! A content file: where it came from, and its text.

use std::io;
use std::path::PathBuf;

/// One content file's path and text. The path names the file in errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentFile {
    /// Where the file lives, as errors should name it.
    pub path: PathBuf,
    /// The file's JSON text.
    pub text: String,
}

impl ContentFile {
    /// Reads the file at `path`.
    ///
    /// # Errors
    /// The file can't be read.
    pub fn read(path: PathBuf) -> io::Result<ContentFile> {
        let text = std::fs::read_to_string(&path)?;
        Ok(ContentFile { path, text })
    }
}
