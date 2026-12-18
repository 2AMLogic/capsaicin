use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use std::time::Duration;

use capsaicin_corpus::fetch;
use capsaicin_corpus::manifest::{
    Deck, FilePin, Manifest, Pdk, Policy, Schema, Source, SourceKind,
};
use capsaicin_corpus::run::{self, Oracle, Report, Selection, Status};

fn temp_dir(tag: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let base = std::env::temp_dir();
    for _ in 0..100 {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = base.join(format!(
            "capsaicin-corpus-run-{tag}-{}-{n}",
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

/// Writing a script while another thread forks leaves the fork's child holding
/// the write descriptor until it execs, and `exec` of a file open for writing
/// fails with `ETXTBSY` ("Text file busy"). Tests run on parallel threads, so
/// `fake_oracle` writes under the write side of this lock and every test that
/// spawns an oracle holds the read side, which keeps the two from overlapping.
static SCRIPT_WRITE: RwLock<()> = RwLock::new(());

fn spawning() -> RwLockReadGuard<'static, ()> {
    SCRIPT_WRITE.read().unwrap_or_else(PoisonError::into_inner)
}

/// A stand-in for ngspice: honours `--version`, `-r FILE` and `-o FILE`, records
/// its arguments, the run directory and the injected environment, and exits
/// with `$FAKE_EXIT` (0).
fn fake_oracle(body: &str) -> Oracle {
    let dir = temp_dir("oracle");
    let path = dir.join("ngspice");
    let script = format!(
        "#!/bin/sh\n\
    if [ \"$1\" = --version ]; then echo '** ngspice-47 : fixture'; exit 0; fi\n\
    printf '%s\\n' \"$@\" > args.txt\n\
    raw=; log=\n\
    while [ $# -gt 0 ]; do\n\
    case \"$1\" in -r) shift; raw=$1;; -o) shift; log=$1;; esac\n\
    shift\n\
    done\n\
    printenv CAPSAICIN_PDK_FIX > pdk_env.txt\n\
    ls -a > entries.txt\n\
    {body}\n\
    exit \"${{FAKE_EXIT:-0}}\"\n"
    );
    {
        let _writing = SCRIPT_WRITE.write().unwrap_or_else(PoisonError::into_inner);
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    Oracle {
        path,
        kind: "flag".into(),
        version: None,
    }
}

fn fixture() -> (Manifest, PathBuf, PathBuf) {
    let upstream = temp_dir("upstream");
    fs::create_dir_all(&upstream).unwrap();
    fs::write(upstream.join("lib.spice"), ".lib tt\n").unwrap();
    let home = temp_dir("home");
    let corpus = temp_dir("corpus");
    fs::create_dir_all(corpus.join("decks")).unwrap();
    fs::write(
        corpus.join("decks/one.spice"),
        "V1 a 0 1\nR1 a 0 1\n.op\n.end\n",
    )
    .unwrap();
    fs::write(
        corpus.join("decks/slow.spice"),
        "V1 a 0 1\nR1 a 0 1\n.op\n.end\n",
    )
    .unwrap();
    let m = Manifest {
        schema: Schema { version: 1 },
        policy: Policy {
            min_decks: 0,
            min_pdks: 0,
            min_ci_decks: 0,
        },
        size_class: Vec::new(),
        pdk: vec![Pdk {
            id: "fix".into(),
            title: "fixture".into(),
            licence: "MIT".into(),
            source: Some("fix".into()),
            root: String::new(),
            library: Some("lib.spice".into()),
            corner: None,
            env: Some("CAPSAICIN_PDK_FIX".into()),
        }],
        source: vec![Source {
            id: "fix".into(),
            kind: SourceKind::Files,
            url: format!("file://{}/", upstream.display()),
            revision: "d".repeat(40),
            licence: "MIT".into(),
            sparse: Vec::new(),
            tree_sha256: None,
            fixup: Vec::new(),
            files: vec![FilePin {
                path: "lib.spice".into(),
                sha256: capsaicin_corpus::digest::sha256_bytes(b".lib tt\n"),
            }],
        }],
        deck: vec![
            Deck {
                id: "one".into(),
                title: "one".into(),
                pdk: "fix".into(),
                path: "decks/one.spice".into(),
                licence: "MIT".into(),
                sha256: capsaicin_corpus::digest::sha256_bytes(b"V1 a 0 1\nR1 a 0 1\n.op\n.end\n"),
                source: None,
                analyses: vec!["op".into()],
                devices: 2,
                nodes: 1,
                runtime: "short".into(),
                ci: true,
                verified: true,
                timeout_s: 60,
                description: String::new(),
            },
            Deck {
                id: "slow".into(),
                title: "slow".into(),
                pdk: "fix".into(),
                path: "decks/slow.spice".into(),
                licence: "MIT".into(),
                sha256: capsaicin_corpus::digest::sha256_bytes(b"V1 a 0 1\nR1 a 0 1\n.op\n.end\n"),
                source: None,
                analyses: vec!["op".into()],
                devices: 2,
                nodes: 1,
                runtime: "short".into(),
                ci: false,
                verified: true,
                timeout_s: 1,
                description: String::new(),
            },
        ],
    };
    fetch::materialize(&home, &m.source[0], false).unwrap();
    (m, corpus, home)
}

fn run_with(oracle: Oracle, m: &Manifest, corpus: &Path, home: &Path, sel: Selection) -> Report {
    let _spawning = spawning();
    let mut oracle = oracle;
    oracle.version = run::oracle_version(&oracle.path);
    run::run_all(&oracle, m, corpus, home, &sel).unwrap()
}

#[test]
fn a_zero_exit_with_a_raw_file_passes_and_the_report_is_json() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo raw > \"$raw\"; echo log > \"$log\"");
    let report = run_with(oracle, &m, &corpus, &home, Selection::Verified);
    assert_eq!(report.decks.len(), 2);
    assert_eq!(report.decks[0].status, Status::Pass);
    assert_eq!(report.decks[0].raw_bytes, 4);
    assert!(report.decks[0].wall_s >= 0.0);
    assert!(report.failed().is_empty());
    let json = serde_json::to_string(&report).unwrap();
    assert!(json.contains("\"status\":\"pass\""));
    assert!(json.contains("\"version\":\"47\""));
}

#[test]
fn a_nonzero_exit_fails_the_deck_and_the_report() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo raw > \"$raw\"; echo 'Error: boom' > \"$log\"; exit 1");
    let report = run_with(oracle, &m, &corpus, &home, Selection::Verified);
    for d in &report.decks {
        assert_eq!(d.status, Status::Fail);
        assert_eq!(d.exit_code, Some(1));
        assert!(d.log_tail.contains("Error: boom"), "{}", d.log_tail);
    }
    assert_eq!(report.failed().len(), 2);
    assert!(!report.ok());
}

