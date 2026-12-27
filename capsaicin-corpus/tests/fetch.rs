use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use capsaicin_corpus::digest;
use capsaicin_corpus::fetch;
use capsaicin_corpus::manifest::{FilePin, Fixup, Source, SourceKind};

fn temp_dir(tag: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let base = std::env::temp_dir();
    for _ in 0..100 {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = base.join(format!(
            "capsaicin-corpus-test-{tag}-{}-{n}",
            std::process::id()
        ));
        match fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("cannot create {}: {e}", dir.display()),
        }
    }
    panic!("cannot create a fresh temp directory for {tag:?}");
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A tiny stand-in for a PDK repository: `models/lib.spice`, one cell, and a
/// file outside the sparse set that must not be materialized.
fn git_fixture() -> (PathBuf, String, PathBuf) {
    let repo = temp_dir("repo");
    fs::create_dir_all(repo.join("models")).unwrap();
    fs::create_dir_all(repo.join("cells/nfet")).unwrap();
    fs::write(repo.join("models/lib.spice"), ".lib tt\n").unwrap();
    fs::write(repo.join("models/nofix.spice"), "include \"x.pm3\"\n").unwrap();
    fs::write(repo.join("cells/nfet/nfet.spice"), ".subckt nfet d g s b\n").unwrap();
    fs::write(repo.join("layout.gds"), b"\x00gds").unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    (repo, sha, temp_dir("home"))
}

fn git_source(repo: &Path, sha: &str) -> Source {
    Source {
        id: "fixture".into(),
        kind: SourceKind::Git,
        url: format!("file://{}", repo.display()),
        revision: sha.into(),
        licence: "MIT".into(),
        sparse: vec!["/models/".into(), "/cells/*/*.spice".into()],
        tree_sha256: None,
        fixup: Vec::new(),
        files: Vec::new(),
    }
}

#[test]
fn git_source_materializes_only_the_sparse_set_at_the_pinned_revision() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    let got = fetch::materialize(&home, &src, false).unwrap();
    let dir = fetch::source_dir(&home, &src);
    assert!(dir.join("models/lib.spice").is_file());
    assert!(dir.join("cells/nfet/nfet.spice").is_file());
    assert!(!dir.join("layout.gds").exists(), "outside the sparse set");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), sha);
    assert_eq!(got.dir, dir);
    assert!(digest::is_hex64(&got.tree_sha256));
    src.tree_sha256 = Some(got.tree_sha256.clone());
    fetch::verify(&home, &src).unwrap();
}

#[test]
fn a_wrong_revision_is_a_fetch_error() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    src.revision = "0".repeat(40);
    assert!(fetch::materialize(&home, &src, false).is_err());
}

#[test]
fn fixups_are_counted_and_pinned_by_the_tree_digest() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    src.fixup.push(Fixup {
        path: "models/nofix.spice".into(),
        find: "include \"x.pm3\"".into(),
        replace: ".include \"../x.pm3.spice\"".into(),
        count: 1,
        reason: "upstream line lacks its leading dot".into(),
    });
    let got = fetch::materialize(&home, &src, false).unwrap();
    let text =
        fs::read_to_string(fetch::source_dir(&home, &src).join("models/nofix.spice")).unwrap();
    assert_eq!(text, ".include \"../x.pm3.spice\"\n");
    src.tree_sha256 = Some(got.tree_sha256);
    fetch::verify(&home, &src).unwrap();
}

#[test]
fn a_fixup_that_does_not_match_is_an_error() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    src.fixup.push(Fixup {
        path: "models/nofix.spice".into(),
        find: "include \"absent.pm3\"".into(),
        replace: String::new(),
        count: 1,
        reason: String::new(),
    });
    let err = fetch::materialize(&home, &src, false).unwrap_err();
    assert!(err.to_string().contains("absent.pm3"), "{err}");
}

#[test]
fn a_tampered_tree_fails_verification() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    let got = fetch::materialize(&home, &src, false).unwrap();
    src.tree_sha256 = Some(got.tree_sha256);
    fetch::verify(&home, &src).unwrap();
    fs::write(
        fetch::source_dir(&home, &src).join("models/lib.spice"),
        ".lib ff\n",
    )
    .unwrap();
    assert!(fetch::verify(&home, &src).is_err());
}

#[test]
fn an_unpinned_source_is_reported() {
    let (repo, sha, home) = git_fixture();
    let src = git_source(&repo, &sha);
    fetch::materialize(&home, &src, false).unwrap();
    let err = fetch::verify(&home, &src).unwrap_err();
    assert!(err.to_string().contains("tree_sha256"), "{err}");
}

#[test]
fn a_stale_tree_is_refetched_rather_than_trusted() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    let got = fetch::materialize(&home, &src, false).unwrap();
    src.tree_sha256 = Some(got.tree_sha256);
    let dir = fetch::source_dir(&home, &src);
    fs::write(dir.join("models/lib.spice"), "tampered\n").unwrap();
    let again = fetch::materialize(&home, &src, false).unwrap();
    assert!(again.changed);
    fetch::verify(&home, &src).unwrap();
}

