//! Running the oracle: locating ngspice, identifying it and reading its
//! version, running a deck in a scratch directory and reading back what it
//! wrote. The oracle is recognized by `crate::identify`, as
//! `capsaicin-bench` and `capsaicin-profile` recognize it: the repository's
//! wrapper is asked for the binary it provides, and that binary is the oracle.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::identify::{banner_version, on_path, version_output, wrapper_version};

use crate::deck::Deck;

/// Environment variable naming the ngspice binary.
pub const NGSPICE_ENV: &str = "CAPSAICIN_NGSPICE";

/// The repository's pinned oracle wrapper, relative to the working directory.
const WRAPPER: &str = "tools/oracle/ngspice";

/// The oracle binary and the banner it prints for `--version`.
#[derive(Clone, Debug)]
pub struct Oracle {
    /// The binary, by an absolute path: a run calls it from a scratch
    /// directory.
    pub path: PathBuf,
    /// The `** ...` lines of the version banner, joined with " | ".
    pub banner: String,
}

impl Oracle {
    /// Find ngspice: an explicit path, then `CAPSAICIN_NGSPICE`, then the
    /// repository's pinned oracle wrapper `tools/oracle/ngspice` in the
    /// current directory, then `ngspice` on `PATH`.
    pub fn locate(explicit: Option<&str>) -> Result<Self, String> {
        let candidates: Vec<PathBuf> =
            explicit.map(|p| vec![PathBuf::from(p)]).unwrap_or_else(|| {
                let mut list = Vec::new();
                if let Some(from_env) = std::env::var_os(NGSPICE_ENV) {
                    list.push(PathBuf::from(from_env));
                }
                list.push(PathBuf::from(WRAPPER));
                list.push(PathBuf::from("ngspice"));
                list
            });
        let mut problems = Vec::new();
        for candidate in candidates {
            let path = &candidate;
            let resolved = if path.components().count() > 1 {
                path.exists().then(|| path.clone())
            } else {
                on_path(path)
            };
            match resolved {
                Some(path) => return Oracle::with_version(absolute(path)?),
                None => problems.push(candidate.display().to_string()),
            }
        }
        Err(format!(
            "ngspice not found (tried {}); pass --ngspice PATH or set {NGSPICE_ENV}",
            problems.join(", ")
        ))
    }

    /// The oracle at `path`, with the banner it prints for `--version`. A bare
    /// name is looked up on `PATH`, the same lookup [`Oracle::locate`],
    /// `capsaicin-bench` and `capsaicin-profile` use: the first regular file
    /// with an execute bit, which is then launched as an explicit path would
    /// be. The selected path is made absolute for runs from another
    /// directory. If the response describes the repository's wrapper, run the
    /// binary it names and check its release. Calling the binary directly lets
    /// ngspice read the deck's `.spiceinit`.
    pub fn with_version(path: PathBuf) -> Result<Self, String> {
        let path = if is_bare_name(&path) {
            on_path(&path).ok_or_else(|| not_on_path(&path))?
        } else {
            path
        };
        let path = absolute(path)?;
        if !path.is_file() {
            return Err(format!("{} is not a file", path.display()));
        }
        let output = version_output(&path).map_err(|error| cannot_run(&path, error))?;
        let Some((binary, wrapper)) = wrapper_version(&path, &output) else {
            return Self::from_banner(path, &output.stdout);
        };
        let binary = absolute(binary)?;
        let output = version_output(&binary).map_err(|error| cannot_run(&binary, error))?;
        let oracle = Self::from_banner(binary, &output.stdout)?;
        wrapper
            .provides(oracle.release())
            .map_err(|error| error.to_string())?;
        Ok(oracle)
    }

    /// The first banner line, e.g. `ngspice-47 : Circuit level simulation program`.
    pub fn version(&self) -> &str {
        self.banner.split(" | ").next().unwrap_or(&self.banner)
    }

    /// The release the banner reports, as `ngspice-47`.
    fn release(&self) -> &str {
        banner_version(self.banner.split(" | "))
    }

