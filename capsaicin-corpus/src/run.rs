//! Running corpus decks under the ngspice oracle and reporting what happened.

use std::{
    collections::BTreeMap,
    fmt,
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::{Duration, Instant},
};

use capsaicin_device_oracle::identify::{
    banner_version, on_path, recognize_with_response, version_output, Launcher, Recognized,
};
use serde::Serialize;

use crate::{
    fetch::source_dir,
    manifest::{Deck, Manifest},
};

/// Environment variable naming an oracle when `--ngspice` is absent.
pub const ORACLE_ENV: &str = "CAPSAICIN_NGSPICE";

/// The pinned oracle script owned by the oracle tooling, relative to the
/// workspace root.
pub const WORKSPACE_ORACLE: &str = "tools/oracle/ngspice";

/// How often a running oracle is polled for its exit status.
const POLL: Duration = Duration::from_millis(25);

/// Bytes of the oracle log kept in a report entry.
const LOG_TAIL_BYTES: usize = 2000;

#[derive(Debug)]
pub enum Error {
    UnknownDeck(String),
    /// The oracle failed or hung while listing a deck for `size`.
    Listing {
        id: String,
        detail: String,
    },
    MissingDeck {
        id: String,
        path: PathBuf,
    },
    /// The oracle could not be identified: not a file, a binary that cannot
    /// be asked for its banner, or a wrapper whose binary reports another
    /// release than the wrapper declares.
    Oracle(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownDeck(id) => write!(f, "no deck {id:?} in the manifest"),
            Error::Listing { id, detail } => {
                write!(f, "listing of deck {id}: {detail}")
            }
            Error::MissingDeck { id, path } => {
                write!(
                    f,
                    "deck {id}: {} does not exist; run `capsaicin-corpus fetch`",
                    path.display()
                )
            }
            Error::Oracle(msg) => write!(f, "{msg}"),
            Error::Io(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone)]
pub struct Oracle {
    pub path: PathBuf,
    /// `flag`, `env`, `workspace` or `path`, by precedence.
    pub kind: String,
    /// The release the oracle's banner reports, as `"47"`; `None` when it
    /// reports none.
    pub version: Option<String>,
}

impl Oracle {
    /// An oracle at `path`, made absolute: decks run in another directory, so
    /// a relative path would not be found there.
    pub fn new(path: &Path, kind: &str) -> Oracle {
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path)
        };
        Oracle {
            path,
            kind: kind.into(),
            version: None,
        }
    }

    /// Whether this is the pinned oracle the repository ships: found as the
    /// workspace script, or named explicitly and resolving to the same file.
    pub fn pinned_at(&self, workspace_root: &Path) -> bool {
        self.kind == "workspace" || same_file(&self.path, &workspace_root.join(WORKSPACE_ORACLE))
    }

    /// Ask the oracle its release. A file whose `--version` names a release
    /// and the binary providing it, as the repository's wrapper
    /// `tools/oracle/ngspice` does, is the wrapper: the binary it names must
    /// report the release the wrapper declares, and that is the release
    /// recorded. Any other file is the oracle itself, a launcher script among
    /// them, and its release is read from the answer that recognized it, so
    /// that it is asked once.
    pub fn identify(&mut self) -> Result<(), Error> {
        let (what, response) = recognize_with_response(&self.path, Launcher::AsOracle)
            .map_err(|e| Error::Oracle(e.to_string()))?;
        match what {
            Recognized::Oracle => self.version = oracle_release(&version_text(&response)),
            Recognized::Wrapper { binary, wrapper } => {
                let response = version_output(&binary)
                    .map_err(|e| Error::Oracle(format!("{}: {e}", binary.display())))?;
                let text = version_text(&response);
                let reported = banner_version(
                    text.lines()
                        .filter_map(|line| line.trim().strip_prefix("** ")),
                );
                wrapper
                    .provides(reported)
                    .map_err(|e| Error::Oracle(e.to_string()))?;
                self.version = release(reported);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct OracleInfo {
    path: String,
    kind: String,
    pinned: bool,
    version: Option<String>,
}

/// Find the oracle and identify it: `--ngspice`, then `$CAPSAICIN_NGSPICE`,
/// then the pinned script under the workspace root, then (if allowed)
/// `ngspice` on `PATH`. [`Oracle::identify`] reads the release, so a wrapper
/// is refused before any deck runs.
pub fn resolve_oracle(
    flag: Option<&Path>,
    workspace_root: &Path,
    path_fallback: bool,
) -> Result<Oracle, Error> {
    let pinned = workspace_root.join(WORKSPACE_ORACLE);
    let found = flag
        .map(|path| (path.to_path_buf(), "flag"))
        .or_else(|| std::env::var_os(ORACLE_ENV).map(|path| (PathBuf::from(path), "env")))
        .or_else(|| is_executable(&pinned).then(|| (pinned.clone(), "workspace")))
        .or_else(|| {
            path_fallback
                .then(|| on_path("ngspice"))
                .flatten()
                .map(|path| (path, "path"))
        });
    let Some((path, kind)) = found else {
        return Err(Error::Io(format!(
            "no oracle: pass --ngspice PATH, set ${ORACLE_ENV} or provide {}",
            pinned.display()
        )));
    };
    let mut oracle = Oracle::new(&path, kind);
    oracle.identify()?;
    Ok(oracle)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn is_executable(path: &Path) -> bool {
    path.is_file()
        && std::fs::metadata(path)
            .map(|m| {
                use std::os::unix::fs::PermissionsExt;
                m.permissions().mode() & 0o111 != 0
            })
            .unwrap_or(false)
}

/// The text of a `--version` response: the standard output, then the
/// standard error.
fn version_text(response: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&response.stdout),
        String::from_utf8_lossy(&response.stderr)
    )
}

/// The numeric release an ordinary oracle reports: `ngspice-47` in a
/// binary's banner or `ngspice 47` in a launcher's response.
fn oracle_release(text: &str) -> Option<String> {
    let rest = text.split("ngspice").nth(1)?;
    let digits: String = rest
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    (!digits.is_empty()).then_some(digits)
}

/// `47` for a banner's `ngspice-47`; `None` when it reports none.
fn release(banner: &str) -> Option<String> {
    banner
        .strip_prefix("ngspice-")
        .filter(|release| !release.is_empty())
        .map(str::to_owned)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Every deck recorded as verified under the oracle.
    Verified,
    /// The decks in the CI gate.
    Ci,
    Ids(Vec<String>),
}

impl Selection {
    /// Whether `deck` belongs to this selection: the one membership rule,
    /// shared by `run_all` and the corpus profiler.
    pub fn includes(&self, deck: &Deck) -> bool {
        match self {
            Selection::Verified => deck.verified,
            Selection::Ci => deck.ci,
            Selection::Ids(ids) => ids.iter().any(|i| i == &deck.id),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Fail,
    Timeout,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeckResult {
    pub id: String,
    pub pdk: String,
    pub analyses: Vec<String>,
    pub devices: u32,
    pub nodes: u32,
    pub runtime: String,
    pub ci: bool,
    pub status: Status,
    pub exit_code: Option<i32>,
    pub wall_s: f64,
    pub raw_bytes: u64,
    pub run_dir: String,
    pub log_tail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: u32,
    pub oracle: OracleInfo,
    pub decks: Vec<DeckResult>,
}

impl Report {
    pub fn failed(&self) -> Vec<&DeckResult> {
        self.decks
            .iter()
            .filter(|d| d.status != Status::Pass)
            .collect()
    }

    pub fn ok(&self) -> bool {
        self.failed().is_empty()
    }
}

/// The environment a deck runs with: one variable per PDK that has a source,
/// pointing at that PDK's materialized root.
pub fn pdk_env(m: &Manifest, home: &Path) -> BTreeMap<String, PathBuf> {
    m.pdk
        .iter()
        .filter_map(|k| {
            let env = k.env.as_ref()?;
            let src = k.source.as_ref().and_then(|s| m.source(s))?;
            let dir = source_dir(home, src);
            Some((env.clone(), join_root(dir, &k.root)))
        })
        .collect()
}

/// `dir/root`, or `dir` itself when the root is the source root.
pub fn join_root(dir: PathBuf, root: &str) -> PathBuf {
    if root.is_empty() {
        dir
    } else {
        dir.join(root)
    }
}

pub fn deck_file(
    m: &Manifest,
    deck: &Deck,
    corpus_dir: &Path,
    home: &Path,
) -> Result<PathBuf, Error> {
    let path = if deck.is_vendored() {
        corpus_dir.join(&deck.path)
    } else {
        let pdk = m.pdk(&deck.pdk);
        let root = pdk.map(|k| k.root.as_str()).unwrap_or("");
        let source = deck.source.as_ref().and_then(|s| m.source(s));
        match source {
            Some(src) => source_dir(home, src).join(root).join(&deck.path),
            None => corpus_dir.join(&deck.path),
        }
    };
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::MissingDeck {
            id: deck.id.clone(),
            path,
        })
    }
}

/// A fresh, empty run directory for `id` under `home/run`.
pub fn prepare_run_dir(home: &Path, id: &str) -> Result<PathBuf, Error> {
    let dir = home.join("run").join(id);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    }
    fs::create_dir_all(&dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    Ok(dir)
}

/// A finished oracle process.
struct Exited {
    exit_code: Option<i32>,
    timed_out: bool,
}

/// Run `oracle` with `args` in `dir` under `env`, killing it at `timeout`.
fn spawn_timed(
    oracle: &Oracle,
    args: &[&std::ffi::OsStr],
    dir: &Path,
    env: &BTreeMap<String, PathBuf>,
    timeout: Duration,
    stdout: &Path,
) -> Result<Exited, Error> {
    let out = File::create(stdout).map_err(|e| Error::Io(format!("{}: {e}", stdout.display())))?;
    let err_path = stdout.with_extension("err.txt");
    let err =
        File::create(&err_path).map_err(|e| Error::Io(format!("{}: {e}", err_path.display())))?;
    let mut cmd = Command::new(&oracle.path);
    cmd.args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err));
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| Error::Io(format!("{}: {e}", oracle.path.display())))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Ok(Exited {
                    exit_code: status.code(),
                    timed_out: false,
                })
            }
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(POLL),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(Exited {
                    exit_code: None,
                    timed_out: true,
                });
            }
            Err(e) => return Err(Error::Io(format!("{}: {e}", oracle.path.display()))),
        }
    }
}

