//! Materializing pinned sources outside the tree, and verifying them again
//! without the network.

use std::{
    fmt,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    digest,
    manifest::{Source, SourceKind},
};

/// Where a source is materialized: `<home>/source/<id>`.
pub fn source_dir(home: &Path, source: &Source) -> PathBuf {
    home.join("source").join(&source.id)
}

#[derive(Debug)]
pub enum Error {
    Offline(String),
    Git(String),
    Download(String),
    Digest {
        path: String,
        expected: String,
        actual: String,
    },
    Fixup {
        path: String,
        find: String,
        expected: usize,
        actual: usize,
    },
    Revision {
        expected: String,
        actual: String,
    },
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Offline(msg) => write!(f, "offline, and {msg}"),
            Error::Git(msg) => write!(f, "git: {msg}"),
            Error::Download(msg) => write!(f, "download: {msg}"),
            Error::Digest {
                path,
                expected,
                actual,
            } => write!(f, "{path}: sha256 {actual} is not the pinned {expected}"),
            Error::Fixup {
                path,
                find,
                expected,
                actual,
            } => write!(
                f,
                "{path}: fixup text {find:?} occurs {actual} times, expected {expected}"
            ),
            Error::Revision { expected, actual } => {
                write!(f, "checked out {actual}, pinned {expected}")
            }
            Error::Io(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

fn io(path: &Path, e: io::Error) -> Error {
    Error::Io(format!("{}: {e}", path.display()))
}

#[derive(Debug)]
pub struct Fetched {
    pub dir: PathBuf,
    pub tree_sha256: String,
    /// Whether this call wrote the tree (`false` when an existing tree already
    /// verified).
    pub changed: bool,
}

/// Materialize `source` under `home`. An existing tree that verifies against
/// the manifest is left untouched; anything else is removed and fetched again,
/// so an interrupted or edited tree never survives to a run.
pub fn materialize(home: &Path, source: &Source, offline: bool) -> Result<Fetched, Error> {
    let dir = source_dir(home, source);
    if dir.exists() {
        match check(&dir, source) {
            Ok(tree_sha256) => {
                return Ok(Fetched {
                    dir,
                    tree_sha256,
                    changed: false,
                })
            }
            Err(e) if offline => {
                return Err(Error::Offline(format!("{dir:?} does not verify: {e}")))
            }
            Err(_) => {
                fs::remove_dir_all(&dir).map_err(|e| io(&dir, e))?;
            }
        }
    } else if offline {
        return Err(Error::Offline(format!("{:?} is not materialized", dir)));
    }
    fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
    match source.kind {
        SourceKind::Git => fetch_git(&dir, source)?,
        SourceKind::Files => fetch_files(&dir, source)?,
    }
    apply_fixups(&dir, &source.fixup)?;
    let tree_sha256 = digest::tree_digest(&dir).map_err(|e| io(&dir, e))?;
    if let Some(pinned) = &source.tree_sha256 {
        if *pinned != tree_sha256 {
            return Err(Error::Digest {
                path: format!("tree {}", dir.display()),
                expected: pinned.clone(),
                actual: tree_sha256,
            });
        }
    }
    Ok(Fetched {
        dir,
        tree_sha256,
        changed: true,
    })
}

/// Check a materialized source without the network; returns its tree digest.
/// Unlike [`materialize`]'s reuse check this insists on a recorded pin.
pub fn verify(home: &Path, source: &Source) -> Result<String, Error> {
    let dir = source_dir(home, source);
    if !dir.is_dir() {
        return Err(Error::Io(format!(
            "{} is not materialized; run `capsaicin-corpus fetch`",
            dir.display()
        )));
    }
    check(&dir, source)?;
    match &source.tree_sha256 {
        Some(pinned) => Ok(pinned.clone()),
        None => Err(Error::Io(format!(
            "source {}: no tree_sha256 recorded in the manifest",
            source.id
        ))),
    }
}

fn check(dir: &Path, source: &Source) -> Result<String, Error> {
    if source.kind == SourceKind::Git {
        let head = git(dir, &["rev-parse", "HEAD"])?;
        if head != source.revision {
            return Err(Error::Revision {
                expected: source.revision.clone(),
                actual: head,
            });
        }
    }
    let actual = digest::tree_digest(dir).map_err(|e| io(dir, e))?;
    match &source.tree_sha256 {
        Some(pinned) if pinned == &actual => Ok(actual),
        Some(pinned) => Err(Error::Digest {
            path: format!("tree {}", dir.display()),
            expected: pinned.clone(),
            actual,
        }),
        None => Ok(actual),
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String, Error> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| Error::Git(format!("cannot start git: {e}")))?;
    if !out.status.success() {
        return Err(Error::Git(format!(
            "{} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn fetch_git(dir: &Path, source: &Source) -> Result<(), Error> {
    git(dir, &["init", "-q"])?;
    git(dir, &["remote", "add", "origin", &source.url])?;
    git(dir, &["config", "core.autocrlf", "false"])?;
    git(dir, &["config", "advice.detachedHead", "false"])?;
    let mut sparse = vec!["sparse-checkout", "set", "--no-cone"];
    sparse.extend(source.sparse.iter().map(String::as_str));
    git(dir, &sparse)?;
    git(
        dir,
        &[
            "fetch",
            "-q",
            "--depth",
            "1",
            "--filter=blob:none",
            "origin",
            &source.revision,
        ],
    )?;
    git(dir, &["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    let head = git(dir, &["rev-parse", "HEAD"])?;
    if head != source.revision {
        return Err(Error::Revision {
            expected: source.revision.clone(),
            actual: head,
        });
    }
    Ok(())
}

fn fetch_files(dir: &Path, source: &Source) -> Result<(), Error> {
    let base = source.url.replace("{revision}", &source.revision);
    let base = if base.ends_with('/') {
        base
    } else {
        format!("{base}/")
    };
    for file in &source.files {
        let target = dir.join(&file.path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        let tmp = target.with_extension("part");
        let status = Command::new("curl")
            .args(["-fsSL", "--retry", "3", "--proto", "=https,file", "-o"])
            .arg(&tmp)
            .arg(format!("{base}{}", file.path))
            .status()
            .map_err(|e| Error::Download(format!("cannot start curl: {e}")))?;
        if !status.success() {
            let _ = fs::remove_file(&tmp);
            return Err(Error::Download(format!("{}: curl {}", file.path, status)));
        }
        let bytes = fs::read(&tmp).map_err(|e| io(&tmp, e))?;
        let actual = digest::sha256_bytes(&bytes);
        if actual != file.sha256 {
            let _ = fs::remove_file(&tmp);
            return Err(Error::Digest {
                path: file.path.clone(),
                expected: file.sha256.clone(),
                actual,
            });
        }
        fs::rename(&tmp, &target).map_err(|e| io(&target, e))?;
    }
    Ok(())
}

/// Apply each fixup as a literal replacement, insisting on exactly `count`
/// occurrences so an upstream edit cannot silently skip or over-apply one.
fn apply_fixups(dir: &Path, fixups: &[crate::manifest::Fixup]) -> Result<(), Error> {
    for x in fixups {
        let path = dir.join(&x.path);
        let text = fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        let actual = text.matches(&x.find).count();
        if actual != x.count {
            return Err(Error::Fixup {
                path: x.path.clone(),
                find: x.find.clone(),
                expected: x.count,
                actual,
            });
        }
        let mut out = File::create(&path).map_err(|e| io(&path, e))?;
        out.write_all(text.replace(&x.find, &x.replace).as_bytes())
            .map_err(|e| io(&path, e))?;
    }
    Ok(())
}
