//! Where the preprocessor reads files from.
//!
//! Files are read through the [`FileProvider`] trait, so a test can serve an
//! in-memory tree with [`MemProvider`] and a run from disk uses
//! [`FsProvider`]. The same code resolves every `include for both.

use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Reads a file for the preprocessor.
pub trait FileProvider {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// Whether a file is there at `path`. It decides which directory a
    /// relative include is read from, before anything is read: the first
    /// directory where the file is there wins, and a failure to read it is
    /// then reported for that path. By default a file is there when `read`
    /// succeeds.
    fn exists(&self, path: &Path) -> bool {
        self.read(path).is_ok()
    }
}

/// Reads the real file system.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsProvider;

impl FileProvider for FsProvider {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn exists(&self, path: &Path) -> bool {
        path.is_file()
    }
}

/// An in-memory file tree keyed by normalized path.
#[derive(Debug, Default, Clone)]
pub struct MemProvider {
    files: BTreeMap<PathBuf, String>,
}

impl MemProvider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds (or replaces) a file. `path` is normalized the same way the
    /// preprocessor normalizes include targets, so `lib/x.va` and `./lib/x.va`
    /// are the same key.
    pub fn add(&mut self, path: impl AsRef<Path>, content: impl Into<String>) -> &mut Self {
        self.files
            .insert(normalize_path(path.as_ref()), content.into());
        self
    }

    /// The content of the file at `path`, which is normalized before lookup.
    pub fn get(&self, path: impl AsRef<Path>) -> Option<&str> {
        self.files
            .get(&normalize_path(path.as_ref()))
            .map(String::as_str)
    }
}

impl FileProvider for MemProvider {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.get(path)
            .map(|content| content.as_bytes().to_vec())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, path.display().to_string()))
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.contains_key(&normalize_path(path))
    }
}

/// Lexically resolves `.` and `..` components without touching the file
/// system, so the same rules apply to every [`FileProvider`].
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if out
                    .components()
                    .next_back()
                    .is_some_and(|last| last != Component::ParentDir)
                {
                    out.pop();
                } else {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_resolves_dots_lexically() {
        assert_eq!(
            normalize_path(Path::new("./a/./b.va")),
            PathBuf::from("a/b.va")
        );
        assert_eq!(
            normalize_path(Path::new("a/../b/../c/d.va")),
            PathBuf::from("c/d.va")
        );
        assert_eq!(
            normalize_path(Path::new("models/../discipline.h")),
            PathBuf::from("discipline.h")
        );
        assert_eq!(normalize_path(Path::new("")), PathBuf::from("."));
        assert_eq!(
            normalize_path(Path::new("../x.va")),
            PathBuf::from("../x.va")
        );
    }

    #[test]
    fn the_memory_provider_normalizes_keys() {
        let mut files = MemProvider::new();
        files.add("models/discipline.h", "d").add("./x.va", "x");
        assert_eq!(files.get("models/./discipline.h"), Some("d"));
        assert_eq!(files.get("models/sub/../discipline.h"), Some("d"));
        assert_eq!(files.get("x.va"), Some("x"));
        assert!(files.exists(Path::new("x.va")));
        assert!(!files.exists(Path::new("y.va")));
        assert_eq!(
            files.read(Path::new("y.va")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(files.read(Path::new("x.va")).unwrap(), b"x");
    }
}