#[test]
fn a_hung_oracle_is_killed_at_the_deck_timeout() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("exec sleep 30");
    let started = std::time::Instant::now();
    let report = run_with(
        oracle,
        &m,
        &corpus,
        &home,
        Selection::Ids(vec!["slow".into()]),
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(report.decks.len(), 1);
    assert_eq!(report.decks[0].status, Status::Timeout);
    assert!(!report.ok());
}

#[test]
fn the_runner_injects_the_pdk_directory_and_skips_every_spiceinit() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo raw > \"$raw\"");
    let report = run_with(
        oracle,
        &m,
        &corpus,
        &home,
        Selection::Ids(vec!["one".into()]),
    );
    let dir = Path::new(&report.decks[0].run_dir);
    assert_eq!(
        fs::read_to_string(dir.join("pdk_env.txt")).unwrap(),
        format!("{}\n", fetch::source_dir(&home, &m.source[0]).display())
    );
    let args = fs::read_to_string(dir.join("args.txt")).unwrap();
    let args: Vec<&str> = args.lines().collect();
    assert_eq!(&args[..3], ["-n", "-b", "-r"], "{args:?}");
    assert!(
        args.last().is_some_and(|a| a.ends_with("decks/one.spice")),
        "{args:?}"
    );
    let entries = fs::read_to_string(dir.join("entries.txt")).unwrap();
    assert!(!entries.lines().any(|l| l == ".spiceinit"), "{entries}");
}

#[test]
fn selection_filters_decks() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo raw > \"$raw\"");
    let only = run_with(
        oracle.clone(),
        &m,
        &corpus,
        &home,
        Selection::Ids(vec!["slow".into()]),
    );
    assert_eq!(only.decks.len(), 1);
    assert_eq!(only.decks[0].id, "slow");
    let ci = run_with(oracle.clone(), &m, &corpus, &home, Selection::Ci);
    assert_eq!(ci.decks.len(), 1);
    assert_eq!(ci.decks[0].id, "one");
    let verified = run_with(oracle, &m, &corpus, &home, Selection::Verified);
    assert_eq!(verified.decks.len(), 2);
}

#[test]
fn an_unknown_deck_in_the_selection_is_an_error() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo raw > \"$raw\"");
    let _spawning = spawning();
    let mut oracle = oracle;
    oracle.version = run::oracle_version(&oracle.path);
    let err = run::run_all(
        &oracle,
        &m,
        &corpus,
        &home,
        &Selection::Ids(vec!["nope".into()]),
    )
    .unwrap_err();
    assert!(err.to_string().contains("nope"), "{err}");
}

#[test]
fn oracle_version_is_read_from_the_version_banner() {
    let oracle = fake_oracle("");
    let _spawning = spawning();
    assert_eq!(run::oracle_version(&oracle.path).as_deref(), Some("47"));
}