    /// Run a deck in a fresh scratch directory and return the directory
    /// together with ngspice's output; the directory goes when it is dropped.
    pub fn run(&self, deck: &Deck, spiceinit: &str) -> Result<RunDirectory, String> {
        let path = fresh_directory()?;
        let mut guard = ScratchGuard(Some(path.clone()));
        std::fs::write(path.join("deck.sp"), &deck.text)
            .map_err(|e| format!("cannot write the deck: {e}"))?;
        if !spiceinit.is_empty() {
            std::fs::write(path.join(".spiceinit"), spiceinit)
                .map_err(|e| format!("cannot write .spiceinit: {e}"))?;
        }
        let output = Command::new(&self.path)
            .arg("-b")
            .arg("deck.sp")
            .current_dir(&path)
            .output()
            .map_err(|e| format!("cannot run {}: {e}", self.path.display()))?;
        let mut log = String::from_utf8_lossy(&output.stdout).into_owned();
        log.push_str(&String::from_utf8_lossy(&output.stderr));
        if !output.status.success() {
            return Err(format!(
                "ngspice failed ({}):\n{}",
                output.status,
                error_lines(&log)
            ));
        }
        guard.0 = None;
        Ok(RunDirectory { path, log })
    }

    /// The oracle at `path`: the `** ...` lines of its `--version`, as it
    /// prints them.
    fn from_banner(path: PathBuf, stdout: &[u8]) -> Result<Self, String> {
        let text = String::from_utf8_lossy(stdout);
        let banner: Vec<String> = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix("** ").map(str::to_string))
            .collect();
        if banner.is_empty() {
            return Err(format!(
                "{} did not print an ngspice version banner (is it ngspice?)",
                path.display()
            ));
        }
        Ok(Oracle {
            path,
            banner: banner.join(" | "),
        })
    }
}

fn is_bare_name(path: &Path) -> bool {
    path.file_name() == Some(path.as_os_str())
}

fn not_on_path(path: &Path) -> String {
    format!("{} not found on PATH", path.display())
}

fn cannot_run(path: &Path, error: io::Error) -> String {
    format!("cannot run {}: {error}", path.display())
}

/// Removes a scratch directory when dropped, unless the run it belonged to
/// succeeded and took ownership of the path.
struct ScratchGuard(Option<PathBuf>);

impl Drop for ScratchGuard {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

/// A scratch directory holding one run's deck, outputs and log. It is
/// removed when the value is dropped, whether the run succeeded or not.
pub struct RunDirectory {
    pub path: PathBuf,
    pub log: String,
}

impl Drop for RunDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

impl RunDirectory {
    pub fn dc_file(&self) -> PathBuf {
        self.path.join("dc.txt")
    }

    pub fn ac_file(&self) -> PathBuf {
        self.path.join("ac.txt")
    }
}

fn fresh_directory() -> Result<PathBuf, String> {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let base = std::env::temp_dir();
    for _ in 0..100 {
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = base.join(format!(
            "capsaicin-device-oracle-{}-{n}",
            std::process::id()
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create a scratch directory: {e}")),
        }
    }
    Err("cannot create a scratch directory: too many attempts".to_string())
}

/// The lines of a log that look like errors, for an error message.
pub fn error_lines(log: &str) -> String {
    let lines: Vec<&str> = log
        .lines()
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("error")
                || lower.contains("failed")
                || lower.contains("aborted")
                || lower.contains("not in the circuit")
                || lower.contains("unknown")
        })
        .collect();
    if lines.is_empty() {
        log.lines()
            .rfind(|l| !l.trim().is_empty())
            .unwrap_or("")
            .to_string()
    } else {
        lines
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// `path` made absolute against the working directory, without reading the
/// filesystem.
fn absolute(path: PathBuf) -> Result<PathBuf, String> {
    std::path::absolute(&path).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_lines_pick_out_failures() {
        let log = "Circuit: x\nDoing analysis\nError: unknown subcircuit\nmore\n";
        assert_eq!(error_lines(log), "Error: unknown subcircuit");
        assert_eq!(error_lines("a\nb\n"), "b");
    }

    #[test]
    fn version_is_the_first_banner_line() {
        let oracle = Oracle {
            path: PathBuf::from("ngspice"),
            banner:
                "ngspice-47 : Circuit level simulation program | Compiled with KLU Direct Solver"
                    .to_string(),
        };
        assert_eq!(
            oracle.version(),
            "ngspice-47 : Circuit level simulation program"
        );
    }

    #[test]
    fn a_non_ngspice_binary_is_refused() {
        let shell = on_path("true").unwrap();
        assert!(Oracle::with_version(shell).is_err());
    }
}
