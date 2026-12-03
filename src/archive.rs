//! The on-disk archive of outputs: `decompiled/<version>/<timestamp>.lua`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

static VERSION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\w.-]+$").unwrap());

/// Whether a version string is safe to use as a folder name.
pub fn is_valid_version(version: &str) -> bool {
    VERSION_RE.is_match(version) && version != "." && version != ".."
}

pub struct Archive {
    dir: PathBuf,
}

impl Archive {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn folder(&self, version: &str) -> io::Result<PathBuf> {
        if !is_valid_version(version) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("invalid version: '{version}'")));
        }
        Ok(self.dir.join(version))
    }

    /// Saves `output` for `version`. Returns false if that exact output was
    /// already saved for it.
    pub fn save(&self, version: &str, output: &str) -> io::Result<bool> {
        let folder = self.folder(version)?;
        if folder.is_dir() {
            for file in lua_files(&folder)? {
                if fs::read_to_string(file)? == output {
                    return Ok(false);
                }
            }
        }
        fs::create_dir_all(&folder)?;
        let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
        fs::write(folder.join(format!("{timestamp}.lua")), output)?;
        Ok(true)
    }

    /// The most recently saved output for `version`, if any.
    pub fn load(&self, version: &str) -> io::Result<Option<String>> {
        let folder = self.folder(version)?;
        if !folder.is_dir() {
            return Ok(None);
        }
        let mut files = lua_files(&folder)?;
        files.sort();
        files.last().map(fs::read_to_string).transpose()
    }
}

fn lua_files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|e| e == "lua") {
            files.push(path);
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let archive = Archive::new(dir.path());

        assert!(archive.save("1.0", "return {a = 1}").unwrap());
        // identical content is a no-op
        assert!(!archive.save("1.0", "return {a = 1}").unwrap());
        assert_eq!(archive.load("1.0").unwrap().as_deref(), Some("return {a = 1}"));
        assert_eq!(archive.load("no-such-version").unwrap(), None);
    }

    #[test]
    fn rejects_unsafe_versions() {
        let dir = tempfile::tempdir().unwrap();
        let archive = Archive::new(dir.path());
        for bad in ["../evil", ".", "..", "", "a/b", "1.0\n"] {
            assert!(!is_valid_version(bad), "{bad:?}");
            assert!(archive.save(bad, "x").is_err());
            assert!(archive.load(bad).is_err());
        }
        assert!(is_valid_version("3.16.4"));
        assert!(is_valid_version("unknown"));
    }
}
