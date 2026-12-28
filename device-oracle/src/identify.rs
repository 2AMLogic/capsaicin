//! Recognizing the oracle: what a file is, as its `--version` says, and the
//! banner a version is read from. The repository's wrapper `tools/oracle/ngspice`
//! answers `--version` with the release it provides and the binary it runs;
//! anything else is the oracle itself.
//!
//! `capsaicin-profile` re-exports this as `capsaicin_profile::oracle`, which
//! `capsaicin-bench` and `capsaicin-profile` identify the oracle with;
//! `capsaicin-criterion` reads the wrapper's answer with [`wrapper_version`].
//! It lives here, in a crate with no workspace dependency, so that this crate
//! keeps its packaging.

use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The first regular file named `name` on `PATH` with an execute bit set
/// on Unix.
pub fn on_path(name: impl AsRef<Path>) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    let mut candidates = path_candidates(name.as_ref(), &paths);
    candidates.find(|candidate| candidate.is_file() && is_executable(candidate))
}

pub(crate) fn path_candidates<'a>(
    name: &'a Path,
    paths: &'a OsStr,
) -> impl Iterator<Item = PathBuf> + 'a {
    std::env::split_paths(paths).map(move |dir| dir.join(name))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|meta| meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(_: &Path) -> bool {
    true
}

/// The repository's wrapper `tools/oracle/ngspice`, as its `--version`
/// describes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrapper {
    /// The script.
    pub path: PathBuf,
    /// The release it provides, as `47`.
    pub version: String,
    /// The configure options of the build, when it told them.
    pub configure: Option<String>,
    /// The pin the oracle was built from, when it told it.
    pub pin: Option<String>,
}

impl Wrapper {
    /// Whether an oracle's banner reports the release this wrapper
    /// provides. The banner names `ngspice-<release>`; the wrapper says
    /// `ngspice <release>`. The whole release must match: a suffix test would
    /// accept `7` for `ngspice-47`.
    pub fn provides(&self, version: &str) -> Result<(), IdentifyError> {
        if version.strip_prefix("ngspice-") != Some(self.version.as_str()) {
            return Err(IdentifyError::Release {
                wrapper: self.path.clone(),
                wrapper_version: self.version.clone(),
                version: version.to_owned(),
            });
        }
        Ok(())
    }
}

/// What becomes of a script that is not the repository's wrapper, since its
/// `--version` names no binary: a launcher that starts the oracle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launcher {
    /// It is the oracle. A run measures the launcher together with the oracle
    /// it starts.
    AsOracle,
    /// It is not the oracle. A run measures the oracle alone, so the path
    /// must be the binary or the wrapper that provides it.
    Refuse,
}

/// Why a path is not an oracle.
#[derive(Debug)]
pub enum IdentifyError {
    /// The path is not a file.
    NotAFile(PathBuf),
    /// The path is a script whose `--version` names no binary: not the
    /// repository's wrapper, and refused as the oracle.
    NotWrapper(PathBuf),
    /// The binary the wrapper named reports another release than the wrapper.
    Release {
        wrapper: PathBuf,
        wrapper_version: String,
        version: String,
    },
    /// The binary could not be asked for its banner.
    Probe { path: PathBuf, error: io::Error },
}

impl fmt::Display for IdentifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdentifyError::NotAFile(path) => write!(f, "{} is not a file", path.display()),
            IdentifyError::NotWrapper(path) => write!(
                f,
                "{} is a script whose --version names no binary: not the oracle's wrapper; name its binary or tools/oracle/ngspice",
                path.display()
            ),
            IdentifyError::Release {
                wrapper,
                wrapper_version,
                version,
            } => write!(
                f,
                "{} --version says ngspice {wrapper_version}, but its binary reports {version}",
                wrapper.display()
            ),
            IdentifyError::Probe { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for IdentifyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            IdentifyError::Probe { error, .. } => Some(error),
            _ => None,
        }
    }
}

/// What a file is, as its `--version` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recognized {
    /// The oracle itself.
    Oracle,
    /// The repository's wrapper. `binary` is the oracle it provides, and
    /// that oracle's banner must report the wrapper's release, as
    /// [`Wrapper::provides`] checks.
    Wrapper { binary: PathBuf, wrapper: Wrapper },
}

/// Say which of the two a file is. A file whose `--version` names a release
/// and the binary providing it, as the repository's wrapper
/// `tools/oracle/ngspice` does, is the wrapper; any other file is the oracle
/// itself, a script among them as `launcher` says.
pub fn recognize(path: &Path, launcher: Launcher) -> Result<Recognized, IdentifyError> {
    answered(path, launcher).map(|(what, _)| what)
}

/// Say which of the two a file is, as [`recognize`] does, and with it the
/// `--version` response the answer was read from, so that a caller that
/// reads the oracle's own release asks once. A file that could not be asked
/// is an error here, where [`recognize`] calls it the oracle itself and
/// leaves the failure to the caller's next probe.
pub fn recognize_with_response(
    path: &Path,
    launcher: Launcher,
) -> Result<(Recognized, Output), IdentifyError> {
    let (what, response) = answered(path, launcher)?;
    let response = response.map_err(|error| IdentifyError::Probe {
        path: path.to_path_buf(),
        error,
    })?;
    Ok((what, response))
}

