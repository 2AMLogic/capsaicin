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
//! `capsaicin-device-oracle` shares the recognition, [`recognize`], and the
//! release check and reads its own banner, which its tables record: the one
//! `--version` prints, where [`probe`] reads `--version-full`.

use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// `name` on `PATH`: the first directory of `PATH` that holds it as a file.
pub fn on_path(name: impl AsRef<Path>) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join(name.as_ref()))
        .find(|candidate| candidate.is_file())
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
    if !path.is_file() {
        return Err(IdentifyError::NotAFile(path.to_path_buf()));
    }
    let answer = Command::new(path).arg("--version").output();
    let text = answer
        .as_ref()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
    let Some((binary, wrapper)) = text.as_deref().and_then(|text| describe(path, text)) else {
        if launcher == Launcher::Refuse && is_script(path) {
            return Err(match answer {
                Err(error) => IdentifyError::Probe {
                    path: path.to_path_buf(),
                    error,
                },
                Ok(_) => IdentifyError::NotWrapper(path.to_path_buf()),
            });
        }
        return Ok(Recognized::Oracle);
    };
    Ok(Recognized::Wrapper { binary, wrapper })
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
