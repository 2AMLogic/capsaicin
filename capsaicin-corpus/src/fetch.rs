//! Materializing pinned sources outside the tree, and verifying them again
//! without the network.

use std::{
    fmt,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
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

/// How a download that fails is retried, and what bounds one that does not
/// finish.
#[derive(Debug, Clone, Copy)]
struct RetryPolicy {
    /// Attempts per file, the first included.
    attempts: u32,
    /// The wait before each retry after the first.
    delay: Duration,
    /// The bound on any one attempt, so a response that stalls mid-body
    /// cannot hold the fetch.
    attempt_timeout: Duration,
    /// What one file may spend on all its attempts and waits together: no
    /// retry starts once the next one would.
    budget: Duration,
}

impl RetryPolicy {
    /// Thirteen attempts 5 s apart ride out a run of quick refusals such as
    /// HTTP 503 through a minute of summed backoff. A stalled transfer uses
    /// its whole 60 s attempt, so the budget ends the file at the third, about
    /// three minutes in.
    const STANDARD: RetryPolicy = RetryPolicy {
        attempts: 13,
        delay: Duration::from_secs(5),
        attempt_timeout: Duration::from_secs(60),
        budget: Duration::from_secs(180),
    };
}

/// The time the retry loop reads and waits on.
trait Clock {
    fn now(&self) -> Instant;
    fn sleep(&self, duration: Duration);
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }
}

fn fetch_files(dir: &Path, source: &Source) -> Result<(), Error> {
    fetch_files_with(dir, source, &RetryPolicy::STANDARD, &SystemClock, curl)
}

