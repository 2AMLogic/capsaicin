//! The corpus manifest: its data model, the invariants every entry obeys and
//! the size classes a deck falls into.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::{Component, Path, PathBuf},
};

use serde::Deserialize;

use crate::digest;

/// The only manifest schema this tool reads.
pub const SCHEMA_VERSION: u32 = 1;

/// Analyses a deck may declare, by ngspice card name.
pub const ANALYSES: &[&str] = &["op", "dc", "ac", "tran", "noise", "tf", "pz", "sens", "sw"];

/// Expected wall time of a deck under the oracle.
pub const RUNTIMES: &[&str] = &["short", "medium", "long"];

/// The prefix every PDK directory variable carries; a deck reads its model
/// library as `.lib "$CAPSAICIN_PDK_<ID>/..."`.
pub const PDK_ENV_PREFIX: &str = "CAPSAICIN_PDK_";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: Schema,
    pub policy: Policy,
    #[serde(default)]
    pub size_class: Vec<SizeClass>,
    #[serde(default)]
    pub pdk: Vec<Pdk>,
    #[serde(default)]
    pub source: Vec<Source>,
    pub deck: Vec<Deck>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    pub version: u32,
}

/// What the corpus promises about itself; `validate` enforces it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub min_decks: usize,
    pub min_pdks: usize,
    pub min_ci_decks: usize,
}

/// Upper bounds on a deck's expanded element and node counts. A deck belongs to
/// the first class whose bounds both hold; the last class has none.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeClass {
    pub name: String,
    pub max_devices: Option<u32>,
    pub max_nodes: Option<u32>,
}

impl SizeClass {
    fn holds(&self, devices: u32, nodes: u32) -> bool {
        self.max_devices.is_none_or(|m| devices <= m) && self.max_nodes.is_none_or(|m| nodes <= m)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pdk {
    pub id: String,
    pub title: String,
    /// Licence of the model library as published by `source`.
    pub licence: String,
    #[serde(default)]
    pub source: Option<String>,
    /// Directory inside the source that `library` and the decks' paths are
    /// relative to; empty for the source root.
    #[serde(default)]
    pub root: String,
    /// The library's entry file, relative to `root`.
    #[serde(default)]
    pub library: Option<String>,
    /// The library section decks select (`tt`, `typical`, ...).
    #[serde(default)]
    pub corner: Option<String>,
    /// Environment variable the runner sets to the materialized `root`.
    #[serde(default)]
    pub env: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    /// A git repository checked out sparsely at `revision`.
    Git,
    /// Individual files downloaded from `url` and checked against `sha256`.
    Files,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub kind: SourceKind,
    /// `Git`: the repository to clone. `Files`: the base URL; `{revision}` is
    /// replaced by `revision` before each file path is appended.
    pub url: String,
    /// Full commit id: forty lowercase hex digits.
    pub revision: String,
    pub licence: String,
    /// Sparse-checkout patterns (`Git` only).
    #[serde(default)]
    pub sparse: Vec<String>,
    /// Digest of the materialized tree after fixups; recorded by `fetch`.
    #[serde(default)]
    pub tree_sha256: Option<String>,
    #[serde(default)]
    pub fixup: Vec<Fixup>,
    #[serde(default)]
    pub files: Vec<FilePin>,
}

/// A literal text replacement applied to one upstream file after checkout.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixup {
    pub path: String,
    pub find: String,
    pub replace: String,
    /// How many times `find` must occur; any other count is an error.
    #[serde(default = "one")]
    pub count: usize,
    pub reason: String,
}

fn one() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePin {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub id: String,
    pub title: String,
    pub pdk: String,
    /// Vendored: relative to the corpus directory. Upstream: relative to the
    /// PDK's `root` directory inside `source`.
    pub path: String,
    pub licence: String,
    /// SHA-256 of the deck file as run: a content pin for a vendored deck, a
    /// second pin on top of the source revision for an upstream one.
    pub sha256: String,
    #[serde(default)]
    pub source: Option<String>,
    pub analyses: Vec<String>,
    /// Elements in the oracle's expanded listing (subcircuits flattened).
    pub devices: u32,
    /// Distinct non-ground nodes in that listing.
    pub nodes: u32,
    pub runtime: String,
    /// Run in the CI oracle gate.
    #[serde(default)]
    pub ci: bool,
    /// Seen to run to completion under the pinned oracle; the CI gate proves
    /// it again on every run.
    #[serde(default)]
    pub verified: bool,
    #[serde(default = "default_timeout_s")]
    pub timeout_s: u64,
    #[serde(default)]
    pub description: String,
}

fn default_timeout_s() -> u64 {
    60
}

impl Deck {
    /// A deck in the tree (no `source`).
    pub fn is_vendored(&self) -> bool {
        self.source.is_none()
    }

