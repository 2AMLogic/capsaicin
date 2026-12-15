//! `capsaicin-profile corpus`: every deck of the manifest, run several
//! times under the oracle with the environment its PDK needs, one file of
//! reports per deck and the summary beside them.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use capsaicin_corpus::{
    digest,
    fetch::source_dir,
    manifest::{Deck, Manifest},
    run,
};
use serde::{Deserialize, Serialize};

use crate::cli::{CorpusOptions, Options, DEFAULT_SUMMARY_FILE};
use crate::host;
use crate::oracle::{self, Oracle};
use crate::profile;
use crate::report::Report;
use crate::summary;

pub const DECK_SCHEMA_VERSION: u32 = 1;
pub const DECK_KIND: &str = "capsaicin-profile-corpus-deck";
const ORACLE_ENV: [&str; 2] = ["CAPSAICIN_NGSPICE", "NGSPICE"];

#[derive(Debug)]
pub enum Error {
    Usage(String),
    Manifest(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Usage(message) | Error::Manifest(message) | Error::Io(message) => {
                write!(f, "{message}")
            }
        }
    }
}

/// The manifest a run read, by its path from the workspace root and its digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestRef {
    pub path: String,
    pub sha256: String,
}

/// A deck as the manifest describes it, with its size class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckInfo {
    pub id: String,
    pub title: String,
    pub pdk: String,
    pub path: String,
    /// The manifest's content pin of the deck file.
    pub sha256: String,
    pub licence: String,
    pub source: Option<String>,
    pub analyses: Vec<String>,
    pub devices: u32,
    pub nodes: u32,
    pub runtime: String,
    pub ci: bool,
    pub size_class: String,
    pub description: String,
}

/// The oracle a corpus run used, and the pin it came from when the
/// repository's wrapper provided it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OraclePin {
    pub wrapper: Option<String>,
    pub binary: String,
    pub version: String,
    pub configure: Option<String>,
    pub pin: Option<String>,
}

/// What the reports do not repeat: the rest of the eight fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostExtra {
    pub physical_cores: Option<u64>,
    pub memory_kb: Option<u64>,
    pub governor: Option<String>,
    pub loadavg_1m_start: Option<f64>,
    pub loadavg_1m_end: Option<f64>,
}

/// One file under the output directory: a deck and every run of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeckRuns {
    pub schema_version: u32,
    pub kind: String,
    /// When the first run started, UTC.
    pub measured_at: String,
    /// When the last run ended, UTC.
    pub finished_at: String,
    pub manifest: Option<ManifestRef>,
    pub deck: DeckInfo,
    pub oracle: OraclePin,
    /// The variables added to the oracle's environment for the PDK.
    pub environment: BTreeMap<String, String>,
    pub cwd: String,
    /// The invocation that produced the file, its program named as
    /// `capsaicin-profile`.
    pub command: Vec<String>,
    pub host: HostExtra,
    #[serde(skip_serializing)]
    pub runs: Vec<Report>,
}

impl DeckRuns {
    /// The file as text: the fields above, then one compact report per line.
    pub fn to_json_text(&self) -> serde_json::Result<String> {
        let mut reports = Vec::with_capacity(self.runs.len());
        for report in &self.runs {
            reports.push(format!("    {}", serde_json::to_string(report)?));
        }
        let mut text = serde_json::to_string_pretty(self)?;
        text.pop();
        text.pop();
        text.push_str(",\n  \"runs\": [");
        if !reports.is_empty() {
            text.push('\n');
            text.push_str(&reports.join(",\n"));
        }
        text.push_str("\n  ]\n}\n");
        Ok(text)
    }
}

/// What the run ended with.
pub struct Outcome {
    pub decks: usize,
    pub failures: usize,
}

fn io_error(path: &Path, error: impl fmt::Display) -> Error {
    Error::Io(format!("{}: {error}", path.display()))
}