/// `fetch_files` with the policy, the clock and the transfer of one attempt
/// supplied; the transfer writes `url` to `tmp` within its third argument or fails with
/// a one-line reason.
fn fetch_files_with(
    dir: &Path,
    source: &Source,
    policy: &RetryPolicy,
    clock: &impl Clock,
    transfer: impl FnMut(&str, &Path, Duration) -> Result<(), String>,
) -> Result<(), Error> {
    let base = source.url.replace("{revision}", &source.revision);
    let base = if base.ends_with('/') {
        base
    } else {
        format!("{base}/")
    };
    let mut transfer = transfer;
    for file in &source.files {
        let target = dir.join(&file.path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        let tmp = target.with_extension("part");
        let url = format!("{base}{}", file.path);
        let bytes = match download(&url, &tmp, policy, clock, &mut transfer) {
            Ok(bytes) => bytes,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }
        };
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

/// Transfer `url` to `tmp` and return its bytes, retrying a failed attempt
/// after `policy.delay` until one succeeds, `policy.attempts` are spent or the
/// next would start past `policy.budget`. The retries are this loop's, not
/// curl's `--retry`: curl follows a `Retry-After` header in place of its own
/// delay, so the server would decide how long an outage is ridden out.
fn download(
    url: &str,
    tmp: &Path,
    policy: &RetryPolicy,
    clock: &impl Clock,
    transfer: &mut impl FnMut(&str, &Path, Duration) -> Result<(), String>,
) -> Result<Vec<u8>, Error> {
    let started = clock.now();
    let mut attempt = 1;
    loop {
        match transfer(url, tmp, policy.attempt_timeout) {
            Ok(()) => return fs::read(tmp).map_err(|e| io(tmp, e)),
            Err(why) => {
                let spent = clock.now().duration_since(started);
                if attempt >= policy.attempts || spent + policy.delay >= policy.budget {
                    return Err(Error::Download(format!(
                        "{url}: {why} (attempt {attempt} of {}, {} s in all)",
                        policy.attempts,
                        spent.as_secs()
                    )));
                }
                eprintln!(
                    "download: {url}: attempt {attempt} of {}: {why}; retrying in {} s",
                    policy.attempts,
                    policy.delay.as_secs()
                );
                clock.sleep(policy.delay);
                attempt += 1;
            }
        }
    }
}

/// One `curl` request, bounded by `timeout`; on failure, curl's one-line
/// reason, which carries its exit code and the HTTP status it was refused.
fn curl(url: &str, tmp: &Path, timeout: Duration) -> Result<(), String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--proto", "=https,file", "--max-time"])
        .arg(timeout.as_secs().to_string())
        .arg("-o")
        .arg(tmp)
        .arg(url)
        .output()
        .map_err(|e| format!("cannot start curl: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&out.stderr);
    let reason = reason.trim();
    if reason.is_empty() {
        Err(format!("curl {}", out.status))
    } else {
        Err(reason.to_string())
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{FilePin, SourceKind};
    use std::cell::Cell;

    /// A clock that moves only when a wait or a scripted transfer advances
    /// it, so host scheduling has no part in what the retry loop decides.
    struct FakeClock {
        start: Instant,
        elapsed: Cell<Duration>,
    }

    impl FakeClock {
        fn new() -> FakeClock {
            FakeClock {
                start: Instant::now(),
                elapsed: Cell::new(Duration::ZERO),
            }
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            self.start + self.elapsed.get()
        }

        fn sleep(&self, duration: Duration) {
            self.elapsed.set(self.elapsed.get() + duration);
        }
    }

    /// The shipped policy, with its waits and bounds scaled to milliseconds,
    /// for the test that runs real `curl` on the system clock.
    const FAST: RetryPolicy = RetryPolicy {
        delay: Duration::from_millis(5),
        attempt_timeout: Duration::from_millis(20),
        budget: Duration::from_millis(100),
        ..RetryPolicy::STANDARD
    };

    const REFUSED: &str = "curl: (22) The requested URL returned error: 503";

    fn temp_dir(tag: &str) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "capsaicin-corpus-fetch-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A `files` source of one file, `LICENSE`, pinned to `body`.
    fn source(url: &str, body: &[u8]) -> Source {
        Source {
            id: "files".into(),
            kind: SourceKind::Files,
            url: url.into(),
            revision: "b".repeat(40),
            licence: "MIT".into(),
            sparse: Vec::new(),
            tree_sha256: None,
            fixup: Vec::new(),
            files: vec![FilePin {
                path: "LICENSE".into(),
                sha256: digest::sha256_bytes(body),
            }],
        }
    }

    fn url_of(src: &Source) -> String {
        let base = src.url.replace("{revision}", &src.revision);
        format!("{}/LICENSE", base.trim_end_matches('/'))
    }

    /// Every entry under `dir`, relative to it.
    fn entries(dir: &Path) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .map(|p| p.strip_prefix(dir).unwrap().to_path_buf())
            .collect();
        found.sort();
        found
    }

    #[test]
    fn a_download_rides_out_503s_through_the_backoff_and_recovers() {
        // The shipped policy waits through 12 delays of 5 s before its last
        // attempt, and its budget lets every quick refusal have one.
        let shipped = RetryPolicy::STANDARD;
        assert!(shipped.delay * (shipped.attempts - 1) >= Duration::from_secs(30));
        assert!(shipped.delay * (shipped.attempts - 1) < shipped.budget);

        let dir = temp_dir("recovers");
        let body = b"LICENSE\n";
        let src = source("https://example.invalid/pdk/{revision}/", body);
        let attempts = Cell::new(0u32);
        let bound = Cell::new(None);
        let clock = FakeClock::new();
        fetch_files_with(&dir, &src, &shipped, &clock, |_, tmp, timeout| {
            attempts.set(attempts.get() + 1);
            bound.set(Some(timeout));
            if attempts.get() <= 7 {
                return Err(REFUSED.into());
            }
            fs::write(tmp, body).unwrap();
            Ok(())
        })
        .unwrap();
        assert_eq!(attempts.get(), 8);
        assert_eq!(bound.get(), Some(shipped.attempt_timeout));
        assert_eq!(
            clock.elapsed.get(),
            shipped.delay * 7,
            "the waits were slept"
        );
        assert_eq!(fs::read(dir.join("LICENSE")).unwrap(), body);
        assert_eq!(entries(&dir), vec![PathBuf::from("LICENSE")]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_download_that_never_recovers_fails_on_the_last_attempt_naming_the_url() {
        let dir = temp_dir("exhausted");
        let src = source("https://example.invalid/pdk/{revision}/", b"LICENSE\n");
        let attempts = Cell::new(0u32);
        let shipped = RetryPolicy::STANDARD;
        let clock = FakeClock::new();
        let err = fetch_files_with(&dir, &src, &shipped, &clock, |_, _, _| {
            attempts.set(attempts.get() + 1);
            Err(REFUSED.to_string())
        })
        .unwrap_err();
        assert_eq!(attempts.get(), shipped.attempts);
        assert_eq!(clock.elapsed.get(), shipped.delay * (shipped.attempts - 1));
        let msg = err.to_string();
        assert!(msg.contains(&url_of(&src)), "{msg}");
        assert!(
            msg.contains("503") && msg.contains("attempt 13 of 13"),
            "{msg}"
        );
        assert!(entries(&dir).is_empty(), "no .part and no file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stalled_transfer_ends_at_the_budget_before_the_attempts_run_out() {
        let dir = temp_dir("stalled");
        let src = source("https://example.invalid/pdk/{revision}/", b"LICENSE\n");
        let shipped = RetryPolicy::STANDARD;
        let attempts = Cell::new(0u32);
        let clock = FakeClock::new();
        let err = fetch_files_with(&dir, &src, &shipped, &clock, |_, tmp, timeout| {
            attempts.set(attempts.get() + 1);
            // The attempt uses its whole bound and leaves a partial file, as
            // curl does when `--max-time` ends a transfer that stopped.
            clock.sleep(timeout);
            fs::write(tmp, "L").unwrap();
            Err(format!(
                "curl: (28) Operation timed out after {} milliseconds with 1 bytes received",
                timeout.as_millis()
            ))
        })
        .unwrap_err();
        // Three 60 s attempts and two 5 s waits.
        assert_eq!(attempts.get(), 3);
        assert_eq!(clock.elapsed.get(), Duration::from_secs(190));
        let msg = err.to_string();
        assert!(
            msg.contains(&url_of(&src)) && msg.contains("timed out"),
            "{msg}"
        );
        assert!(entries(&dir).is_empty(), "no .part and no file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_retry_starts_only_while_the_next_wait_ends_inside_the_budget() {
        let shipped = RetryPolicy::STANDARD;
        // The longest a first attempt can take and leave the sum of it and
        // the wait at the budget.
        let edge = shipped.budget - shipped.delay;
        let tick = Duration::from_nanos(1);
        for (first, expected) in [(edge - tick, 2), (edge, 1), (edge + tick, 1)] {
            let dir = temp_dir("budget");
            let src = source("https://example.invalid/pdk/{revision}/", b"LICENSE\n");
            let attempts = Cell::new(0u32);
            let clock = FakeClock::new();
            fetch_files_with(&dir, &src, &shipped, &clock, |_, _, _| {
                attempts.set(attempts.get() + 1);
                // A second attempt, when there is one, leaves no room for a
                // third.
                clock.sleep(first);
                Err(REFUSED.to_string())
            })
            .unwrap_err();
            assert_eq!(attempts.get(), expected, "first attempt took {first:?}");
            fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn plain_http_is_refused_by_the_shipped_protocol_list() {
        // Real curl, so the budget leaves room for three process starts.
        let policy = RetryPolicy {
            attempts: 3,
            budget: Duration::from_secs(60),
            ..FAST
        };
        let dir = temp_dir("http");
        let src = source("http://127.0.0.1:9/pdk/{revision}/", b"LICENSE\n");
        let attempts = Cell::new(0u32);
        let err = fetch_files_with(&dir, &src, &policy, &SystemClock, |url, tmp, timeout| {
            attempts.set(attempts.get() + 1);
            curl(url, tmp, timeout)
        })
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains(&url_of(&src)), "{msg}");
        assert!(
            msg.contains("curl: (1)") && msg.contains("attempt 3 of 3"),
            "{msg}"
        );
        assert_eq!(attempts.get(), 3);
        assert!(entries(&dir).is_empty(), "no .part and no file");
        fs::remove_dir_all(&dir).unwrap();
    }
}
