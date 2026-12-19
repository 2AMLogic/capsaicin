//! The oracle the arrangements run, and what it reports about itself.

use std::path::{Path, PathBuf};

use capsaicin_profile::oracle::{self, identify, Launcher};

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

/// Resolve the oracle. `given` is `--ngspice`, then `$CAPSAICIN_NGSPICE`,
/// then `$NGSPICE`; without any, the repository's wrapper
/// `tools/oracle/ngspice` when the working directory is inside the
/// repository, else `ngspice` on `PATH`.
pub fn resolve(given: Option<&str>) -> Result<Oracle, String> {
    let path = given
        .map(PathBuf::from)
        .or_else(oracle::from_env)
        .or_else(wrapper)
        .or_else(|| oracle::on_path("ngspice"))
        .ok_or(
            "no oracle: no --ngspice, no $CAPSAICIN_NGSPICE or $NGSPICE, no tools/oracle/ngspice and no ngspice on PATH",
        )?;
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
/// it provides; anything else is the binary. A script that is not the wrapper
/// is refused, since the arrangements time the oracle alone.
pub fn resolve_path(path: &Path) -> Result<Oracle, String> {
    let identity = identify(path, Launcher::Refuse).map_err(|error| error.to_string())?;
    let wrapper = identity.wrapper.as_ref();
    Ok(Oracle {
        binary: identity.oracle.path,
        version: identity.oracle.version,
        banner: identity.oracle.banner,
        sha256: identity.oracle.executable_sha256,
        configure: wrapper.and_then(|wrapper| wrapper.configure.clone()),
        pin: wrapper.and_then(|wrapper| wrapper.pin.clone()),
    })
}
