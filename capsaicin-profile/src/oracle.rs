use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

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

pub fn locate(name: Option<&str>) -> Option<PathBuf> {
    let name = name.map_or_else(
        || std::env::var("NGSPICE").unwrap_or_else(|_| "ngspice".to_owned()),
        str::to_owned,
    );
    let path = Path::new(&name);
    if path.components().count() > 1 {
        return path.is_file().then(|| path.to_path_buf());
    }
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join(path))
            .find(|candidate| candidate.is_file())
    })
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
    let version = banner
        .iter()
        .find_map(|line| line.split_whitespace().next())
        .filter(|token| token.starts_with("ngspice"))
        .unwrap_or("unknown")
        .to_owned();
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
    let bytes = std::fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}