/// The manifest: `--manifest`, else `$CAPSAICIN_CORPUS_MANIFEST`, else
/// `corpus/manifest.toml` found upwards from the current directory.
fn find_manifest(given: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(path) = given {
        return path
            .is_file()
            .then(|| path.to_path_buf())
            .ok_or_else(|| Error::Usage(format!("manifest not found: {}", path.display())));
    }
    if let Some(path) = std::env::var_os("CAPSAICIN_CORPUS_MANIFEST") {
        return Ok(PathBuf::from(path));
    }
    let mut dir = std::env::current_dir().map_err(|e| Error::Io(e.to_string()))?;
    loop {
        let candidate = dir.join("corpus/manifest.toml");
        if candidate.is_file() {
            return Ok(candidate);
        }
        if !dir.pop() {
            return Err(Error::Usage(
                "no manifest: --manifest PATH, or run inside the repository".to_owned(),
            ));
        }
    }
}

/// The corpus home: `--home`, else `$CAPSAICIN_CORPUS_HOME`, else
/// `$XDG_CACHE_HOME/capsaicin/corpus`.
fn corpus_home(given: Option<&Path>) -> PathBuf {
    if let Some(path) = given {
        return path.to_path_buf();
    }
    if let Some(path) = std::env::var_os("CAPSAICIN_CORPUS_HOME") {
        return PathBuf::from(path);
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("capsaicin/corpus")
}

/// The oracle: `--ngspice`, then `$CAPSAICIN_NGSPICE`, then `$NGSPICE`, then
/// the pinned wrapper under the workspace root, then `ngspice` on `PATH`.
/// A wrapper script is asked for the binary it provides, so that the runs
/// measure the oracle and not the wrapper.
pub fn resolve_oracle(given: Option<&str>, workspace: &Path) -> Result<(Oracle, OraclePin), Error> {
    let named = given
        .map(str::to_owned)
        .or_else(|| ORACLE_ENV.iter().find_map(|name| std::env::var(name).ok()));
    let path = match named {
        Some(name) => PathBuf::from(name),
        None => {
            let wrapper = workspace.join(run::WORKSPACE_ORACLE);
            if wrapper.is_file() {
                wrapper
            } else {
                oracle::locate(None).ok_or_else(|| {
                    Error::Usage(
                        "no oracle: no --ngspice, no $CAPSAICIN_NGSPICE or $NGSPICE, no tools/oracle/ngspice and no ngspice on PATH"
                            .to_owned(),
                    )
                })?
            }
        }
    };
    identify(&path)
}

fn identify(path: &Path) -> Result<(Oracle, OraclePin), Error> {
    if !path.is_file() {
        return Err(Error::Usage(format!(
            "ngspice not found: {} is not a file",
            path.display()
        )));
    }
    let is_script = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.lines().next().map(|line| line.starts_with("#!")))
        .unwrap_or(false);
    if !is_script {
        let oracle = oracle::probe(path).map_err(|e| io_error(path, e))?;
        let pin = OraclePin {
            wrapper: None,
            binary: oracle.path.display().to_string(),
            version: oracle.version.clone(),
            configure: None,
            pin: None,
        };
        return Ok((oracle, pin));
    }
    let output = Command::new(path)
        .arg("--version")
        .output()
        .map_err(|e| io_error(path, e))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() {
        return Err(Error::Io(format!(
            "{} --version failed:\n{text}",
            path.display()
        )));
    }
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key).map(str::trim))
    };
    let binary = PathBuf::from(
        field("binary")
            .ok_or_else(|| Error::Io(format!("{} --version names no binary", path.display())))?,
    );
    let oracle = oracle::probe(&binary).map_err(|e| io_error(&binary, e))?;
    let pin = OraclePin {
        wrapper: Some(path.display().to_string()),
        binary: binary.display().to_string(),
        version: oracle.version.clone(),
        configure: field("configure").map(str::to_owned),
        pin: field("pin").map(str::to_owned),
    };
    Ok((oracle, pin))
}

