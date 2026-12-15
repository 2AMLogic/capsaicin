//! The oracle the arrangements run, and what it reports about itself.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use capsaicin_profile::oracle::{locate, probe};

/// The oracle binary the arrangements run, identified.
#[derive(Debug, Clone, PartialEq)]
pub struct Oracle {
    /// The binary itself. The arrangements call it directly, so that no
    /// wrapper start-up lands in a variant's time.
    pub binary: PathBuf,
    /// What the banner reports: `ngspice-47` for the pin.
    pub version: String,
    pub banner: Vec<String>,
    pub sha256: String,
    /// The configure options of the build, when the wrapper told them.
    pub configure: Option<String>,
    /// The pin the oracle was built from, when the wrapper told it.
    pub pin: Option<String>,
}

/// Resolve the oracle. `given` is `--ngspice`, then `$NGSPICE`; without
/// either, the repository's wrapper `tools/oracle/ngspice` when the working
/// directory is inside the repository, else `ngspice` on `PATH`.
pub fn resolve(given: Option<&str>) -> Result<Oracle, String> {
    let named = given
        .map(str::to_owned)
        .or_else(|| std::env::var("NGSPICE").ok());
    let path = match named {
        Some(name) => PathBuf::from(name),
        None => wrapper().or_else(|| locate(None)).ok_or(
            "no oracle: no --ngspice, no $NGSPICE, no tools/oracle/ngspice and no ngspice on PATH",
        )?,
    };
    resolve_path(&path)
}

fn wrapper() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join("tools/oracle/ngspice");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// Identify the oracle at `path`: a wrapper script is asked for the binary
/// it provides; anything else is the binary.
pub fn resolve_path(path: &Path) -> Result<Oracle, String> {
    if !path.is_file() {
        return Err(format!("{} is not a file", path.display()));
    }
    let head = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.lines().next().map(|line| line.starts_with("#!")))
        .unwrap_or(false);
    if !head {
        return probe(path)
            .map_err(|error| format!("{}: {error}", path.display()))
            .map(|oracle| Oracle {
                binary: oracle.path,
                version: oracle.version,
                banner: oracle.banner,
                sha256: oracle.executable_sha256,
                configure: None,
                pin: None,
            });
    }
    let output = Command::new(path)
        .arg("--version")
        .output()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() {
        return Err(format!("{} --version failed:\n{text}", path.display()));
    }
    let field = |key: &str| {
        text.lines().find_map(|line| {
            line.strip_prefix(key)
                .filter(|rest| rest.starts_with(' '))
                .map(|rest| rest.trim().to_owned())
        })
    };
    let wrapper_version = text
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("ngspice "))
        .ok_or_else(|| {
            format!(
                "{} --version does not start with 'ngspice <version>'",
                path.display()
            )
        })?
        .to_owned();
    let binary = PathBuf::from(
        field("binary").ok_or_else(|| format!("{} --version names no binary", path.display()))?,
    );
    let oracle = probe(&binary).map_err(|error| format!("{}: {error}", binary.display()))?;
    if !oracle.version.ends_with(&wrapper_version) {
        return Err(format!(
            "{} --version says ngspice {wrapper_version}, but its binary reports {}",
            path.display(),
            oracle.version
        ));
    }
    Ok(Oracle {
        binary,
        version: oracle.version,
        banner: oracle.banner,
        sha256: oracle.executable_sha256,
        configure: field("configure"),
        pin: field("pin"),
    })
}