    /// The first size class whose bounds this deck's counts satisfy.
    pub fn size_class<'a>(&self, m: &'a Manifest) -> &'a str {
        m.size_class
            .iter()
            .find(|c| c.holds(self.devices, self.nodes))
            .map(|c| c.name.as_str())
            .unwrap_or("unclassified")
    }
}

#[derive(Debug)]
pub enum Error {
    Parse(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse(msg) => write!(f, "manifest does not parse: {msg}"),
            Error::Io(msg) => write!(f, "manifest unreadable: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

/// Read and parse the manifest at `path`.
pub fn load(path: &Path) -> Result<Manifest, Error> {
    let text =
        std::fs::read_to_string(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Manifest, Error> {
    toml::from_str(text).map_err(|e| Error::Parse(e.to_string()))
}

pub fn is_sha256(s: &str) -> bool {
    digest::is_hex64(s)
}

/// A full git commit id: forty lowercase hex digits.
pub fn is_commit(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// A pdk or source id: lower-case letters, digits, `-` and `_`, with no
/// leading, trailing or doubled separator. Sources keep the upstream
/// repository's own spelling (`sky130_fd_pr`).
fn is_slug(s: &str) -> bool {
    s.split(['-', '_']).all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn is_simple_relative(p: &str) -> bool {
    !p.is_empty()
        && !p.contains('\\')
        && !p.contains(':')
        && Path::new(p)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

impl Manifest {
    pub fn source(&self, id: &str) -> Option<&Source> {
        self.source.iter().find(|s| s.id == id)
    }

    pub fn pdk(&self, id: &str) -> Option<&Pdk> {
        self.pdk.iter().find(|p| p.id == id)
    }

    /// Path of a vendored deck inside `corpus_dir`, when it exists there.
    pub fn vendored_path(&self, deck: &Deck, corpus_dir: &Path) -> Option<PathBuf> {
        if !deck.is_vendored() {
            return None;
        }
        let path = corpus_dir.join(&deck.path);
        path.is_file().then_some(path)
    }

    /// The selectors that name nothing in the manifest, as messages: a `--pdk`
    /// or `--only` id that matches no PDK or deck. An empty selection is a
    /// pass, so a gate command must reject these rather than filter them away.
    pub fn unknown_selectors(&self, pdk: Option<&str>, only: &[String]) -> Vec<String> {
        let mut bad = Vec::new();
        if let Some(p) = pdk.filter(|p| self.pdk(p).is_none()) {
            bad.push(format!("no pdk {p}"));
        }
        for id in only {
            if !self.deck.iter().any(|d| &d.id == id) {
                bad.push(format!("no deck {id}"));
            }
        }
        bad
    }

    /// Number of decks per PDK id, in id order.
    pub fn decks_per_pdk(&self) -> BTreeMap<&str, usize> {
        let mut counts = BTreeMap::new();
        for d in &self.deck {
            *counts.entry(d.pdk.as_str()).or_insert(0) += 1;
        }
        counts
    }

    /// Every problem the manifest has, each naming the entry it concerns.
    pub fn validate(&self, corpus_dir: &Path) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema.version != SCHEMA_VERSION {
            problems.push(format!(
                "schema: version {} is not {SCHEMA_VERSION}",
                self.schema.version
            ));
        }
        self.validate_size_classes(&mut problems);
        self.validate_pdks(&mut problems);
        self.validate_sources(&mut problems);
        self.validate_decks(corpus_dir, &mut problems);
        self.validate_policy(&mut problems);
        problems
    }

    fn validate_size_classes(&self, p: &mut Vec<String>) {
        if self.size_class.is_empty() {
            p.push("size_class: at least one is required".into());
            return;
        }
        let mut names = BTreeSet::new();
        for c in &self.size_class {
            if c.name.is_empty() || !names.insert(c.name.as_str()) {
                p.push(format!("size_class {}: duplicate or empty name", c.name));
            }
            if c.max_devices.is_some() != c.max_nodes.is_some() {
                p.push(format!(
                    "size_class {}: max_devices and max_nodes come together",
                    c.name
                ));
            }
        }
        if self
            .size_class
            .last()
            .is_some_and(|c| c.max_devices.is_some())
        {
            p.push("size_class: the last class must leave both bounds open".into());
        }
    }

    fn validate_pdks(&self, p: &mut Vec<String>) {
        let mut ids = BTreeSet::new();
        let mut envs = BTreeSet::new();
        for k in &self.pdk {
            let at = format!("pdk {}", k.id);
            if !is_slug(&k.id) || !ids.insert(k.id.as_str()) {
                p.push(format!(
                    "{at}: id must be a unique slug (a-z, 0-9, - and _)"
                ));
            }
            if k.title.is_empty() {
                p.push(format!("{at}: no title"));
            }
            if k.licence.is_empty() {
                p.push(format!("{at}: no licence"));
            }
            if let Some(src) = &k.source {
                if self.source(src).is_none() {
                    p.push(format!("{at}: unknown source {src}"));
                }
            } else if k.env.is_some() {
                p.push(format!("{at}: an env var needs a source to point at"));
            }
            if !k.root.is_empty() && !is_simple_relative(k.root.trim_end_matches('/')) {
                p.push(format!("{at}: root must be a simple relative path"));
            }
            if let Some(lib) = &k.library {
                if !is_simple_relative(lib) {
                    p.push(format!("{at}: library must be a simple relative path"));
                }
            }
            if let Some(env) = &k.env {
                let suffix = env.strip_prefix(PDK_ENV_PREFIX).unwrap_or("");
                if suffix.is_empty()
                    || !suffix
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                {
                    p.push(format!(
                        "{at}: env {env} must be {PDK_ENV_PREFIX}<UPPERCASE_ID>"
                    ));
                }
                if !envs.insert(env.as_str()) {
                    p.push(format!("{at}: env {env} is used by another pdk"));
                }
            }
        }
    }

    fn validate_sources(&self, p: &mut Vec<String>) {
        let mut ids = BTreeSet::new();
        for s in &self.source {
            let at = format!("source {}", s.id);
            if !is_slug(&s.id) || !ids.insert(s.id.as_str()) {
                p.push(format!(
                    "{at}: id must be a unique slug (a-z, 0-9, - and _)"
                ));
            }
            if !is_commit(&s.revision) {
                p.push(format!("{at}: revision is not a full commit id"));
            }
            if s.licence.is_empty() {
                p.push(format!("{at}: no licence"));
            }
            if s.url.is_empty() {
                p.push(format!("{at}: no url"));
            }
            match s.tree_sha256.as_deref() {
                Some(d) if is_sha256(d) => {}
                Some(_) => p.push(format!("{at}: tree_sha256 is not 64 hex digits")),
                None => p.push(format!(
                    "{at}: no tree_sha256; run `capsaicin-corpus fetch` and record the digest it prints"
                )),
            }
            match s.kind {
                SourceKind::Git => {
                    if s.sparse.is_empty() {
                        p.push(format!("{at}: a git source needs sparse patterns"));
                    }
                    if !s.files.is_empty() {
                        p.push(format!("{at}: a git source lists no files"));
                    }
                }
                SourceKind::Files => {
                    if !s.sparse.is_empty() {
                        p.push(format!("{at}: a files source has no sparse patterns"));
                    }
                    if s.files.is_empty() {
                        p.push(format!("{at}: a files source needs files"));
                    }
                    let mut paths = BTreeSet::new();
                    for f in &s.files {
                        if !is_simple_relative(&f.path) || !paths.insert(f.path.as_str()) {
                            p.push(format!(
                                "{at}: file {} must be a unique relative path",
                                f.path
                            ));
                        }
                        if !is_sha256(&f.sha256) {
                            p.push(format!("{at}: file {} has no valid sha256", f.path));
                        }
                    }
                }
            }
            for x in &s.fixup {
                let at = format!("{at} fixup {}", x.path);
                if !is_simple_relative(&x.path) {
                    p.push(format!("{at}: path must be a simple relative path"));
                }
                if x.find.is_empty() {
                    p.push(format!("{at}: empty find"));
                }
                if x.count == 0 {
                    p.push(format!("{at}: count must be at least 1"));
                }
                if x.reason.is_empty() {
                    p.push(format!("{at}: no reason"));
                }
            }
        }
    }

    fn validate_decks(&self, corpus_dir: &Path, p: &mut Vec<String>) {
        let mut ids = BTreeSet::new();
        for d in &self.deck {
            let at = format!("deck {}", d.id);
            if !is_kebab(&d.id) {
                p.push(format!("{at}: id must be kebab-case"));
            }
            if !ids.insert(d.id.as_str()) {
                p.push(format!("{at}: duplicate deck id"));
            }
            if d.title.is_empty() {
                p.push(format!("{at}: no title"));
            }
            if d.licence.is_empty() {
                p.push(format!("{at}: no licence"));
            }
            if !is_sha256(&d.sha256) {
                p.push(format!("{at}: sha256 is not 64 hex digits"));
            }
            let pdk = self.pdk(&d.pdk);
            if pdk.is_none() {
                p.push(format!("{at}: unknown pdk {}", d.pdk));
            }
            if !is_simple_relative(&d.path) {
                p.push(format!("{at}: path must be a simple relative path"));
            }
            if let Some(src) = &d.source {
                if self.source(src).is_none() {
                    p.push(format!("{at}: unknown source {src}"));
                }
                if pdk.and_then(|k| k.source.as_deref()) != Some(src.as_str()) {
                    p.push(format!("{at}: source {src} is not the pdk's source"));
                }
            }
            if d.is_vendored() {
                let path = corpus_dir.join(&d.path);
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        if digest::sha256_bytes(&bytes) != d.sha256 {
                            p.push(format!(
                                "{at}: sha256 does not match {} (re-run `capsaicin-corpus pin`)",
                                d.path
                            ));
                        }
                    }
                    Err(_) => p.push(format!("{at}: vendored file {} is missing", d.path)),
                }
            }
            if d.analyses.is_empty() {
                p.push(format!("{at}: no analysis declared"));
            }
            let mut seen = BTreeSet::new();
            for a in &d.analyses {
                if !ANALYSES.contains(&a.as_str()) {
                    p.push(format!("{at}: unknown analysis {a}"));
                }
                if !seen.insert(a.as_str()) {
                    p.push(format!("{at}: analysis {a} listed twice"));
                }
            }
            if !RUNTIMES.contains(&d.runtime.as_str()) {
                p.push(format!(
                    "{at}: runtime {} is not one of {RUNTIMES:?}",
                    d.runtime
                ));
            }
            if d.devices == 0 {
                p.push(format!("{at}: devices must be at least 1"));
            }
            if d.nodes == 0 {
                p.push(format!("{at}: nodes must be at least 1"));
            }
            if d.timeout_s == 0 {
                p.push(format!("{at}: timeout_s must be at least 1"));
            }
            if d.ci {
                if !d.verified {
                    p.push(format!(
                        "{at}: in the CI gate but not verified under the oracle"
                    ));
                }
                if d.runtime == "long" {
                    p.push(format!("{at}: a long deck does not belong in the CI gate"));
                }
            }
            if d.size_class(self) == "unclassified" {
                p.push(format!("{at}: no size class holds"));
            }
        }
    }

    fn validate_policy(&self, p: &mut Vec<String>) {
        if self.deck.len() < self.policy.min_decks {
            p.push(format!(
                "policy: {} decks, fewer than {}",
                self.deck.len(),
                self.policy.min_decks
            ));
        }
        let pdks = self.decks_per_pdk().len();
        if pdks < self.policy.min_pdks {
            p.push(format!(
                "policy: {pdks} pdks carry decks, fewer than {}",
                self.policy.min_pdks
            ));
        }
        let ci = self.deck.iter().filter(|d| d.ci).count();
        if ci < self.policy.min_ci_decks {
            p.push(format!(
                "policy: {ci} decks in the CI gate, fewer than {}",
                self.policy.min_ci_decks
            ));
        }
    }
}

/// Validate a manifest in memory, returning `Err` with every problem.
pub fn validate(m: &Manifest, corpus_dir: &Path) -> Result<(), Vec<String>> {
    let problems = m.validate(corpus_dir);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}