fn tail(path: &Path, fallback: &Path) -> String {
    let read = |p: &Path| fs::read(p).ok().filter(|b| !b.is_empty());
    let bytes = read(path).or_else(|| read(fallback)).unwrap_or_default();
    let start = bytes.len().saturating_sub(LOG_TAIL_BYTES);
    String::from_utf8_lossy(&bytes[start..]).into_owned()
}

/// What `run` executes. Every verified deck by default; `--ci` narrows to
/// the CI gate; `--only` names decks explicitly, whatever their flags, and
/// combines with `--ci`; `--pdk` narrows any of these to one PDK.
pub fn selection(m: &Manifest, pdk: Option<&str>, only: &[String], ci: bool) -> Selection {
    if only.is_empty() && pdk.is_none() {
        return if ci {
            Selection::Ci
        } else {
            Selection::Verified
        };
    }
    let ids = m
        .deck
        .iter()
        .filter(|d| pdk.is_none_or(|p| p == d.pdk))
        .filter(|d| !ci || d.ci)
        // Without --only a deck must be verified. A deck named by --only
        // runs whatever its flags say, and --ci still narrows it.
        .filter(|d| {
            if only.is_empty() {
                d.verified
            } else {
                only.contains(&d.id)
            }
        })
        .map(|d| d.id.clone())
        .collect();
    Selection::Ids(ids)
}