/// What a file is and the `--version` answer that said so, as it was read:
/// the error, when the file could not be asked.
fn answered(
    path: &Path,
    launcher: Launcher,
) -> Result<(Recognized, io::Result<Output>), IdentifyError> {
    if !path.is_file() {
        return Err(IdentifyError::NotAFile(path.to_path_buf()));
    }
    let answer = version_output(path);
    let Some((binary, wrapper)) = answer
        .as_ref()
        .ok()
        .and_then(|output| wrapper_version(path, output))
    else {
        if launcher == Launcher::Refuse && is_script(path) {
            return Err(match answer {
                Err(error) => IdentifyError::Probe {
                    path: path.to_path_buf(),
                    error,
                },
                Ok(_) => IdentifyError::NotWrapper(path.to_path_buf()),
            });
        }
        return Ok((Recognized::Oracle, answer));
    };
    Ok((Recognized::Wrapper { binary, wrapper }, answer))
}

/// Ask a file its version: the short `--version` command that recognition
/// and the harness both read.
pub fn version_output(path: &Path) -> io::Result<Output> {
    Command::new(path).arg("--version").output()
}

/// The wrapper `path` as `output`, its answer to `--version`, describes it,
/// with the binary it names. `None` when the command failed or the answer is
/// not the wrapper's. For a caller that runs the command itself; [`recognize`]
/// runs it and captures stderr.
pub fn wrapper_version(path: &Path, output: &Output) -> Option<(PathBuf, Wrapper)> {
    if !output.status.success() {
        return None;
    }
    describe(path, &String::from_utf8_lossy(&output.stdout))
}

/// The wrapper a successful `--version` answer describes, with the binary it
/// names: the first line is `ngspice <release>` and one line is
/// `binary <path>`. Anything else is not the wrapper's.
fn describe(path: &Path, text: &str) -> Option<(PathBuf, Wrapper)> {
    let version = text.lines().next()?.strip_prefix("ngspice ")?.trim();
    if version.is_empty() {
        return None;
    }
    let field = |key: &str| {
        text.lines().find_map(|line| {
            line.strip_prefix(key)
                .filter(|rest| rest.starts_with(' '))
                .map(str::trim)
        })
    };
    let binary = PathBuf::from(field("binary").filter(|value| !value.is_empty())?);
    let wrapper = Wrapper {
        path: path.to_path_buf(),
        version: version.to_owned(),
        configure: field("configure").map(str::to_owned),
        pin: field("pin").map(str::to_owned),
    };
    Some((binary, wrapper))
}

/// Whether the file opens with a shebang, as a script does and a binary
/// does not.
fn is_script(path: &Path) -> bool {
    let mut head = [0; 2];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .is_ok()
        && head == *b"#!"
}

/// The version a banner reports: the first word of its lines that opens with
/// `ngspice`, as `ngspice-47`, or `unknown` when no line does.
pub fn banner_version<'a>(lines: impl Iterator<Item = &'a str>) -> &'a str {
    lines
        .filter_map(|line| line.split_whitespace().next())
        .find(|word| word.starts_with("ngspice"))
        .unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRAPPER_VERSION: &str = "ngspice 47\npin https://example.invalid/pin\nsource https://example.invalid/ngspice-47.tar.gz sha256=abc\nconfigure --enable-osdi --with-x=no\nbinary /home/me/.cache/capsaicin/oracle/ngspice-47/bin/ngspice\n";

    #[test]
    fn the_wrappers_answer_names_its_release_and_its_binary() {
        let (binary, wrapper) = describe(Path::new("tools/oracle/ngspice"), WRAPPER_VERSION)
            .expect("the wrapper's --version");
        assert_eq!(
            binary,
            PathBuf::from("/home/me/.cache/capsaicin/oracle/ngspice-47/bin/ngspice")
        );
        assert_eq!(wrapper.path, Path::new("tools/oracle/ngspice"));
        assert_eq!(wrapper.version, "47");
        assert_eq!(
            wrapper.configure.as_deref(),
            Some("--enable-osdi --with-x=no")
        );
        assert_eq!(wrapper.pin.as_deref(), Some("https://example.invalid/pin"));
    }

    #[test]
    fn any_other_answer_is_not_the_wrappers() {
        for text in [
            "** ngspice-47 : Circuit level simulation program\n",
            "ngspice 47\npin https://example.invalid/pin\n",
            "binary /bin/ngspice\n",
            "ngspice\nbinary /bin/ngspice\n",
            "ngspice 47\nbinary \n",
        ] {
            assert_eq!(describe(Path::new("w"), text), None, "{text:?}");
        }
    }

    #[test]
    fn the_version_of_a_banner_is_the_first_word_that_opens_with_ngspice() {
        let banner = [
            "ngspice-47 : Circuit level simulation program",
            "Compiled with KLU Direct Linear Solver",
            "Creation Date: Tue Dec 15 21:16:21 UTC 2026",
        ];
        assert_eq!(banner_version(banner.iter().copied()), "ngspice-47");
        assert_eq!(banner_version(banner[1..].iter().copied()), "unknown");
    }

    #[test]
    fn a_wrapper_provides_only_the_release_its_binary_reports() {
        let wrapper = Wrapper {
            path: PathBuf::from("tools/oracle/ngspice"),
            version: "47".to_owned(),
            configure: None,
            pin: None,
        };
        assert!(wrapper.provides("ngspice-47").is_ok());
        for version in ["ngspice-46", "ngspice-7", "ngspice-147", "unknown"] {
            assert_eq!(
                wrapper.provides(version).unwrap_err().to_string(),
                format!(
                    "tools/oracle/ngspice --version says ngspice 47, but its binary reports {version}"
                )
            );
        }
    }
}