#[test]
fn the_workspace_oracle_is_preferred_over_the_path() {
    let ws = temp_dir("ws");
    let pinned = ws.join("tools/oracle");
    fs::create_dir_all(&pinned).unwrap();
    fs::write(pinned.join("ngspice"), "#!/bin/sh\necho pinned\n").unwrap();
    fs::set_permissions(pinned.join("ngspice"), fs::Permissions::from_mode(0o755)).unwrap();
    let got = run::resolve_oracle(None, &ws, false).unwrap();
    assert_eq!(got.path, pinned.join("ngspice"));
    assert_eq!(got.kind, "workspace");
    assert!(got.pinned_at(&ws));
    let flagged = PathBuf::from("/custom/ngspice");
    let got = run::resolve_oracle(Some(&flagged), &ws, false).unwrap();
    assert_eq!(got.path, flagged);
    assert_eq!(got.kind, "flag");
    assert!(!got.pinned_at(&ws));
}

#[test]
fn a_relative_oracle_path_is_made_absolute() {
    let got = run::Oracle::new(Path::new("tools/oracle/ngspice"), "flag");
    assert!(got.path.is_absolute(), "{}", got.path.display());
    assert!(got.path.ends_with("tools/oracle/ngspice"));
    assert!(!got.pinned_at(Path::new("/nowhere")));
}

#[test]
fn selection_narrows_to_a_pdk_and_honours_only_and_ci() {
    let (mut m, corpus, home) = fixture();
    let mut other = m.deck[0].clone();
    other.id = "other-1".into();
    other.pdk = "other".into();
    m.deck.push(other);
    let mut unverified = m.deck[0].clone();
    unverified.id = "fix-unverified".into();
    unverified.verified = false;
    unverified.ci = false;
    m.deck.push(unverified);
    let none: Vec<String> = Vec::new();
    assert_eq!(run::selection(&m, None, &none, false), Selection::Verified);
    assert_eq!(run::selection(&m, None, &none, true), Selection::Ci);
    assert_eq!(
        run::selection(&m, Some("fix"), &none, false),
        Selection::Ids(vec!["one".into(), "slow".into()])
    );
    assert_eq!(
        run::selection(&m, Some("other"), &none, false),
        Selection::Ids(vec!["other-1".into()])
    );
    assert_eq!(
        run::selection(&m, Some("fix"), &none, true),
        Selection::Ids(vec!["one".into()])
    );
    assert_eq!(
        run::selection(&m, Some("fix"), &["slow".to_string()], true),
        Selection::Ids(vec![])
    );
    let oracle = fake_oracle("echo raw > \"$raw\"");
    let report = run_with(
        oracle,
        &m,
        &corpus,
        &home,
        run::selection(&m, Some("other"), &none, false),
    );
    assert_eq!(report.decks.len(), 1);
    assert_eq!(report.decks[0].id, "other-1");
}

#[test]
fn the_listing_run_skips_every_spiceinit_too() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("printf 'fixture listing\\n'");
    let dir = temp_dir("listing-run");
    let env = run::pdk_env(&m, &home);
    let deck = corpus.join("decks/one.spice");
    let _spawning = spawning();
    let text = run::expanded_listing(&oracle, &deck, &dir, &env).unwrap();
    assert_eq!(text, "fixture listing\n");
    let args: Vec<String> = fs::read_to_string(dir.join("args.txt"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(&args[..2], ["-n", "-b"], "{args:?}");
    assert!(args[2].ends_with("listing.spice"), "{args:?}");
}

#[test]
fn a_failing_listing_run_is_an_error_not_a_partial_count() {
    let (m, corpus, home) = fixture();
    let oracle = fake_oracle("echo 'Error: boom' > \"$log\"; exit 3");
    let dir = temp_dir("listing-fail");
    let env = run::pdk_env(&m, &home);
    let deck = corpus.join("decks/one.spice");
    let _spawning = spawning();
    let err = match run::expanded_listing(&oracle, &deck, &dir, &env) {
        Err(e) => e,
        Ok(t) => panic!("a failing oracle produced a listing: {t:?}"),
    };
    let text = err.to_string();
    assert!(text.contains("exited 3"), "{text}");
}

#[test]
fn the_cli_reports_a_missing_deck_file_for_size() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let corpus = temp_dir("corpus-missing");
    fs::write(
        corpus.join("manifest.toml"),
        r#"
[schema]
version = 1

[policy]
min_decks = 1
min_pdks = 1
min_ci_decks = 0

[[pdk]]
id = "generic"
title = "No PDK"
licence = "MIT"

[[deck]]
id = "gone"
title = "gone"
pdk = "generic"
path = "decks/gone.spice"
licence = "MIT"
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
analyses = ["op"]
devices = 2
nodes = 1
runtime = "short"
"#,
    )
    .unwrap();
    let home = temp_dir("home-missing");
    let out = std::process::Command::new(bin)
        .args(["size", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .args(["--ngspice", "/nonexistent/ngspice"])
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    let path = corpus.join("decks/gone.spice");
    assert!(
        err.contains(&format!("deck gone: {} does not exist", path.display())),
        "{err}"
    );
    assert!(err.contains("capsaicin-corpus fetch"), "{err}");
    assert!(!home.join("run/gone").exists(), "{err}");
}