#[test]
fn offline_mode_never_refetches() {
    let (repo, sha, home) = git_fixture();
    let mut src = git_source(&repo, &sha);
    let got = fetch::materialize(&home, &src, false).unwrap();
    src.tree_sha256 = Some(got.tree_sha256);
    let dir = fetch::source_dir(&home, &src);
    fs::write(dir.join("models/lib.spice"), "tampered\n").unwrap();
    assert!(fetch::materialize(&home, &src, true).is_err());
    assert!(fetch::materialize(&home, &src, false).is_ok());
}

#[test]
fn files_source_downloads_each_file_and_checks_its_digest() {
    let upstream = temp_dir("upstream");
    fs::create_dir_all(upstream.join("models")).unwrap();
    fs::write(upstream.join("models/a.spice"), "a\n").unwrap();
    fs::write(upstream.join("models/b.spice"), "b\n").unwrap();
    let home = temp_dir("home");
    let mut src = Source {
        id: "files".into(),
        kind: SourceKind::Files,
        url: format!("file://{}/", upstream.display()),
        revision: "b".repeat(40),
        licence: "MIT".into(),
        sparse: Vec::new(),
        tree_sha256: None,
        fixup: Vec::new(),
        files: vec![
            FilePin {
                path: "models/a.spice".into(),
                sha256: digest::sha256_bytes(b"a\n"),
            },
            FilePin {
                path: "models/b.spice".into(),
                sha256: digest::sha256_bytes(b"b\n"),
            },
        ],
    };
    let got = fetch::materialize(&home, &src, false).unwrap();
    let dir = fetch::source_dir(&home, &src);
    assert_eq!(
        fs::read_to_string(dir.join("models/a.spice")).unwrap(),
        "a\n"
    );
    assert_eq!(
        fs::read_to_string(dir.join("models/b.spice")).unwrap(),
        "b\n"
    );
    src.tree_sha256 = Some(got.tree_sha256);
    fetch::verify(&home, &src).unwrap();
}

#[test]
fn files_source_rejects_a_digest_mismatch() {
    let upstream = temp_dir("upstream");
    fs::create_dir_all(&upstream).unwrap();
    fs::write(upstream.join("a.spice"), "a\n").unwrap();
    let home = temp_dir("home");
    let src = Source {
        id: "files".into(),
        kind: SourceKind::Files,
        url: format!("file://{}/", upstream.display()),
        revision: "b".repeat(40),
        licence: "MIT".into(),
        sparse: Vec::new(),
        tree_sha256: None,
        fixup: Vec::new(),
        files: vec![FilePin {
            path: "a.spice".into(),
            sha256: digest::sha256_bytes(b"something else\n"),
        }],
    };
    let err = fetch::materialize(&home, &src, false).unwrap_err();
    assert!(err.to_string().contains("a.spice"), "{err}");
    let dir = fetch::source_dir(&home, &src);
    assert!(!dir.join("a.spice").exists());
    assert!(
        !dir.join("a.spice.part").exists(),
        "no partial file survives"
    );
}

#[test]
fn files_url_may_carry_the_revision() {
    let upstream = temp_dir("upstream");
    let rev = "c".repeat(40);
    fs::create_dir_all(upstream.join(&rev)).unwrap();
    fs::write(upstream.join(&rev).join("a.spice"), "a\n").unwrap();
    let home = temp_dir("home");
    let src = Source {
        id: "files".into(),
        kind: SourceKind::Files,
        url: format!("file://{}/{{revision}}/", upstream.display()),
        revision: rev.clone(),
        licence: "MIT".into(),
        sparse: Vec::new(),
        tree_sha256: None,
        fixup: Vec::new(),
        files: vec![FilePin {
            path: "a.spice".into(),
            sha256: digest::sha256_bytes(b"a\n"),
        }],
    };
    fetch::materialize(&home, &src, false).unwrap();
}

#[test]
fn tree_digest_ignores_git_metadata_and_depends_on_content_and_paths() {
    let a = temp_dir("tree-a");
    fs::create_dir_all(a.join(".git")).unwrap();
    fs::create_dir_all(a.join("sub")).unwrap();
    fs::write(a.join(".git/HEAD"), "ref: refs/heads/main").unwrap();
    fs::write(a.join("sub/x"), "x").unwrap();
    fs::write(a.join("top"), "t").unwrap();
    let d1 = digest::tree_digest(&a).unwrap();
    fs::write(a.join(".git/HEAD"), "something else").unwrap();
    assert_eq!(digest::tree_digest(&a).unwrap(), d1);
    fs::write(a.join("sub/x"), "y").unwrap();
    let d2 = digest::tree_digest(&a).unwrap();
    assert_ne!(d2, d1);
    fs::rename(a.join("sub/x"), a.join("sub/z")).unwrap();
    assert_ne!(digest::tree_digest(&a).unwrap(), d2);
}

#[cfg(unix)]
#[test]
fn a_dangling_symlink_contributes_its_target_not_its_content() {
    let a = temp_dir("tree-link");
    fs::create_dir_all(&a).unwrap();
    fs::write(a.join("x"), "x").unwrap();
    std::os::unix::fs::symlink("../elsewhere/install.py", a.join("install.py")).unwrap();
    let d1 = digest::tree_digest(&a).unwrap();
    std::fs::remove_file(a.join("install.py")).unwrap();
    std::os::unix::fs::symlink("../elsewhere/other.py", a.join("install.py")).unwrap();
    let d2 = digest::tree_digest(&a).unwrap();
    assert_ne!(d1, d2);
    assert!(digest::is_hex64(&d1));
}