/// Run every deck in `selection`, in manifest order.
pub fn run_all(
    oracle: &Oracle,
    m: &Manifest,
    corpus_dir: &Path,
    home: &Path,
    selection: &Selection,
) -> Result<Report, Error> {
    if let Selection::Ids(ids) = selection {
        if let Some(id) = ids.iter().find(|i| !m.deck.iter().any(|d| &d.id == *i)) {
            return Err(Error::UnknownDeck(id.clone()));
        }
    }
    let env = pdk_env(m, home);
    let mut decks = Vec::new();
    for deck in m.deck.iter().filter(|d| selection.includes(d)) {
        decks.push(run_deck(oracle, m, deck, corpus_dir, home, &env)?);
    }
    Ok(Report {
        schema: crate::manifest::SCHEMA_VERSION,
        oracle: OracleInfo {
            path: oracle.path.display().to_string(),
            kind: oracle.kind.clone(),
            pinned: oracle.pinned_at(corpus_dir.parent().unwrap_or(Path::new(""))),
            version: oracle.version.clone(),
        },
        decks,
    })
}

pub fn run_deck(
    oracle: &Oracle,
    m: &Manifest,
    deck: &Deck,
    corpus_dir: &Path,
    home: &Path,
    env: &BTreeMap<String, PathBuf>,
) -> Result<DeckResult, Error> {
    let file = deck_file(m, deck, corpus_dir, home)?;
    let dir = prepare_run_dir(home, &deck.id)?;
    let raw = dir.join("out.raw");
    let log = dir.join("ngspice.log");
    let stdout = dir.join("stdout.txt");
    let start = Instant::now();
    // `-n` skips every .spiceinit, so a deck's result never depends on the
    // directory or the machine it runs in; the pinned oracle adds it too.
    let exited = spawn_timed(
        oracle,
        [
            std::ffi::OsStr::new("-n"),
            std::ffi::OsStr::new("-b"),
            std::ffi::OsStr::new("-r"),
            raw.as_os_str(),
            std::ffi::OsStr::new("-o"),
            log.as_os_str(),
            file.as_os_str(),
        ]
        .as_slice(),
        &dir,
        env,
        Duration::from_secs(deck.timeout_s),
        &stdout,
    )?;
    let raw_bytes = fs::metadata(&raw).map(|m| m.len()).unwrap_or(0);
    let status = if exited.timed_out {
        Status::Timeout
    } else if exited.exit_code == Some(0) {
        Status::Pass
    } else {
        Status::Fail
    };
    Ok(DeckResult {
        id: deck.id.clone(),
        pdk: deck.pdk.clone(),
        analyses: deck.analyses.clone(),
        devices: deck.devices,
        nodes: deck.nodes,
        runtime: deck.runtime.clone(),
        ci: deck.ci,
        status,
        exit_code: exited.exit_code,
        wall_s: start.elapsed().as_secs_f64(),
        raw_bytes,
        run_dir: dir.display().to_string(),
        log_tail: tail(&log, &dir.join("stdout.err.txt")),
    })
}

