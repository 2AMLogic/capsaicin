//! The oracle: where a path or the environment names it, what the
//! repository's wrapper tells about the binary it provides, and what the
//! binary reports about itself.
//!
//! `capsaicin-bench` and `capsaicin-profile corpus` both identify the oracle
//! here, with [`identify`], so that they report the same one (the single-deck
//! form of `capsaicin-profile` calls [`probe`] on its path directly and does
//! not check a wrapper's release): the oracle is found from `--ngspice`, else
//! from the environment in the order of [`ORACLE_ENV`], else by each tool's
//! own search.
//!
//! The recognition ([`recognize`], [`Wrapper`], [`banner_version`], [`on_path`])
//! lives in `capsaicin_device_oracle::identify`, which is re-exported here so
//! that `capsaicin-device-oracle` can share it without depending on this
//! crate. It reads its own banner, which its tables record: the one `--version`
//! prints, where [`probe`] reads `--version-full`.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use capsaicin_device_oracle::identify::{
    banner_version, on_path, recognize, IdentifyError, Launcher, Recognized, Wrapper,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Oracle {
    pub path: PathBuf,
    pub version: String,
    pub creation_date: Option<String>,
    pub executable_sha256: String,
    pub banner: Vec<String>,
}

impl Oracle {
    pub fn matches(&self, expected: &str) -> bool {
        self.version.contains(expected)
    }
}

/// Environment variables that name the oracle when no path is given, in the
/// order they are read. One that is set to nothing names none, so that the
/// next one is read.
pub const ORACLE_ENV: [&str; 2] = ["CAPSAICIN_NGSPICE", "NGSPICE"];

/// The oracle the environment names: the first of `ORACLE_ENV` that is set
/// to something. A variable set to nothing names no oracle.
pub fn from_env() -> Option<PathBuf> {
    ORACLE_ENV.iter().find_map(|name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

/// Find the oracle: `name`, else the one the environment names, else
/// `ngspice`. A name with a directory in it must be a file; a bare name is
/// looked up on `PATH`.
pub fn locate(name: Option<&str>) -> Option<PathBuf> {
    let path = name
        .map(PathBuf::from)
        .or_else(from_env)
        .unwrap_or_else(|| PathBuf::from("ngspice"));
    if path.components().count() > 1 {
        return path.is_file().then_some(path);
    }
    on_path(&path)
}

/// The oracle at a path: the binary a run calls, and the wrapper that named
/// the binary when one did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// The binary itself. A run calls it directly, so that no wrapper's
    /// start-up is measured with the oracle.
    pub oracle: Oracle,
    /// The repository's wrapper, when the path was it.
    pub wrapper: Option<Wrapper>,
}

/// Identify the oracle at `path`: which of the two the file is, as
/// [`recognize`] says, and then the oracle it names, probed for its banner.
/// A wrapper's binary must report the wrapper's release.
pub fn identify(path: &Path, launcher: Launcher) -> Result<Identity, IdentifyError> {
    let (path, wrapper) = match recognize(path, launcher)? {
        Recognized::Oracle => (path.to_path_buf(), None),
        Recognized::Wrapper { binary, wrapper } => (binary, Some(wrapper)),
    };
    let oracle = probe(&path).map_err(|error| IdentifyError::Probe {
        path: path.clone(),
        error,
    })?;
    if let Some(wrapper) = &wrapper {
        wrapper.provides(&oracle.version)?;
    }
    Ok(Identity { oracle, wrapper })
}

pub fn probe(path: &Path) -> io::Result<Oracle> {
    let output = Command::new(path).arg("--version-full").output()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let banner: Vec<String> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("** "))
        .map(str::trim_end)
        .map(str::to_owned)
        .collect();
    let version = banner_version(banner.iter().map(String::as_str)).to_owned();
    let creation_date = banner
        .iter()
        .find_map(|line| line.strip_prefix("Creation Date:"))
        .map(|rest| rest.trim().to_owned());
    Ok(Oracle {
        path: path.to_path_buf(),
        version,
        creation_date,
        executable_sha256: sha256_file(path)?,
        banner,
    })
}

pub fn sha256_file(path: impl AsRef<Path>) -> io::Result<String> {
    capsaicin_corpus::digest::sha256_file(path.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_file_matches_independent_digests_and_reports_a_missing_path() {
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-profile-oracle-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let empty = dir.join("empty");
        std::fs::write(&empty, b"").unwrap();
        let large = dir.join("large");
        let bytes: Vec<u8> = (0..=u8::MAX).cycle().take(131_328).collect();
        std::fs::write(&large, &bytes).unwrap();

        assert_eq!(
            sha256_file(&empty).unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "empty file"
        );
        assert_eq!(
            sha256_file(&large).unwrap(),
            "91f86bc16210e6eab1715b5e77465cc1a906243e758bcecb884060dbe9a26fe3",
            "131,328-byte file"
        );
        assert_eq!(
            sha256_file(dir.join("missing")).unwrap_err().kind(),
            io::ErrorKind::NotFound,
            "missing path"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
