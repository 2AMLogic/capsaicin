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
/// executable fixture writes take the write lock and every child process spawn
/// takes the read lock, including commands that do not run an oracle.
static SCRIPT_WRITE: RwLock<()> = RwLock::new(());

fn spawning() -> RwLockReadGuard<'static, ()> {
    SCRIPT_WRITE.read().unwrap_or_else(PoisonError::into_inner)
}

/// A stand-in for ngspice: honours `--version`, `-r FILE` and `-o FILE`, names
/// the deck `$deck`, records its arguments, the run directory and the injected
/// environment, and exits with `$FAKE_EXIT` (0).
fn fake_oracle(body: &str) -> Oracle {
    let dir = temp_dir("oracle");
    let path = dir.join("ngspice");
    let script = format!(
        "#!/bin/sh\n\
    if [ \"$1\" = --version ]; then echo '** ngspice-47 : fixture'; exit 0; fi\n\
    printf '%s\\n' \"$@\" > args.txt\n\
    raw=; log=; deck=\n\
    while [ $# -gt 0 ]; do\n\
    case \"$1\" in -r) shift; raw=$1;; -o) shift; log=$1;; -*) ;; *) deck=$1;; esac\n\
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

/// A stand-in for the repository's wrapper `tools/oracle/ngspice`, answering
/// `--version` as the pin does: the release it declares, its pin, its
/// configure options and the binary providing it. A deck's arguments go to
/// that binary, as the wrapper passes them on.
fn fake_wrapper(binary: &Path, release: &str) -> PathBuf {
    let dir = temp_dir("wrapper");
    let path = dir.join("ngspice");
    let script = format!(
        "#!/bin/sh\n\
    if [ \"$1\" = --version ]; then\n\
    echo \"ngspice {release}\"\n\
    echo \"pin https://example.invalid/pin\"\n\
    echo \"source https://example.invalid/ngspice.tar.gz sha256=abc\"\n\
    echo \"configure --disable-openmp\"\n\
    echo \"binary {}\"\n\
    exit 0\n\
    fi\n\
    exec \"{}\" \"$@\"\n",
        binary.display(),
        binary.display()
    );
    {
        let _writing = SCRIPT_WRITE.write().unwrap_or_else(PoisonError::into_inner);
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// A stand-in launcher that notes each `--version` call in `asked`, answering
/// the first with `** ngspice-47 : fixture` and the rest with
/// `** ngspice-48 : fixture`: a report shows which answer was read, and the
/// note how many times the launcher was asked. A deck's arguments go to
/// `binary`.
fn counting_launcher(binary: &Path, asked: &Path) -> PathBuf {
    let path = temp_dir("launcher").join("ngspice");
    let script = format!(
        "#!/bin/sh\n\
     if [ \"$1\" = --version ]; then\n\
     if [ -f \"{}\" ]; then echo '** ngspice-48 : fixture'; else echo '** ngspice-47 : fixture'; fi\n\
     echo call >> \"{}\"\n\
     exit 0\n\
     fi\n\
     exec \"{}\" \"$@\"\n",
        asked.display(),
        asked.display(),
        binary.display()
    );
    {
        let _writing = SCRIPT_WRITE.write().unwrap_or_else(PoisonError::into_inner);
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// How many times a [`counting_launcher`] was asked for its version.
fn version_calls(asked: &Path) -> usize {
    fs::read_to_string(asked)
        .map(|notes| notes.lines().count())
        .unwrap_or(0)
}

/// A corpus on disk for the CLI: a manifest with one verified deck.
fn corpus_on_disk() -> (PathBuf, PathBuf) {
    let corpus = temp_dir("corpus-cli");
    fs::create_dir_all(corpus.join("decks")).unwrap();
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
id = "one"
title = "one"
pdk = "generic"
path = "decks/one.spice"
licence = "MIT"
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
analyses = ["op"]
devices = 2
nodes = 1
runtime = "short"
verified = true
"#,
    )
    .unwrap();
    fs::write(
        corpus.join("decks/one.spice"),
        "V1 a 0 1\nR1 a 0 1\n.op\n.end\n",
    )
    .unwrap();
    (corpus, temp_dir("home-cli"))
}

/// What a fixture under the temp directory is called from there: a relative
/// path, as a caller gives one from the directory the CLI is invoked in.
fn from_temp(dir: &Path) -> PathBuf {
    dir.strip_prefix(std::env::temp_dir())
        .expect("the fixture lies under the temp directory")
        .to_path_buf()
}

/// The CLI run from the temp directory over a corpus, with the manifest, the
/// home and the oracle named as given.
fn cli_from_temp(
    command: &str,
    manifest: &Path,
    home: &Path,
    oracle: &Path,
) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_capsaicin-corpus"))
        .arg(command)
        .arg("--manifest")
        .arg(manifest)
        .arg("--home")
        .arg(home)
        .arg("--ngspice")
        .arg(oracle)
        .current_dir(std::env::temp_dir())
        .output()
        .expect("the binary runs")
}

/// What the CLI wrote, standard output then standard error.
fn said(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A body for [`fake_oracle`] that opens the deck and creates the raw and the
/// log files where they are named, as ngspice does, and fails when one of
/// them is missing where the oracle runs.
const OPENS_EVERY_FILE: &str = "cat \"$deck\" > /dev/null || exit 1\n\
    echo raw > \"$raw\" || exit 1\n\
    echo log > \"$log\" || exit 1";

/// `run` exited 0 with the one deck passed, the oracle in `run_dir`, and a
/// nonempty `out.raw` and `ngspice.log` there.
fn assert_ran_in(out: &std::process::Output, run_dir: &Path) {
    let said = said(out);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(said.contains("1 passed, 0 failed, 0 timed out"), "{said}");
    assert!(
        run_dir.join("args.txt").is_file(),
        "the oracle did not run in {}: {said}",
        run_dir.display()
    );
    for name in ["out.raw", "ngspice.log"] {
        let file = run_dir.join(name);
        let bytes = fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        assert!(!bytes.is_empty(), "{} is empty", file.display());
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
    {
        let _spawning = spawning();
        fetch::materialize(&home, &m.source[0], false).unwrap();
    }
    (m, corpus, home)
}

fn run_with(oracle: Oracle, m: &Manifest, corpus: &Path, home: &Path, sel: Selection) -> Report {
    let _spawning = spawning();
    let mut oracle = oracle;
    oracle.identify().unwrap();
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
    oracle.identify().unwrap();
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
fn a_launcher_reports_the_release_of_its_banner() {
    let binary = fake_oracle("");
    let asked = temp_dir("asked").join("calls");
    let launcher = counting_launcher(&binary.path, &asked);
    let _spawning = spawning();
    let mut oracle = Oracle::new(&launcher, "flag");
    oracle.identify().unwrap();
    assert_eq!(oracle.version.as_deref(), Some("47"));
    assert_eq!(version_calls(&asked), 1, "the launcher's --version calls");
}

#[test]
fn a_wrapper_is_validated_against_the_binary_it_names_and_runs_a_deck() {
    let (m, corpus, home) = fixture();
    let binary = fake_oracle("echo raw > \"$raw\"");
    let wrapper = fake_wrapper(&binary.path, "47");
    let ws = temp_dir("ws");
    let _spawning = spawning();
    let oracle = run::resolve_oracle(Some(&wrapper), &ws, false).unwrap();
    assert_eq!(oracle.path, wrapper);
    assert_eq!(oracle.kind, "flag");
    assert!(!oracle.pinned_at(&ws));
    assert_eq!(oracle.version.as_deref(), Some("47"));
    let report = run::run_all(
        &oracle,
        &m,
        &corpus,
        &home,
        &Selection::Ids(vec!["one".into()]),
    )
    .unwrap();
    assert_eq!(report.decks[0].status, Status::Pass);
    let json = serde_json::to_string(&report).unwrap();
    assert!(json.contains("\"version\":\"47\""), "{json}");
    let args = fs::read_to_string(Path::new(&report.decks[0].run_dir).join("args.txt")).unwrap();
    assert!(args.starts_with("-n\n-b\n"), "{args}");
}

#[test]
fn a_wrapper_declaring_another_release_than_its_binary_is_refused() {
    let binary = fake_oracle("");
    let other = fake_wrapper(&binary.path, "46");
    let suffix = fake_wrapper(&binary.path, "7");
    let _spawning = spawning();
    for (wrapper, declared) in [(&other, "46"), (&suffix, "7")] {
        let err = run::resolve_oracle(Some(wrapper), Path::new("/nowhere"), false).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{} --version says ngspice {declared}, but its binary reports ngspice-47",
                wrapper.display()
            )
        );
    }
}

#[test]
fn the_cli_reports_the_release_of_the_binary_a_wrapper_names() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let (corpus, home) = corpus_on_disk();
    let binary = fake_oracle("echo raw > \"$raw\"");
    let wrapper = fake_wrapper(&binary.path, "47");
    let report = home.join("report.json");
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .arg("--ngspice")
        .arg(&wrapper)
        .arg("--json")
        .arg(&report)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(json["oracle"]["version"], "47");
    assert_eq!(json["oracle"]["path"], wrapper.display().to_string());
    assert_eq!(json["oracle"]["kind"], "flag");
    assert_eq!(json["oracle"]["pinned"], false);
    assert_eq!(json["decks"][0]["status"], "pass");
}

#[test]
fn the_cli_reports_the_release_of_a_plain_launcher() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let (corpus, home) = corpus_on_disk();
    let binary = fake_oracle("echo raw > \"$raw\"");
    let launcher = temp_dir("launcher").join("ngspice");
    {
        let _writing = SCRIPT_WRITE.write().unwrap_or_else(PoisonError::into_inner);
        fs::write(
            &launcher,
            format!(
                "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'ngspice 47'; exit 0; fi\nexec \"{}\" \"$@\"\n",
                binary.path.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let report = home.join("report.json");
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .arg("--ngspice")
        .arg(&launcher)
        .arg("--json")
        .arg(&report)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(json["oracle"]["version"], "47");
    assert_eq!(json["oracle"]["path"], launcher.display().to_string());
    assert_eq!(json["decks"][0]["status"], "pass");
}

#[test]
fn the_cli_asks_a_launcher_for_its_version_once_and_records_that_answer() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let (corpus, home) = corpus_on_disk();
    let binary = fake_oracle("echo raw > \"$raw\"");
    let asked = temp_dir("asked").join("calls");
    let launcher = counting_launcher(&binary.path, &asked);
    let report = home.join("report.json");
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .arg("--ngspice")
        .arg(&launcher)
        .arg("--json")
        .arg(&report)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(version_calls(&asked), 1, "the launcher's --version calls");
    assert_eq!(json["oracle"]["version"], "47");
    assert_eq!(json["oracle"]["path"], launcher.display().to_string());
    assert_eq!(json["decks"][0]["status"], "pass");
}

#[test]
fn the_cli_refuses_a_wrapper_whose_binary_reports_another_release_before_any_deck_runs() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let (corpus, home) = corpus_on_disk();
    let binary = fake_oracle("");
    let wrapper = fake_wrapper(&binary.path, "46");
    let report = home.join("report.json");
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .arg("--ngspice")
        .arg(&wrapper)
        .arg("--json")
        .arg(&report)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains(&format!(
            "{} --version says ngspice 46, but its binary reports ngspice-47",
            wrapper.display()
        )),
        "{err}"
    );
    assert!(!report.exists(), "a refused oracle wrote a report");
    assert!(
        !home.join("run").exists(),
        "a deck ran under a refused oracle"
    );
}

#[test]
fn the_cli_refuses_an_oracle_that_is_not_a_file_before_any_deck_runs() {
    let bin = env!("CARGO_BIN_EXE_capsaicin-corpus");
    let (corpus, home) = corpus_on_disk();
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .args(["--ngspice", "/nonexistent/ngspice"])
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("/nonexistent/ngspice is not a file"), "{err}");
    assert!(
        !home.join("run").exists(),
        "a deck ran without an oracle: {err}"
    );
}

#[test]
fn the_cli_exports_a_relative_home_from_a_directory_with_a_quote() {
    let cwd = temp_dir("3\" wafer");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/manifest.toml");
    let mut command = std::process::Command::new("sh");
    command
        .current_dir(cwd)
        .args([
            "-c",
            r#"
            exports=$("$1" env --manifest "$2" --home cache) || exit 1
            eval "$exports" && printf '%s' "$CAPSAICIN_PDK_SKY130"
        "#,
            "sh",
        ])
        .arg(env!("CARGO_BIN_EXE_capsaicin-corpus"))
        .arg(manifest);
    let out = {
        let _spawning = spawning();
        command.output().unwrap()
    };
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(out.stdout, b"cache/source/sky130_fd_pr");
}

#[cfg(target_os = "linux")]
#[test]
fn the_cli_reports_a_removed_invocation_directory_before_running_the_oracle() {
    let (corpus, home) = corpus_on_disk();
    let cwd = home.join("removed");
    fs::create_dir(&cwd).unwrap();
    let oracle = fake_oracle(OPENS_EVERY_FILE);
    let _spawning = spawning();
    let out = std::process::Command::new("sh")
        .current_dir(&cwd)
        .args(["-c", r#"rmdir "$1" && shift && exec "$@""#, "sh"])
        .arg(&cwd)
        .arg(env!("CARGO_BIN_EXE_capsaicin-corpus"))
        .args(["run", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .args(["--home", "../cache", "--ngspice"])
        .arg(oracle.path)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("cannot resolve the invocation directory"),
        "{err}"
    );
    assert!(!home.join("cache").exists());
}

#[test]
fn the_cli_runs_a_deck_with_a_relative_manifest() {
    let (corpus, home) = corpus_on_disk();
    let oracle = fake_oracle(OPENS_EVERY_FILE);
    let _spawning = spawning();
    let out = cli_from_temp(
        "run",
        &from_temp(&corpus).join("manifest.toml"),
        &home,
        &oracle.path,
    );
    assert_ran_in(&out, &home.join("run/one"));
}

#[test]
fn the_cli_runs_a_deck_with_a_relative_home_created_on_demand() {
    let (corpus, home) = corpus_on_disk();
    let oracle = fake_oracle(OPENS_EVERY_FILE);
    let _spawning = spawning();
    let out = cli_from_temp(
        "run",
        &corpus.join("manifest.toml"),
        &from_temp(&home).join("on/demand"),
        &oracle.path,
    );
    assert_ran_in(&out, &home.join("on/demand/run/one"));
}

#[test]
fn the_cli_sizes_a_deck_with_a_relative_home() {
    let (corpus, home) = corpus_on_disk();
    let oracle = fake_oracle(
        "cat \"$deck\" > /dev/null || exit 1\nprintf '  1 : v1 a 0 1\\n  2 : r1 a 0 1\\n'",
    );
    let _spawning = spawning();
    let out = cli_from_temp(
        "size",
        &corpus.join("manifest.toml"),
        &from_temp(&home),
        &oracle.path,
    );
    let said = said(&out);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(said.contains("devices = 2     nodes = 1"), "{said}");
}

#[test]
fn the_workspace_oracle_is_preferred_over_the_path() {
    let ws = temp_dir("ws");
    let pinned = ws.join("tools/oracle");
    fs::create_dir_all(&pinned).unwrap();
    {
        let _writing = SCRIPT_WRITE.write().unwrap_or_else(PoisonError::into_inner);
        fs::write(
            pinned.join("ngspice"),
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo '** ngspice-47 : pinned'; exit 0; fi\n",
        )
        .unwrap();
        fs::set_permissions(pinned.join("ngspice"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let flagged = fake_oracle("").path;
    let _spawning = spawning();
    let got = run::resolve_oracle(None, &ws, false).unwrap();
    assert_eq!(got.path, pinned.join("ngspice"));
    assert_eq!(got.kind, "workspace");
    assert!(got.pinned_at(&ws));
    assert_eq!(got.version.as_deref(), Some("47"));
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
    // --only takes an unverified deck, and keeps the manifest's order.
    let named = ["fix-unverified".to_string(), "one".to_string()];
    assert_eq!(
        run::selection(&m, None, &named, false),
        Selection::Ids(vec!["one".into(), "fix-unverified".into()])
    );
    assert_eq!(
        run::selection(&m, None, &named, true),
        Selection::Ids(vec!["one".into()])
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
    let oracle = fake_oracle("");
    let _spawning = spawning();
    let out = std::process::Command::new(bin)
        .args(["size", "--manifest"])
        .arg(corpus.join("manifest.toml"))
        .arg("--home")
        .arg(&home)
        .arg("--ngspice")
        .arg(&oracle.path)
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