/// The oracle's expanded listing of `file`: the deck with a control block that
/// prints `listing e` and quits before any analysis runs.
pub fn expanded_listing(
    oracle: &Oracle,
    file: &Path,
    dir: &Path,
    env: &BTreeMap<String, PathBuf>,
) -> Result<String, Error> {
    let text =
        fs::read_to_string(file).map_err(|e| Error::Io(format!("{}: {e}", file.display())))?;
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("");
    let mut injected = format!(
        "{title}\n.control\nset width=1000000\nlisting e\nquit\n.endc\n{}\n",
        lines.collect::<Vec<_>>().join("\n")
    );
    injected.truncate(injected.trim_end().len() + 1);
    let listing_deck = dir.join("listing.spice");
    fs::write(&listing_deck, injected)
        .map_err(|e| Error::Io(format!("{}: {e}", listing_deck.display())))?;
    let stdout = dir.join("listing.txt");
    // `-n`, as in `run_deck`, so a .spiceinit cannot change what is counted.
    let exited = spawn_timed(
        oracle,
        [
            std::ffi::OsStr::new("-n"),
            std::ffi::OsStr::new("-b"),
            listing_deck.as_os_str(),
        ]
        .as_slice(),
        dir,
        env,
        Duration::from_secs(120),
        &stdout,
    )?;
    if exited.timed_out {
        return Err(Error::Listing {
            id: dir.display().to_string(),
            detail: "the oracle was killed after 120 s".into(),
        });
    }
    if exited.exit_code != Some(0) {
        return Err(Error::Listing {
            id: dir.display().to_string(),
            detail: format!(
                "the oracle exited {}\n{}",
                exited
                    .exit_code
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "on a signal".into()),
                tail(&dir.join("listing.err.txt"), &stdout)
            ),
        });
    }
    fs::read_to_string(&stdout).map_err(|e| Error::Io(format!("{}: {e}", stdout.display())))
}