/// The decks the options select, in manifest order, with the selection
/// rules of `capsaicin-corpus run`.
fn selected<'a>(m: &'a Manifest, options: &CorpusOptions) -> Result<Vec<&'a Deck>, Error> {
    let bad = m.unknown_selectors(options.pdk.as_deref(), &options.only);
    if !bad.is_empty() {
        return Err(Error::Usage(format!("{} in the manifest", bad.join(", "))));
    }
    let selection = run::selection(m, options.pdk.as_deref(), &options.only, options.ci);
    let includes = |deck: &Deck| match &selection {
        run::Selection::Verified => deck.verified,
        run::Selection::Ci => deck.ci,
        run::Selection::Ids(ids) => ids.iter().any(|id| id == &deck.id),
    };
    Ok(m.deck.iter().filter(|deck| includes(deck)).collect())
}

fn deck_file(m: &Manifest, deck: &Deck, corpus: &Path, home: &Path) -> Result<PathBuf, Error> {
    let path = if deck.is_vendored() {
        corpus.join(&deck.path)
    } else {
        let root = m.pdk(&deck.pdk).map(|k| k.root.as_str()).unwrap_or("");
        match deck.source.as_ref().and_then(|s| m.source(s)) {
            Some(source) => source_dir(home, source).join(root).join(&deck.path),
            None => corpus.join(&deck.path),
        }
    };
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::Manifest(format!(
            "deck {}: {} does not exist; run `capsaicin-corpus fetch`",
            deck.id,
            path.display()
        )))
    }
}

fn deck_info(m: &Manifest, deck: &Deck) -> DeckInfo {
    DeckInfo {
        id: deck.id.clone(),
        title: deck.title.clone(),
        pdk: deck.pdk.clone(),
        path: deck.path.clone(),
        sha256: deck.sha256.clone(),
        licence: deck.licence.clone(),
        source: deck.source.clone(),
        analyses: deck.analyses.clone(),
        devices: deck.devices,
        nodes: deck.nodes,
        runtime: deck.runtime.clone(),
        ci: deck.ci,
        size_class: deck.size_class(m).to_owned(),
        description: deck.description.clone(),
    }
}

/// The PDK directories the decks read, as the oracle's environment.
fn pdk_environment(m: &Manifest, home: &Path) -> Result<BTreeMap<String, String>, Error> {
    let mut env = BTreeMap::new();
    for (name, dir) in run::pdk_env(m, home) {
        if !dir.is_dir() {
            return Err(Error::Manifest(format!(
                "{name} points at {}, which does not exist; run `capsaicin-corpus fetch`",
                dir.display()
            )));
        }
        env.insert(name, dir.display().to_string());
    }
    Ok(env)
}

/// The invocation with its program named as `capsaicin-profile`, so that a
/// committed file does not carry the path of a build directory.
fn normalized_command(argv: &[String]) -> Vec<String> {
    std::iter::once("capsaicin-profile".to_owned())
        .chain(argv.iter().skip(1).cloned())
        .collect()
}

/// The manifest's path from the workspace root when it is under it.
fn manifest_ref(manifest: &Path, workspace: &Path) -> Option<ManifestRef> {
    let sha256 = digest::sha256_file(manifest).ok()?;
    let relative = manifest.strip_prefix(workspace).unwrap_or(manifest);
    Some(ManifestRef {
        path: relative.to_string_lossy().into_owned(),
        sha256,
    })
}

