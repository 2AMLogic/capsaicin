use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use capsaicin_corpus::digest;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_capsaicin-profile"))
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A scratch directory, named from a counter so that two tests never share
/// one.
fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "capsaicin-profile-corpus-test-{}-{}-{tag}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A workspace holding a corpus whose decks each name the output the fake
/// oracle gives them: `decks/generic/<name>.spice` with one `FAKE_<MODE>`
/// word, and a manifest that pins them.
struct FakeCorpus {
    root: PathBuf,
    manifest: PathBuf,
}

fn fake_corpus(tag: &str, decks: &[(&str, &str)]) -> FakeCorpus {
    let root = scratch(tag);
    let corpus = root.join("ws/corpus");
    fs::create_dir_all(corpus.join("decks/generic")).unwrap();
    let mut text = String::from(
        "[schema]\nversion = 1\n\n[policy]\nmin_decks = 1\nmin_pdks = 1\nmin_ci_decks = 1\n\n[[size_class]]\nname = \"micro\"\nmax_devices = 10\nmax_nodes = 12\n\n[[size_class]]\nname = \"large\"\n\n[[pdk]]\nid = \"generic\"\ntitle = \"No PDK\"\nlicence = \"MIT\"\n\n",
    );
    for (name, mode) in decks {
        let deck = format!(
            "* fake deck {name}\n* SPDX-License-Identifier: MIT\n{mode}\nR1 in 0 1k\n.op\n.end\n"
        );
        let path = format!("decks/generic/{name}.spice");
        fs::write(corpus.join(&path), &deck).unwrap();
        let sha = digest::sha256_file(&corpus.join(&path)).unwrap();
        text.push_str(&format!(
            "[[deck]]\nid = \"generic-{name}\"\ntitle = \"fake {name}\"\npdk = \"generic\"\npath = \"{path}\"\nlicence = \"MIT\"\nsha256 = \"{sha}\"\nanalyses = [\"op\"]\ndevices = 1\nnodes = 1\nruntime = \"short\"\nci = true\nverified = true\ntimeout_s = 120\ndescription = \"fake\"\n\n"
        ));
    }
    let manifest = corpus.join("manifest.toml");
    fs::write(&manifest, &text).unwrap();
    FakeCorpus { root, manifest }
}

impl FakeCorpus {
    fn corpus(&self, extra: &[&str], output: &Path) -> Output {
        let manifest = self.manifest.to_str().unwrap();
        let home = self.root.join("home");
        let home = home.to_str().unwrap();
        let ngspice = fixture("fake-ngspice.sh");
        let ngspice = ngspice.to_str().unwrap();
        let output = output.to_str().unwrap();
        Command::new(bin())
            .args([
                "corpus",
                "--manifest",
                manifest,
                "--home",
                home,
                "--ngspice",
                ngspice,
                "--output",
                output,
            ])
            .args(extra)
            .current_dir(&self.root)
            .output()
            .unwrap()
    }

    fn read(&self, output: &Path, name: &str) -> Value {
        let text = fs::read_to_string(output.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
    }
}

fn str_at(json: &Value, pointer: &str) -> String {
    json.pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing string at {pointer}: {json}"))
        .to_owned()
}

fn i64_at(json: &Value, pointer: &str) -> i64 {
    json.pointer(pointer)
        .and_then(Value::as_i64)
        .unwrap_or_else(|| panic!("missing integer at {pointer}: {json}"))
}

#[test]
fn corpus_writes_one_file_per_deck_and_a_summary() {
    let corpus = fake_corpus(
        "write",
        &[
            ("alpha", "FAKE_PRINT"),
            ("bravo", "FAKE_NONZERO"),
            ("charlie", "FAKE_REFUSED"),
        ],
    );
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--runs", "2"], &output);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("| Deck |"));

    let alpha = corpus.read(&output, "generic-alpha.json");
    assert_eq!(str_at(&alpha, "/kind"), "capsaicin-profile-corpus-deck");
    assert_eq!(str_at(&alpha, "/manifest/path"), "corpus/manifest.toml");
    assert_eq!(
        str_at(&alpha, "/manifest/sha256"),
        digest::sha256_file(&corpus.manifest).unwrap()
    );
    assert_eq!(str_at(&alpha, "/deck/id"), "generic-alpha");
    assert_eq!(str_at(&alpha, "/deck/size_class"), "micro");
    assert_eq!(str_at(&alpha, "/oracle/pin"), "https://example.invalid/pin");
    assert_eq!(str_at(&alpha, "/oracle/version"), "ngspice-47");
    assert_eq!(
        alpha.pointer("/oracle/configure").unwrap(),
        &Value::String("--disable-openmp".to_owned())
    );
    let command: Vec<String> = alpha["command"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(&command[..2], &["capsaicin-profile", "corpus"]);
    assert!(command.contains(&"--runs".to_owned()) && command.contains(&"2".to_owned()));
    assert_eq!(alpha["runs"].as_array().unwrap().len(), 2);
    for run in alpha["runs"].as_array().unwrap() {
        assert_eq!(str_at(run, "/status"), "ok");
        assert_eq!(str_at(run, "/mode"), "batch");
        assert!(run.pointer("/fallback").unwrap().is_null());
        assert_eq!(str_at(run, "/spiceinit"), "ignored");
        let command: Vec<&str> = run["command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(&command[1..5], &["-b", "-D", "acct", "-n"]);
    }

    let bravo = corpus.read(&output, "generic-bravo.json");
    for run in bravo["runs"].as_array().unwrap() {
        assert_eq!(str_at(run, "/mode"), "rawfile-fallback");
        assert_eq!(str_at(run, "/fallback/reason"), "nonzero-exit");
        assert_eq!(i64_at(run, "/fallback/first_run/exit_code"), 1);
    }
    let charlie = corpus.read(&output, "generic-charlie.json");
    for run in charlie["runs"].as_array().unwrap() {
        assert_eq!(str_at(run, "/fallback/reason"), "no-simulations");
    }

    // One compact report per line: the two reports are the two lines that
    // open with four spaces and a brace, and the file ends with the array.
    let text = fs::read_to_string(output.join("generic-alpha.json")).unwrap();
    let reports = text
        .lines()
        .filter(|line| line.starts_with("    {"))
        .count();
    assert_eq!(reports, 2);
    assert!(text.ends_with("\n  ]\n}\n"));

    let summary = corpus.read(&output, "summary.json");
    assert_eq!(
        str_at(&summary, "/kind"),
        "capsaicin-profile-corpus-summary"
    );
    assert_eq!(i64_at(&summary, "/decks_total"), 3);
    let ids: Vec<&str> = summary["decks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["generic-alpha", "generic-bravo", "generic-charlie"]);
    for deck in summary["decks"].as_array().unwrap() {
        assert_eq!(str_at(deck, "/status"), "ok");
        assert_eq!(i64_at(deck, "/runs"), 2);
        assert_eq!(i64_at(deck, "/ok_runs"), 2);
        assert_eq!(i64_at(deck, "/peak_threads"), 1);
        assert!(deck.pointer("/wall_s").unwrap().is_object());
    }
    assert_eq!(
        summary.pointer("/oracle/pinned").unwrap(),
        &Value::Bool(true)
    );
    assert_eq!(
        str_at(&summary, "/oracle/pin"),
        "https://example.invalid/pin"
    );
    assert_eq!(i64_at(&summary, "/cross_checks/runs"), 6);
    assert_eq!(i64_at(&summary, "/cross_checks/ok_runs"), 6);
    assert_eq!(summary["modes"]["batch"], 2);
    assert_eq!(summary["modes"]["rawfile-fallback"], 4);
    assert_eq!(summary["classes"].as_array().unwrap().len(), 1);
    assert_eq!(str_at(&summary, "/classes/0/name"), "micro");
    assert_eq!(summary["pdks"].as_array().unwrap().len(), 1);
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn summarize_writes_the_same_summary_again_from_the_reports() {
    let corpus = fake_corpus(
        "again",
        &[("alpha", "FAKE_REFUSED"), ("bravo", "FAKE_NONZERO")],
    );
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--runs", "3"], &output);
    assert_eq!(run.status.code(), Some(0), "{:?}", run.stderr);
    let again = corpus.root.join("again/summary.json");
    let run = Command::new(bin())
        .arg("summarize")
        .arg(&output)
        .arg("--output")
        .arg(&again)
        .current_dir(&corpus.root)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0), "{:?}", run.stderr);
    assert_eq!(
        fs::read_to_string(&again).unwrap(),
        fs::read_to_string(output.join("summary.json")).unwrap()
    );
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(stdout.contains("| Deck |"), "{stdout}");
    assert!(stdout.contains("| generic-alpha |"), "{stdout}");

    let run = Command::new(bin())
        .arg("summarize")
        .current_dir(&corpus.root)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("no directory"));
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_deck_without_an_accounting_block_fails_the_run_but_is_recorded() {
    let corpus = fake_corpus(
        "noacct",
        &[("alpha", "FAKE_PRINT"), ("bravo", "FAKE_NOACCT")],
    );
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--runs", "2"], &output);
    assert_eq!(run.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("2 of 4 runs failed"), "{stderr}");
    let summary = corpus.read(&output, "summary.json");
    let bravo = &summary["decks"].as_array().unwrap()[1];
    assert_eq!(str_at(bravo, "/status"), "failed");
    assert_eq!(i64_at(bravo, "/ok_runs"), 0);
    assert_eq!(i64_at(&summary, "/cross_checks/runs"), 4);
    assert_eq!(i64_at(&summary, "/cross_checks/ok_runs"), 2);
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn profiling_leaves_the_corpus_runners_files_alone() {
    let corpus = fake_corpus("runner-files", &[("alpha", "FAKE_PRINT")]);
    let runner_dir = corpus.root.join("home/run/generic-alpha");
    fs::create_dir_all(&runner_dir).unwrap();
    fs::write(runner_dir.join("out.raw"), b"waveform").unwrap();
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--runs", "2"], &output);
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(fs::read(runner_dir.join("out.raw")).unwrap(), b"waveform");
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_second_selection_does_not_pool_into_the_first_reports() {
    let corpus = fake_corpus(
        "two-selections",
        &[("alpha", "FAKE_PRINT"), ("bravo", "FAKE_PRINT")],
    );
    let output = corpus.root.join("out");
    let first = corpus.corpus(&["--runs", "2"], &output);
    assert_eq!(first.status.code(), Some(0));
    let before = fs::read(output.join("generic-alpha.json")).unwrap();
    let summary_before = fs::read(output.join("summary.json")).unwrap();

    // Another selection into the same destination is refused and changes
    // nothing: neither a report nor the summary.
    let refused = corpus.corpus(&["--only", "generic-alpha", "--runs", "1"], &output);
    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("--replace"));
    assert_eq!(fs::read(output.join("generic-alpha.json")).unwrap(), before);
    assert_eq!(
        fs::read(output.join("summary.json")).unwrap(),
        summary_before
    );

    // Replacing removes the earlier reports, so the summary describes the
    // new selection alone.
    let replaced = corpus.corpus(
        &["--only", "generic-alpha", "--runs", "1", "--replace"],
        &output,
    );
    assert_eq!(replaced.status.code(), Some(0));
    assert!(!output.join("generic-bravo.json").exists());
    let summary = corpus.read(&output, "summary.json");
    assert_eq!(summary["decks"].as_array().unwrap().len(), 1);
    assert_eq!(i64_at(&summary, "/cross_checks/runs"), 1);
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_replace_never_removes_a_file_the_command_did_not_write() {
    let corpus = fake_corpus("foreign-json", &[("alpha", "FAKE_PRINT")]);
    let output = corpus.root.join("out");
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("notes.json"), "{\"kind\": \"something-else\"}").unwrap();
    let run = corpus.corpus(&["--replace"], &output);
    assert_eq!(run.status.code(), Some(2));
    assert!(output.join("notes.json").exists());
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_launcher_script_is_measured_as_an_ordinary_oracle() {
    use std::os::unix::fs::PermissionsExt;
    let corpus = fake_corpus("launcher", &[("alpha", "FAKE_PRINT")]);
    // A script that is not the pinned wrapper: its --version prints a
    // banner and names no binary.
    let launcher = corpus.root.join("launcher.sh");
    let fake = fixture("fake-ngspice.sh");
    fs::write(
        &launcher,
        format!(
            "#!/usr/bin/env bash\nif [ \"$1\" = --version ]; then echo 'ngspice 47'; exit 0; fi\nexec {} \"$@\"\n",
            fake.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).unwrap();
    let output = corpus.root.join("out");
    let run = Command::new(bin())
        .args(["corpus", "--manifest"])
        .arg(&corpus.manifest)
        .arg("--home")
        .arg(corpus.root.join("home"))
        .arg("--ngspice")
        .arg(&launcher)
        .arg("--output")
        .arg(&output)
        .args(["--runs", "1"])
        .current_dir(&corpus.root)
        .output()
        .unwrap();
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let alpha = corpus.read(&output, "generic-alpha.json");
    assert!(alpha.pointer("/oracle/wrapper").unwrap().is_null());
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_wrapper_whose_binary_reports_another_release_is_refused() {
    let corpus = fake_corpus("other-release", &[("alpha", "FAKE_PRINT")]);
    // The fixture claims to provide fake-ngspice.sh as ngspice 46; the
    // binary's banner says ngspice-47.
    let output = corpus.root.join("out");
    let run = Command::new(bin())
        .args(["corpus", "--manifest"])
        .arg(&corpus.manifest)
        .arg("--home")
        .arg(corpus.root.join("home"))
        .arg("--ngspice")
        .arg(fixture("other-release-wrapper.sh"))
        .arg("--output")
        .arg(&output)
        .current_dir(&corpus.root)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("says ngspice 46, but its binary reports ngspice-47"),
        "{stderr}"
    );
    assert!(!output.exists());
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_selector_that_names_nothing_is_a_usage_error() {
    let corpus = fake_corpus("selector", &[("alpha", "FAKE_PRINT")]);
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--only", "no-such-deck"], &output);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("no deck no-such-deck"));
    let run = corpus.corpus(&["--pdk", "no-such-pdk"], &output);
    assert_eq!(run.status.code(), Some(2));
    assert!(!output.join("summary.json").exists());
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn an_invalid_manifest_is_refused_before_any_deck_runs() {
    let corpus = fake_corpus("invalid", &[("alpha", "FAKE_PRINT")]);
    let text = fs::read_to_string(&corpus.manifest).unwrap();
    fs::write(&corpus.manifest, text.replace("version = 1", "version = 2")).unwrap();
    let output = corpus.root.join("out");
    let run = corpus.corpus(&[], &output);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("is not valid"));
    assert!(!output.exists());
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn a_tampered_deck_is_refused() {
    let corpus = fake_corpus("tampered", &[("alpha", "FAKE_PRINT")]);
    fs::write(
        corpus
            .manifest
            .parent()
            .unwrap()
            .join("decks/generic/alpha.spice"),
        "* changed after pinning\n",
    )
    .unwrap();
    let output = corpus.root.join("out");
    let run = corpus.corpus(&[], &output);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("is not valid"));
    let _ = fs::remove_dir_all(&corpus.root);
}

#[test]
fn the_deck_files_stay_when_a_later_deck_fails() {
    let corpus = fake_corpus(
        "partial",
        &[
            ("alpha", "FAKE_PRINT"),
            ("bravo", "FAKE_PRINT"),
            ("charlie", "FAKE_NOACCT"),
        ],
    );
    let output = corpus.root.join("out");
    let run = corpus.corpus(&["--runs", "1"], &output);
    assert_eq!(run.status.code(), Some(1));
    for name in [
        "generic-alpha.json",
        "generic-bravo.json",
        "generic-charlie.json",
    ] {
        assert!(output.join(name).is_file(), "{name}");
    }
    let _ = fs::remove_dir_all(&corpus.root);
}

/// The committed profile under `docs/profile/corpus`: its `summary.json` is
/// what its deck files summarize to, each file is a deck of the manifest
/// pinned by content, and every run was one thread of one oracle.
#[test]
fn the_committed_summary_is_derived_from_the_committed_reports() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
        .to_path_buf();
    let dir = repo.join("docs/profile/corpus");
    if !dir.join("summary.json").is_file() {
        eprintln!("skipping: the committed corpus profile belongs to the repository");
        return;
    }
    let decks = capsaicin_profile::summary::load_dir(&dir).unwrap();
    let again = capsaicin_profile::summary::summarize(&decks);
    let committed = fs::read_to_string(dir.join("summary.json")).unwrap();
    let mut rewritten = serde_json::to_string_pretty(&again).unwrap();
    rewritten.push('\n');
    assert_eq!(
        rewritten, committed,
        "summary.json is not what the deck files summarize to; run `capsaicin-profile summarize docs/profile/corpus`"
    );

    let manifest = capsaicin_corpus::manifest::load(&repo.join("corpus/manifest.toml")).unwrap();
    let mut seen = Vec::new();
    for deck in &decks {
        let entry = manifest
            .deck
            .iter()
            .find(|d| d.id == deck.deck.id)
            .unwrap_or_else(|| panic!("{} is not in the manifest", deck.deck.id));
        assert_eq!(entry.path, deck.deck.path, "{}", deck.deck.id);
        assert_eq!(
            entry.sha256, deck.deck.sha256,
            "{}: pinned content differs",
            deck.deck.id
        );
        assert_eq!(entry.devices, deck.deck.devices);
        assert_eq!(entry.nodes, deck.deck.nodes);
        seen.push(deck.deck.id.as_str());
        assert!(
            deck.runs.len() >= 3,
            "{}: fewer than three runs",
            deck.deck.id
        );
        assert_eq!(
            deck.oracle.wrapper.as_deref(),
            Some("tools/oracle/ngspice"),
            "{} was not run through the pinned wrapper",
            deck.deck.id
        );
        for run in &deck.runs {
            assert_eq!(
                run.status, "ok",
                "{}: a run without an accounting block",
                deck.deck.id
            );
            assert_eq!(
                run.oracle.executable_sha256, decks[0].runs[0].oracle.executable_sha256,
                "{}: another oracle binary",
                deck.deck.id
            );
            assert_eq!(
                run.oracle.version, decks[0].runs[0].oracle.version,
                "{}: another oracle version",
                deck.deck.id
            );
            let run_report = run.run.as_ref().expect("an ok run has its process figures");
            assert_eq!(
                run_report.peak_threads, 1,
                "{}: more than one thread",
                deck.deck.id
            );
            let phases = run.phases.as_ref().expect("an ok run has its phases");
            let sum: f64 = phases.entries().iter().map(|(_, v)| *v).sum();
            assert!(
                (sum - run_report.wall_s).abs() <= 1e-6 * run_report.wall_s,
                "{}: phases sum to {sum}, wall {}",
                deck.deck.id,
                run_report.wall_s
            );
        }
    }
    seen.sort();
    let mut unique = seen.clone();
    unique.dedup();
    assert_eq!(seen, unique, "a deck has two files");
    assert!(
        decks.len() >= 30,
        "the profile covers {} decks",
        decks.len()
    );
    assert_eq!(
        again.classes.len(),
        4,
        "micro, small, medium and large are all measured"
    );
    assert_eq!(again.pdks.len(), manifest.pdk.len());
    assert!(again.oracle.as_ref().unwrap().pinned);
    assert_eq!(again.cross_checks.peak_threads, 1);
    assert!(
        again.cross_checks.loaded_runs == 0,
        "{:?}",
        again.cross_checks
    );
}