/// Run every selected deck `runs` times and write the files.
pub fn run(options: &CorpusOptions, argv: &[String]) -> Result<Outcome, Error> {
    let manifest_path = find_manifest(options.manifest.as_deref())?;
    let m = capsaicin_corpus::manifest::load(&manifest_path)
        .map_err(|e| Error::Manifest(format!("{}: {e}", manifest_path.display())))?;
    let corpus_dir = manifest_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let problems = m.validate(&corpus_dir);
    if !problems.is_empty() {
        return Err(Error::Manifest(format!(
            "{} is not valid: {}",
            manifest_path.display(),
            problems.join("; ")
        )));
    }
    let workspace = corpus_dir.parent().unwrap_or(Path::new("")).to_path_buf();
    let home = corpus_home(options.home.as_deref());
    let (_oracle, pin) = resolve_oracle(options.ngspice.as_deref(), &workspace)?;
    let env = pdk_environment(&m, &home)?;
    let decks = selected(&m, options)?;
    if decks.is_empty() {
        return Err(Error::Usage("the selection names no deck".to_owned()));
    }
    fs::create_dir_all(&options.output).map_err(|e| io_error(&options.output, e))?;
    let expect_version = pin.wrapper.as_ref().map(|_| pin.version.clone());
    let manifest = manifest_ref(&manifest_path, &workspace);
    let command = normalized_command(argv);

    eprintln!(
        "oracle: {} ({}), {} decks x {} runs, output {}",
        pin.version,
        pin.binary,
        decks.len(),
        options.runs,
        options.output.display()
    );
    let mut failures = 0;
    for deck in &decks {
        let file = deck_file(&m, deck, &corpus_dir, &home)?;
        let cwd = run::prepare_run_dir(&home, &deck.id).map_err(|e| Error::Io(e.to_string()))?;
        let mut reports = Vec::with_capacity(options.runs);
        let loadavg_start = host::loadavg();
        let measured_at = host::utc_now_iso8601();
        for n in 1..=options.runs {
            let run_options = Options {
                deck: file.clone(),
                ngspice: Some(pin.binary.clone()),
                cwd: Some(cwd.clone()),
                no_spiceinit: true,
                min_coverage: 0.0,
                expect_version: expect_version.clone(),
                env: env.clone(),
                ..Options::default()
            };
            let profiled = profile::profile(&run_options)
                .map_err(|e| Error::Io(format!("{}: {e}", deck.id)))?;
            let report = profiled.report;
            let wall = report.run.as_ref().map_or(0.0, |run| run.wall_s);
            eprintln!(
                "{:<34} run {}/{}  wall {:>9.3} s  {}  {}",
                deck.id, n, options.runs, wall, report.status, report.mode
            );
            if report.status != "ok" {
                for note in &report.notes {
                    eprintln!("    note: {note}");
                }
                for line in &report.log.error_lines {
                    eprintln!("    {line}");
                }
                failures += 1;
            }
            reports.push(report);
        }
        let deck_runs = DeckRuns {
            schema_version: DECK_SCHEMA_VERSION,
            kind: DECK_KIND.to_owned(),
            measured_at,
            finished_at: host::utc_now_iso8601(),
            manifest: manifest.clone(),
            deck: deck_info(&m, deck),
            oracle: pin.clone(),
            environment: env.clone(),
            cwd: cwd.display().to_string(),
            command: command.clone(),
            host: HostExtra {
                physical_cores: host::physical_cores(),
                memory_kb: host::memory_kb(),
                governor: host::governor(),
                loadavg_1m_start: loadavg_start,
                loadavg_1m_end: host::loadavg(),
            },
            runs: reports,
        };
        let path = options.output.join(format!("{}.json", deck.id));
        let text = deck_runs
            .to_json_text()
            .map_err(|e| Error::Io(e.to_string()))?;
        let mut out = fs::File::create(&path).map_err(|e| io_error(&path, e))?;
        out.write_all(text.as_bytes())
            .map_err(|e| io_error(&path, e))?;
    }
    let loaded = summary::load_dir(&options.output).map_err(Error::Io)?;
    let summary = summary::summarize(&loaded);
    summary::write(&options.output.join(DEFAULT_SUMMARY_FILE), &summary).map_err(Error::Io)?;
    print!("{}", summary::markdown(&summary));
    Ok(Outcome {
        decks: decks.len(),
        failures,
    })
}

/// `capsaicin-profile summarize`: the summary of a directory, written again
/// from its reports, and the tables.
pub fn summarize(dir: &Path, output: Option<&Path>) -> Result<summary::Summary, Error> {
    let loaded = summary::load_dir(dir).map_err(Error::Io)?;
    let summary = summary::summarize(&loaded);
    let default = dir.join(DEFAULT_SUMMARY_FILE);
    let path = output.unwrap_or(&default);
    summary::write(path, &summary).map_err(Error::Io)?;
    print!("{}", summary::markdown(&summary));
    Ok(summary)
}
