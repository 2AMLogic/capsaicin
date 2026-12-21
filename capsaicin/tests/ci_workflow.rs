//! The contract of `.github/workflows/ci.yml` and `rust-toolchain.toml`, the
//! trigger `.github/workflows/licence.yml` and `.github/workflows/oracle.yml`
//! share with `ci.yml`, and the `cancel-in-progress` line `oracle.yml` shares
//! with it.
//!
//! The workflow is the gate every change passes through, so its contract is
//! pinned here and checked by the `cargo test --workspace` step it defines, on
//! every architecture in its matrix. The licence gate and the oracle run on the
//! same events, so the trigger test holds all three workflows to them. A run on
//! main is never cancelled, so the cancellation test holds `ci.yml` and the
//! oracle to that. Every workflow under `.github/workflows/` also pins the same
//! runner image and `actions/checkout` major. These files belong to the
//! repository, not to the crate: a packaged crate carries this test without
//! them, and the tests then skip.
//!
//! A workflow is read with a YAML parser, `yaml-rust2`, and every check asserts
//! on the values it returns, so none depends on how a workflow is indented or on
//! whether a list is written inline or as a block sequence: YAML reads those
//! alike, and so do these checks. The parser's `encoding` feature stays off,
//! since nothing here reads a workflow in another encoding. A YAML comment is
//! not a value and the parser drops it. One contract lives in a comment alone,
//! the major a commit SHA of the checkout action is at, so that one is read
//! from the line the parsed reference is written on.
//!
//! The device-oracle workflow installs the PDK model files from the commit of
//! the pdks repository that the oracle pin, `tools/oracle/ngspice.lock`, names
//! and builds its simulator from, so one bump of the pin moves both. That
//! contract is pinned here too: the workflow writes no commit of its own, and
//! reads the pin after its checkout and before the PDK install is cached.
//!
//! The device-oracle harness identifies its oracle where `capsaicin-bench`
//! and `capsaicin-profile` do. The workflow is filtered by paths, so the same
//! check holds its filters to that file: a change to it would otherwise move
//! the reference tables without a run.
//!
//! The simulator a workflow runs is the pinned oracle, `tools/oracle/ngspice`:
//! no workflow installs an ngspice or hands a job one that is not that
//! wrapper. The netlist workflow re-derives the committed probe values under
//! it, from the cache `oracle.yml` fills, so the values are checked against
//! the build the pin names and the build is not paid again per pull request.
//! That contract is pinned here too.
//!
//! The second job of `oracle.yml` runs the PSP and BSIM-CMG decks. The pinned
//! ngspice has neither model built in: it evaluates them through the models
//! `tools/oracle/osdi` compiles from pinned sources, on x86-64 alone, where
//! the pinned model compiler publishes a Linux binary. That contract is
//! pinned here too: the job waits for the oracle job and shares its cached
//! build, and provides the oracle and then its models before the decks run.
//!
//! The corpus workflow compares the decks on the pinned gf180mcu card of
//! `capsaicin/tests/bsim4_oracle.rs` against their committed oracle
//! references. That harness skips a deck whose `$CAPSAICIN_PDK_*` variable is
//! unset, so `cargo test --workspace`, which has no PDK, passes without ever
//! running them. The corpus workflow has the verified sources on disk: its
//! `fetch` and `verify` materialize and digest-check the pins of
//! `corpus/manifest.toml`, `capsaicin-corpus env` resolves each PDK variable
//! to the root its manifest entry names, and `CAPSAICIN_BSIM4_REQUIRE_PDK`
//! makes a skip fail the comparison. The workflow is filtered by paths, so
//! the same check holds its filters to every path that can move the
//! comparison.
//!
//! The trigger and cancellation contracts name their workflows one at a time
//! rather than walking `.github/workflows/`. A walk needs a table of expected
//! values that reconciles the per-workflow exceptions: `licence.yml` cancels
//! any run off main, and `spec-route-gate.yml` is `pull_request:`-only on
//! purpose. Until that table exists, a new workflow file is pinned only once it
//! is named here.

use std::fs;
use std::iter::once;
use std::path::{Path, PathBuf};
use std::process::Command;

use yaml_rust2::{Yaml, YamlLoader};

/// Trees vendored from other projects. They are not workspace members, so no
/// cargo command reads them. `vendored_trees_hold_no_rust` keeps them free of
/// Rust source and Cargo manifests, which keeps that true.
const VENDORED_TREES: [&str; 4] = [".loom", ".claude", ".codex", ".agents"];

const WORKFLOW: &str = ".github/workflows/ci.yml";
const LICENCE_WORKFLOW: &str = ".github/workflows/licence.yml";
const ORACLE_WORKFLOW: &str = ".github/workflows/oracle.yml";
const DEVICE_ORACLE_WORKFLOW: &str = ".github/workflows/device-oracle.yml";
const NETLIST_WORKFLOW: &str = ".github/workflows/netlist.yml";
const CORPUS_WORKFLOW: &str = ".github/workflows/corpus.yml";
const WORKFLOWS: &str = ".github/workflows";
/// The job of `oracle.yml` that runs the PSP and BSIM-CMG decks.
const MODELS_JOB: &str = "models";
/// The one file that names the pdks commit the oracle, and the device-oracle
/// workflow's PDK install, are built from.
const ORACLE_PIN: &str = "tools/oracle/ngspice.lock";
/// The wrapper every workflow runs the oracle through.
const ORACLE: &str = "tools/oracle/ngspice";
/// Where `oracle.yml` caches the oracle build and the key it saves it under,
/// which a workflow must share to reuse the build rather than repeat it.
const ORACLE_CACHE_PATH: &str = "~/.cache/capsaicin/oracle";
const ORACLE_CACHE_KEY: &str = "oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice') }}";
/// Where the device-oracle workflow caches its PDK install, and the key it
/// saves it under: the pdks commit the job was handed.
const PDK_CACHE_PATH: &str = ".pdks";
const PDK_CACHE_KEY: &str = "pdks-${{ env.PDKS_COMMIT }}";
const NETLIST_PROBES: &str = "cargo test -p capsaicin-netlist --test probes -- --ignored";
/// The comparison of the BSIM4 decks on the pinned gf180mcu card, and what
/// the corpus workflow runs to hand it the PDK roots of the manifest's pins
/// and to make a skipped deck fail it.
const BSIM4_ORACLE_TEST: &str = "cargo test -p capsaicin --test bsim4_oracle";
const CORPUS_ENV: &str = "capsaicin-corpus -- env";
const REQUIRE_PDK: &str = "CAPSAICIN_BSIM4_REQUIRE_PDK";
/// What a change to can move that comparison: the DC core, its decks and
/// harness, the model-card reader that resolves the pinned card, and the
/// netlist crate whose number scanner reads the decks. The corpus workflow
/// is filtered by paths, so each filter must name them.
const CORPUS_BSIM4_PATHS: [&str; 5] = [
    "capsaicin/src/bsim4/**",
    "capsaicin/tests/bsim4_oracle.rs",
    "capsaicin/tests/bsim4_decks/**",
    "capsaicin-modelcard/**",
    "capsaicin-netlist/**",
];
/// The oracle identification the device-oracle harness shares with
/// `capsaicin-bench` and `capsaicin-profile`. The device-oracle workflow is
/// filtered by paths, so each filter must name it: a change to it moves which
/// simulator the reference tables come from.
const DEVICE_ORACLE_IDENTIFICATION: [&str; 1] = ["device-oracle/**"];
const TOOLCHAIN: &str = "rust-toolchain.toml";

const ON_PULL_REQUESTS_AND_PUSHES_TO_MAIN: [&str; 3] =
    [WORKFLOW, LICENCE_WORKFLOW, ORACLE_WORKFLOW];

/// The `cancel-in-progress` value that cancels a superseded pull-request run
/// and never a run on main, as `ci.yml` and `oracle.yml` write it.
/// `licence.yml` words it differently, so it is not pinned here.
const CANCEL_PULL_REQUEST_RUNS_ONLY: &str = "${{ github.event_name == 'pull_request' }}";

/// The workflows whose cancellation is pinned, each with the
/// `cancel-in-progress` line it must carry.
const CANCEL_IN_PROGRESS_BY_WORKFLOW: [(&str, &str); 2] = [
    (WORKFLOW, CANCEL_PULL_REQUEST_RUNS_ONLY),
    (ORACLE_WORKFLOW, CANCEL_PULL_REQUEST_RUNS_ONLY),
];

/// The runner images a workflow may pin, and the `actions/checkout` major it
/// uses. `CONTRIBUTING.md` records the choice.
const X86_64_IMAGE: &str = "ubuntu-24.04";
const RUNNER_IMAGES: [&str; 2] = [X86_64_IMAGE, "ubuntu-24.04-arm"];
/// The runner of a job that runs once per image of its matrix.
const MATRIX_RUNNER: &str = "${{ matrix.os }}";
const CHECKOUT_MAJOR: &str = "v7";

const FMT: &str = "cargo fmt --all --check";
const CLIPPY: &str = "cargo clippy --workspace --all-targets -- -D warnings";
const TEST: &str = "cargo test --workspace";

const INSTALL_TOOLCHAIN: &str = "rustup toolchain install";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
        .to_path_buf()
}

/// Whether the crate sits in a git checkout, which carries the repository's
/// files; a packaged crate does not.
fn in_checkout() -> bool {
    repo_root().join(".git").exists()
}

/// Reads a file at the repository root, or `None` outside a git checkout.
fn repo_file(relative: &str) -> Option<String> {
    if !in_checkout() {
        eprintln!("skipping: {relative} belongs to the repository, not the crate");
        return None;
    }
    let contents = fs::read_to_string(repo_root().join(relative))
        .unwrap_or_else(|error| panic!("failed to read {relative}: {error}"));
    Some(contents)
}

/// Every workflow file under `.github/workflows/`, as its file name and its
/// contents, or `None` outside a git checkout.
fn workflows() -> Option<Vec<(String, String)>> {
    if !in_checkout() {
        eprintln!("skipping: the workflows belong to the repository, not the crate");
        return None;
    }
    let dir = repo_root().join(WORKFLOWS);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", dir.display()))
        .map(|entry| {
            entry
                .expect("a workflow directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".yml") || name.ends_with(".yaml"))
        .collect();
    names.sort();
    Some(
        names
            .into_iter()
            .map(|name| {
                let contents = repo_file(&format!("{WORKFLOWS}/{name}"))
                    .expect("a workflow read inside a checkout");
                (name, contents)
            })
            .collect(),
    )
}

/// A workflow file parsed, or the reason it could not be. A file that is not
/// one YAML document has no contract to check, so it is a drift of its own.
fn parse_workflow(name: &str, contents: &str) -> Result<Yaml, String> {
    let mut documents = YamlLoader::load_from_str(contents)
        .map_err(|error| format!("{name} is not YAML: {error}"))?;
    if documents.len() != 1 {
        return Err(format!(
            "{name} holds {} YAML documents, not one",
            documents.len()
        ));
    }
    Ok(documents.pop().expect("one document, as counted"))
}

/// A workflow of the repository, parsed, or `None` outside a git checkout.
fn repo_workflow(path: &str) -> Option<Yaml> {
    let contents = repo_file(path)?;
    Some(parse_workflow(path, &contents).unwrap_or_else(|error| panic!("{error}")))
}

/// A fixture workflow, parsed. A fixture that is not YAML is a fault of the
/// test that wrote it.
fn fixture(contents: &str) -> Yaml {
    parse_workflow("fixture.yml", contents).unwrap_or_else(|error| panic!("{error}"))
}

/// Every mapping entry of a workflow, the nested ones included, in document
/// order.
fn entries(yaml: &Yaml) -> Vec<(&Yaml, &Yaml)> {
    match yaml {
        Yaml::Hash(hash) => hash
            .iter()
            .flat_map(|entry| once(entry).chain(entries(entry.1)))
            .collect(),
        Yaml::Array(items) => items.iter().flat_map(entries).collect(),
        _ => Vec::new(),
    }
}

/// The strings a value holds: the value itself when it is a string, its items
/// when it is a sequence, and none otherwise.
fn strings(yaml: &Yaml) -> Vec<&str> {
    match yaml {
        Yaml::String(text) => vec![text.as_str()],
        Yaml::Array(items) => items.iter().filter_map(Yaml::as_str).collect(),
        _ => Vec::new(),
    }
}

/// Every variable every `env:` block sets, as `NAME=value`, in document order.
fn assignments(yaml: &Yaml) -> Vec<String> {
    let blocks = entries(yaml)
        .into_iter()
        .filter(|(key, _)| key.as_str() == Some("env"))
        .filter_map(|(_, env)| env.as_hash());
    blocks
        .flat_map(|env| env.iter())
        .map(|(name, value)| {
            format!(
                "{}={}",
                name.as_str().unwrap_or_default(),
                value.as_str().unwrap_or_default()
            )
        })
        .collect()
}

/// The steps of a job, in the order the job runs them.
fn job_steps(job: &Yaml) -> Vec<&Yaml> {
    job["steps"].as_vec().into_iter().flatten().collect()
}

/// The steps of every job of a workflow, in document order.
fn steps(workflow: &Yaml) -> Vec<&Yaml> {
    workflow["jobs"]
        .as_hash()
        .into_iter()
        .flatten()
        .flat_map(|(_, job)| job_steps(job))
        .collect()
}

/// Whether a step of a job runs `command`.
fn runs(job: &Yaml, command: &str) -> bool {
    job_steps(job)
        .iter()
        .any(|step| step["run"].as_str() == Some(command))
}

/// The first of `steps` that `holds`, as its place among them.
fn first_step(steps: &[&Yaml], holds: impl Fn(&Yaml) -> bool) -> Option<usize> {
    steps.iter().position(|step| holds(step))
}

/// A line of a step's `run` script, trimmed, with the step that runs it, as
/// its place among the steps the line was collected from.
struct RunLine<'a> {
    step: usize,
    line: usize,
    text: &'a str,
}

impl RunLine<'_> {
    /// Where a reader finds the line.
    fn at(&self) -> String {
        format!("step {}, line {}", self.step + 1, self.line + 1)
    }
}

/// The lines of the steps' `run` scripts, in the order the steps run them.
fn run_lines<'a>(steps: &[&'a Yaml]) -> Vec<RunLine<'a>> {
    steps
        .iter()
        .enumerate()
        .flat_map(|(index, step)| {
            step["run"]
                .as_str()
                .into_iter()
                .flat_map(str::lines)
                .enumerate()
                .map(move |(line, text)| RunLine {
                    step: index,
                    line,
                    text: text.trim(),
                })
        })
        .collect()
}

/// The first script line that carries every one of `texts`, as its place
/// among the lines.
fn first_run_line(lines: &[RunLine<'_>], texts: &[&str]) -> Option<usize> {
    lines
        .iter()
        .position(|line| texts.iter().all(|text| line.text.contains(text)))
}

/// Every line of shell a workflow runs and every variable it sets: the lines
/// of its `run` scripts, then its `env:` variables as `NAME=value`.
fn shell_lines(workflow: &Yaml) -> Vec<String> {
    run_lines(&steps(workflow))
        .into_iter()
        .map(|line| line.text.to_string())
        .chain(assignments(workflow))
        .collect()
}

/// Whether `text` is a full commit SHA: 40 lowercase hexadecimal digits.
fn is_commit_sha(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Whether a comment names the `actions/checkout` major: the major alone,
/// or the start of a full version, `v7.0.0`.
fn names_checkout_major(comment: &str) -> bool {
    comment
        .strip_prefix(CHECKOUT_MAJOR)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// The YAML comment that follows `value` on the line the value is written on,
/// or `None` when that line carries none. A `#` starts a comment only when a
/// space or tab comes before it, the only white space YAML knows: a nonbreaking
/// space keeps it in the value.
fn trailing_comment<'a>(contents: &'a str, value: &str) -> Option<&'a str> {
    let line = contents
        .lines()
        .find(|line| line.contains(value) && !line.trim_start().starts_with('#'))?;
    let rest = line.split_once(value)?.1;
    let comment = rest
        .match_indices('#')
        .find(|(at, _)| rest[..*at].ends_with([' ', '\t']))?;
    Some(rest[comment.0 + 1..].trim())
}

/// Whether the text that follows `actions/checkout@` pins the major as
/// `CONTRIBUTING.md` records: by its tag, or by a full commit SHA that a
/// trailing comment places in the major.
fn checkout_at_major(reference: &str, comment: Option<&str>) -> bool {
    reference == CHECKOUT_MAJOR
        || (is_commit_sha(reference) && comment.is_some_and(names_checkout_major))
}

/// The first full commit SHA of a text: a run of 40 hexadecimal digits.
fn commit_sha(text: &str) -> Option<&str> {
    text.split(|c: char| !c.is_ascii_hexdigit())
        .find(|run| run.len() == 40)
}

/// Checks that a workflow pins its runner image and its `actions/checkout`
/// major as `CONTRIBUTING.md` records, or names the first pin that drifts.
fn check_pins(name: &str, contents: &str, workflow: &Yaml) -> Result<(), String> {
    let mut pins = 0;
    for (key, value) in entries(workflow) {
        match key.as_str() {
            Some("runs-on") => {
                pins += 1;
                let runner = value
                    .as_str()
                    .map_or_else(|| format!("{value:?}"), str::to_string);
                if !RUNNER_IMAGES.contains(&runner.as_str()) && runner != MATRIX_RUNNER {
                    return Err(format!(
                        "{name} runs on {runner}, not a pinned runner image"
                    ));
                }
            }
            Some("os") => {
                for image in strings(value) {
                    pins += 1;
                    if !RUNNER_IMAGES.contains(&image) {
                        return Err(format!(
                            "{name} puts {image} in its matrix, not a pinned runner image"
                        ));
                    }
                }
            }
            Some("uses") => {
                let Some(uses) = value.as_str() else {
                    continue;
                };
                let Some(reference) = uses.strip_prefix("actions/checkout@") else {
                    continue;
                };
                pins += 1;
                let comment = trailing_comment(contents, uses);
                if !checkout_at_major(reference, comment) {
                    return Err(format!(
                        "{name} checks out with actions/checkout@{reference}, not @{CHECKOUT_MAJOR} or a commit SHA with a `# {CHECKOUT_MAJOR}` comment"
                    ));
                }
            }
            _ => {}
        }
    }
    if pins == 0 {
        return Err(format!(
            "{name} pins neither a runner nor the checkout action"
        ));
    }
    Ok(())
}

/// Checks that the device-oracle workflow reads the pdks commit it installs
/// the PDK model files at from the oracle pin and writes none itself, or
/// names the first step that drifts.
fn check_pdks_pin(name: &str, workflow: &Yaml) -> Result<(), String> {
    for (key, value) in entries(workflow) {
        // An action is pinned by the commit it is used at; that is the one
        // commit a workflow may write.
        if key.as_str() == Some("uses") {
            continue;
        }
        let held = [strings(key), strings(value)].concat();
        if let Some(sha) = held.iter().find_map(|text| commit_sha(text)) {
            return Err(format!(
                "{name} writes the commit {sha}: the pdks commit is read from {ORACLE_PIN}"
            ));
        }
    }
    let steps = steps(workflow);
    let lines = run_lines(&steps);
    let checkout = first_step(&steps, |step| {
        step["uses"]
            .as_str()
            .is_some_and(|uses| uses.starts_with("actions/checkout@"))
    })
    .ok_or_else(|| format!("{name} does not check out"))?;
    let pin = first_run_line(&lines, &["PDKS_REF", ORACLE_PIN])
        .ok_or_else(|| format!("{name} reads no PDKS_REF from {ORACLE_PIN}"))?;
    let export = first_run_line(&lines, &["PDKS_COMMIT=", ">> \"$GITHUB_ENV\""])
        .ok_or_else(|| format!("{name} does not hand the pdks commit to the job"))?;
    let cache = first_step(&steps, |step| {
        step["with"]["path"].as_str() == Some(PDK_CACHE_PATH)
    })
    .ok_or_else(|| format!("{name} caches no PDK install"))?;
    first_step(&steps, |step| {
        step["with"]["key"].as_str() == Some(PDK_CACHE_KEY)
    })
    .ok_or_else(|| format!("{name} does not key the PDK install on the pdks commit"))?;
    first_run_line(&lines, &["checkout \"$PDKS_COMMIT\""])
        .ok_or_else(|| format!("{name} does not check out the pdks commit"))?;
    if lines[pin].step < checkout {
        return Err(format!(
            "{name} reads the pdks commit at {}, before its checkout at step {}: {ORACLE_PIN} is not there yet",
            lines[pin].at(),
            checkout + 1
        ));
    }
    if lines[export].step > cache {
        return Err(format!(
            "{name} hands the pdks commit to the job at {}, after the PDK install is cached at step {}",
            lines[export].at(),
            cache + 1
        ));
    }
    Ok(())
}

/// Whether a line installs a package with `apt`, in either spelling of the
/// command.
fn runs_apt(line: &str) -> bool {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .any(|word| word == "apt" || word == "apt-get")
}

/// Checks that a workflow installs no ngspice and hands no job an `NGSPICE`
/// variable that is not the pinned wrapper, or names the first line that
/// drifts.
fn check_no_system_ngspice(name: &str, workflow: &Yaml) -> Result<(), String> {
    for text in shell_lines(workflow) {
        // A commented line of a script runs nothing.
        if text.starts_with('#') {
            continue;
        }
        let installs = runs_apt(&text) && text.contains("ngspice");
        let names_another = text.contains("NGSPICE=") && !text.contains(ORACLE);
        if installs || names_another {
            let source = if installs {
                format!("apt, not {ORACLE}")
            } else {
                format!("a name that is not {ORACLE}")
            };
            return Err(format!("{name} takes its ngspice from {source}: {text}"));
        }
    }
    Ok(())
}

/// The step that keys the oracle cache `oracle.yml` fills, as its place among
/// `steps`, or the drift of the first step that keys an oracle cache of its
/// own, which shares no build with `shares_with`.
fn oracle_cache_step(name: &str, steps: &[&Yaml], shares_with: &str) -> Result<usize, String> {
    let key = first_step(steps, |step| {
        step["with"]["key"]
            .as_str()
            .is_some_and(|key| key.starts_with("oracle-"))
    })
    .ok_or_else(|| format!("{name} keys no oracle cache"))?;
    let pinned = steps[key]["with"]["key"].as_str().unwrap_or_default();
    if pinned != ORACLE_CACHE_KEY {
        return Err(format!(
            "{name} keys the oracle cache `{pinned}`, so it shares no build with {shares_with}: `{ORACLE_CACHE_KEY}`"
        ));
    }
    Ok(key)
}

/// Checks that a workflow restores the oracle from the cache `oracle.yml`
/// fills, provides the pinned oracle, and only then runs `command` under a
/// `CAPSAICIN_NGSPICE` that names the wrapper, or names the first line that
/// drifts.
fn check_pinned_oracle_job(name: &str, workflow: &Yaml, command: &str) -> Result<(), String> {
    let steps = steps(workflow);
    let lines = run_lines(&steps);
    first_step(&steps, |step| {
        step["with"]["path"].as_str() == Some(ORACLE_CACHE_PATH)
    })
    .ok_or_else(|| format!("{name} does not restore the oracle cache"))?;
    let key = oracle_cache_step(name, &steps, "oracle.yml")?;
    let provide = first_run_line(&lines, &[ORACLE, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned oracle"))?;
    let run = first_run_line(&lines, &[command])
        .ok_or_else(|| format!("{name} does not run `{command}`"))?;
    if !shell_lines(workflow)
        .iter()
        .any(|text| text.contains("NGSPICE=") && text.contains(ORACLE))
    {
        return Err(format!(
            "{name} does not hand the command the pinned oracle"
        ));
    }
    if provide > run {
        return Err(format!(
            "{name} provides the pinned oracle at {}, after the command runs at {}",
            lines[provide].at(),
            lines[run].at()
        ));
    }
    if key > lines[provide].step {
        return Err(format!(
            "{name} restores the oracle cache at step {}, after the pinned oracle is provided at {}",
            key + 1,
            lines[provide].at()
        ));
    }
    Ok(())
}

/// Checks that the corpus workflow materializes and verifies the sources the
/// manifest pins, then compares the pinned BSIM4 decks under the PDK
/// variables resolved from them and required not to skip, or names the first
/// line that drifts.
fn check_pinned_bsim4_job(name: &str, workflow: &Yaml) -> Result<(), String> {
    let lines = run_lines(&steps(workflow));
    let fetch = first_run_line(&lines, &["capsaicin-corpus -- fetch"])
        .ok_or_else(|| format!("{name} does not materialize the pinned sources"))?;
    let verify = first_run_line(&lines, &["capsaicin-corpus -- verify"])
        .ok_or_else(|| format!("{name} does not verify the sources against their pins"))?;
    let env = first_run_line(&lines, &[CORPUS_ENV])
        .ok_or_else(|| format!("{name} does not resolve the PDK variables from the manifest"))?;
    let compare = first_run_line(&lines, &[BSIM4_ORACLE_TEST, REQUIRE_PDK]).ok_or_else(|| {
        format!("{name} does not run `{BSIM4_ORACLE_TEST}` with {REQUIRE_PDK} set")
    })?;
    if verify < fetch {
        return Err(format!(
            "{name} verifies the sources at {}, before it materializes them at {}",
            lines[verify].at(),
            lines[fetch].at()
        ));
    }
    if compare < verify {
        return Err(format!(
            "{name} compares the pinned BSIM4 decks at {}, before the sources are verified at {}",
            lines[compare].at(),
            lines[verify].at()
        ));
    }
    if compare < env {
        return Err(format!(
            "{name} compares the pinned BSIM4 decks at {}, before the PDK variables are resolved at {}",
            lines[compare].at(),
            lines[env].at()
        ));
    }
    Ok(())
}

/// Checks that every `paths:` filter of a pull request or of a push to main
/// names each path in `required`, or names the first path a filter lacks: a
/// change to it would not run `runs`. An unfiltered trigger runs on every
/// change, so it needs no entry.
fn check_paths(name: &str, workflow: &Yaml, required: &[&str], runs: &str) -> Result<(), String> {
    for trigger in ["pull_request", "push"] {
        let filter = &workflow["on"][trigger]["paths"];
        if filter.is_badvalue() {
            continue;
        }
        let paths = strings(filter);
        for path in required {
            if !paths.contains(path) {
                return Err(format!(
                    "{name} filters {trigger} without `{path}`: a change to it would not run {runs}"
                ));
            }
        }
    }
    Ok(())
}

/// The corpus workflow, on every path that can move the pinned BSIM4
/// comparison.
fn check_corpus_paths(name: &str, workflow: &Yaml) -> Result<(), String> {
    check_paths(
        name,
        workflow,
        &CORPUS_BSIM4_PATHS,
        "the pinned BSIM4 comparison",
    )
}

/// The device-oracle workflow, on the oracle identification the harness
/// shares.
fn check_device_oracle_paths(name: &str, workflow: &Yaml) -> Result<(), String> {
    check_paths(
        name,
        workflow,
        &DEVICE_ORACLE_IDENTIFICATION,
        "the reference tables from the pinned ngspice",
    )
}

#[test]
fn runs_on_pull_requests_and_on_pushes_to_main() {
    for path in ON_PULL_REQUESTS_AND_PUSHES_TO_MAIN {
        let Some(workflow) = repo_workflow(path) else {
            continue;
        };
        let on = &workflow["on"];
        assert!(
            !on["pull_request"].is_badvalue(),
            "{path}: no pull_request trigger"
        );
        assert!(
            on["pull_request"].is_null(),
            "{path}: the pull_request trigger is filtered"
        );
        assert_eq!(
            strings(&on["push"]["branches"]),
            ["main"],
            "{path}: pushes are not limited to main"
        );
    }
}

#[test]
fn cancels_superseded_pull_request_runs_but_never_main() {
    for (path, expected) in CANCEL_IN_PROGRESS_BY_WORKFLOW {
        let Some(workflow) = repo_workflow(path) else {
            continue;
        };
        let concurrency = &workflow["concurrency"];
        assert!(
            concurrency["group"].as_str().is_some(),
            "{path}: no concurrency group"
        );
        assert_eq!(
            concurrency["cancel-in-progress"].as_str(),
            Some(expected),
            "{path}: cancel-in-progress must read `{expected}`, so that a run on main is never cancelled"
        );
    }
}

#[test]
fn checks_formatting() {
    let Some(workflow) = repo_workflow(WORKFLOW) else {
        return;
    };
    let fmt = &workflow["jobs"]["fmt"];
    assert!(runs(fmt, FMT), "no fmt check");
    assert!(
        runs(fmt, INSTALL_TOOLCHAIN),
        "fmt does not use the pinned toolchain"
    );
}

#[test]
fn lints_and_tests_on_both_architectures() {
    let Some(workflow) = repo_workflow(WORKFLOW) else {
        return;
    };
    for (job, command) in [("clippy", CLIPPY), ("test", TEST)] {
        let yaml = &workflow["jobs"][job];
        assert!(runs(yaml, command), "{job} does not run `{command}`");
        assert_eq!(
            yaml["runs-on"].as_str(),
            Some(MATRIX_RUNNER),
            "{job} does not run on its matrix"
        );
        assert!(
            runs(yaml, INSTALL_TOOLCHAIN),
            "{job} does not use the pinned toolchain"
        );
        let runners = strings(&yaml["strategy"]["matrix"]["os"]);
        assert_eq!(
            runners.len(),
            2,
            "{job} does not run on two architectures: {runners:?}"
        );
        assert!(
            runners.iter().any(|runner| runner.ends_with("-arm")),
            "{job} has no arm64 runner: {runners:?}"
        );
        assert!(
            runners.iter().any(|runner| !runner.ends_with("-arm")),
            "{job} has no x86-64 runner: {runners:?}"
        );
    }
}

#[test]
fn toolchain_is_stable_with_rustfmt_and_clippy() {
    let Some(toolchain) = repo_file(TOOLCHAIN) else {
        return;
    };
    let lines: Vec<&str> = toolchain.lines().map(str::trim).collect();
    assert!(
        lines.contains(&"channel = \"stable\""),
        "the toolchain is not pinned to stable: {toolchain}"
    );
    assert!(
        lines.contains(&"components = [\"rustfmt\", \"clippy\"]"),
        "rustfmt and clippy are not part of the pinned toolchain: {toolchain}"
    );
}

#[test]
fn workflows_pin_the_runner_and_the_checkout_action() {
    let Some(workflows) = workflows() else {
        return;
    };
    assert!(!workflows.is_empty(), "no workflow under {WORKFLOWS}");
    for (name, contents) in &workflows {
        let workflow = parse_workflow(name, contents).unwrap_or_else(|error| panic!("{error}"));
        if let Err(drift) = check_pins(name, contents, &workflow) {
            panic!("{drift}");
        }
    }
}

/// A workflow whose one job runs on the given `matrix.os` entry.
fn workflow_with_matrix(os: &str) -> String {
    [
        "jobs:",
        "  test:",
        "    runs-on: ${{ matrix.os }}",
        "    strategy:",
        "      matrix:",
        os,
        "    steps:",
        "      - uses: actions/checkout@v7",
        "",
    ]
    .join("\n")
}

/// The pin check on a workflow whose matrix is `os`.
fn matrix_pins(os: &str) -> Result<(), String> {
    let workflow = workflow_with_matrix(os);
    check_pins("ci.yml", &workflow, &fixture(&workflow))
}

#[test]
fn a_matrix_of_pinned_images_passes() {
    assert_eq!(
        matrix_pins("        os:\n          - ubuntu-24.04\n          - ubuntu-24.04-arm"),
        Ok(())
    );
}

/// The drift of a workflow that puts `image` in its matrix.
fn matrix_drift(image: &str) -> String {
    format!("ci.yml puts {image} in its matrix, not a pinned runner image")
}

#[test]
fn a_drifted_matrix_fails() {
    for drifted in [
        ["ubuntu-latest", "ubuntu-24.04-arm"],
        ["ubuntu-24.04", "ubuntu-latest"],
    ] {
        assert_eq!(
            matrix_pins(&format!("        os: [{}, {}]", drifted[0], drifted[1])),
            Err(matrix_drift("ubuntu-latest")),
            "{drifted:?}"
        );
    }
}

#[test]
fn a_trailing_nonbreaking_space_in_a_matrix_fails() {
    let matrix = "        os: [ubuntu-24.04, ubuntu-24.04-arm\u{a0}]";
    assert_eq!(
        matrix_pins(matrix),
        Err(matrix_drift("ubuntu-24.04-arm\u{a0}"))
    );
}

/// A full commit SHA, as the checkout action may be pinned by.
const CHECKOUT_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// A workflow whose one job checks out at `reference`, the text that follows
/// `actions/checkout@`.
fn workflow_with_checkout(reference: &str) -> String {
    let step = format!("      - uses: actions/checkout@{reference}");
    [
        "jobs:",
        "  test:",
        "    runs-on: ubuntu-24.04",
        "    steps:",
        step.as_str(),
        "",
    ]
    .join("\n")
}

/// The drift of a workflow that checks out at `reference`.
fn checkout_drift(reference: &str) -> String {
    format!(
        "ci.yml checks out with actions/checkout@{reference}, not @{CHECKOUT_MAJOR} or a commit SHA with a `# {CHECKOUT_MAJOR}` comment"
    )
}

/// The pin check on a workflow that checks out at `reference`.
fn checkout_pins(reference: &str) -> Result<(), String> {
    let workflow = workflow_with_checkout(reference);
    check_pins("ci.yml", &workflow, &fixture(&workflow))
}

#[test]
fn a_checkout_at_the_major_passes_by_tag_or_by_commented_commit() {
    for reference in [
        CHECKOUT_MAJOR.to_string(),
        format!("{CHECKOUT_MAJOR} # {CHECKOUT_MAJOR}.0.0"),
        format!("{CHECKOUT_COMMIT} # {CHECKOUT_MAJOR}"),
        format!("{CHECKOUT_COMMIT} # {CHECKOUT_MAJOR}.0.0"),
    ] {
        assert_eq!(checkout_pins(&reference), Ok(()), "{reference:?}");
    }
}

#[test]
fn a_checkout_at_a_commit_no_comment_places_in_the_major_fails() {
    for reference in [
        CHECKOUT_COMMIT.to_string(),
        // The comment names another major.
        format!("{CHECKOUT_COMMIT} # v6"),
        // No white space before `#`: YAML reads it as part of the reference.
        format!("{CHECKOUT_COMMIT}# {CHECKOUT_MAJOR}"),
        // A nonbreaking space is not YAML white space: it stays in the
        // reference, which then names no commit.
        format!("{CHECKOUT_COMMIT}\u{a0}# {CHECKOUT_MAJOR}"),
        format!("{CHECKOUT_COMMIT}\u{a0} # {CHECKOUT_MAJOR}"),
    ] {
        // YAML ends a value where its comment starts, at a `#` that follows
        // a space; what comes before is the reference.
        let read = reference.split(" # ").next().unwrap();
        assert_eq!(
            checkout_pins(&reference),
            Err(checkout_drift(read)),
            "{reference:?}"
        );
    }
}

#[test]
fn a_checkout_at_another_tag_or_another_ref_fails() {
    // The last is a short SHA, which no comment makes a commit SHA.
    for reference in ["v4", "main", "3d3c42e5aac5ba805825d # v7"] {
        let read = reference.split(" # ").next().unwrap();
        assert_eq!(
            checkout_pins(reference),
            Err(checkout_drift(read)),
            "{reference}"
        );
    }
}

#[test]
fn a_trailing_nonbreaking_space_on_a_checkout_pin_fails() {
    let reference = format!("{CHECKOUT_MAJOR}\u{a0}");
    assert_eq!(checkout_pins(&reference), Err(checkout_drift(&reference)));
}

#[test]
fn a_trailing_nonbreaking_space_on_a_runner_label_fails() {
    for runner in [X86_64_IMAGE, MATRIX_RUNNER] {
        let workflow = workflow_with_checkout(CHECKOUT_MAJOR)
            .replace("runs-on: ubuntu-24.04", &format!("runs-on: {runner}\u{a0}"));
        assert_eq!(
            check_pins("ci.yml", &workflow, &fixture(&workflow)),
            Err(format!(
                "ci.yml runs on {runner}\u{a0}, not a pinned runner image"
            )),
            "{runner}"
        );
    }
}

#[test]
fn device_oracle_takes_its_pdks_commit_from_the_oracle_pin() {
    let Some(workflow) = repo_workflow(DEVICE_ORACLE_WORKFLOW) else {
        return;
    };
    if let Err(drift) = check_pdks_pin(DEVICE_ORACLE_WORKFLOW, &workflow) {
        panic!("{drift}");
    }
}

#[test]
fn device_oracle_runs_on_a_change_to_the_oracle_identification_it_shares() {
    let Some(workflow) = repo_workflow(DEVICE_ORACLE_WORKFLOW) else {
        return;
    };
    if let Err(drift) = check_device_oracle_paths(DEVICE_ORACLE_WORKFLOW, &workflow) {
        panic!("{drift}");
    }
}

/// A workflow whose one job runs `steps`, each already indented for its
/// `steps:` block.
fn workflow_with_steps(steps: &[&str]) -> String {
    let mut workflow = String::from("jobs:\n  oracle:\n    runs-on: ubuntu-24.04\n    steps:\n");
    workflow.push_str(&steps.join("\n"));
    workflow.push('\n');
    workflow
}

/// A workflow whose one job runs `steps`, parsed.
fn workflow_from(steps: &[&str]) -> Yaml {
    fixture(&workflow_with_steps(steps))
}

/// The checkout that puts the pin in the job's working tree.
const CHECKOUT: &str = "      - uses: actions/checkout@v7";

/// The pdks commit read from the oracle pin, as the device-oracle workflow
/// reads it.
const PIN_READ: &str = concat!(
    "      - name: Read the pdks commit\n",
    "        run: |\n",
    "          ref=$(sed -n 's/^PDKS_REF=//p' tools/oracle/ngspice.lock)\n",
    "          echo \"PDKS_COMMIT=$ref\" >> \"$GITHUB_ENV\"",
);

/// The PDK install, cached and checked out by the pdks commit the job was
/// handed.
const PDK_INSTALL: &str = concat!(
    "      - name: Cache the PDK install\n",
    "        uses: actions/cache@v6\n",
    "        with:\n",
    "          path: .pdks\n",
    "          key: pdks-${{ env.PDKS_COMMIT }}\n",
    "      - name: Install the PDKs\n",
    "        run: git -C /tmp/pdks checkout \"$PDKS_COMMIT\"",
);

#[test]
fn a_pdks_commit_read_from_the_pin_passes() {
    assert_eq!(
        check_pdks_pin(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_from(&[CHECKOUT, PIN_READ, PDK_INSTALL])
        ),
        Ok(())
    );
}

#[test]
fn a_pdks_commit_written_in_the_workflow_fails() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let written = format!(
        "      - name: Hand the pdks commit to the job\n        run: echo \"PDKS_COMMIT={sha}\" >> \"$GITHUB_ENV\""
    );
    assert_eq!(
        check_pdks_pin(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_from(&[CHECKOUT, &written, PDK_INSTALL])
        ),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} writes the commit {sha}: the pdks commit is read from {ORACLE_PIN}"
        ))
    );
}

#[test]
fn a_pdks_commit_read_before_the_checkout_fails() {
    assert_eq!(
        check_pdks_pin(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_from(&[PIN_READ, CHECKOUT, PDK_INSTALL])
        ),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} reads the pdks commit at step 1, line 1, before its checkout at step 2: {ORACLE_PIN} is not there yet"
        ))
    );
}

#[test]
fn a_pdks_commit_handed_over_after_the_cache_fails() {
    assert_eq!(
        check_pdks_pin(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_from(&[CHECKOUT, PDK_INSTALL, PIN_READ])
        ),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} hands the pdks commit to the job at step 4, line 2, after the PDK install is cached at step 2"
        ))
    );
}

/// The oracle restored from the cache `oracle.yml` fills.
const CACHE_RESTORE: &str = concat!(
    "      - name: Restore the cached oracle\n",
    "        uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9\n",
    "        with:\n",
    "          path: ~/.cache/capsaicin/oracle\n",
    "          key: oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice') }}",
);

/// The pinned oracle, built on a cache miss and checked against the pin.
const PROVIDE_ORACLE: &str = concat!(
    "      - name: Provide the pinned oracle\n",
    "        run: tools/oracle/ngspice --version\n",
);

/// The probe values re-derived under the pinned oracle.
const PROBE_VALUES: &str = concat!(
    "      - name: Re-derive the expected values and compare\n",
    "        run: cargo test -p capsaicin-netlist --test probes -- --ignored\n",
    "        env:\n",
    "          CAPSAICIN_NGSPICE: ${{ github.workspace }}/tools/oracle/ngspice\n",
);

#[test]
fn no_workflow_runs_an_ngspice_that_is_not_the_pinned_oracle() {
    let Some(workflows) = workflows() else {
        return;
    };
    for (name, contents) in &workflows {
        let workflow = parse_workflow(name, contents).unwrap_or_else(|error| panic!("{error}"));
        if let Err(drift) = check_no_system_ngspice(name, &workflow) {
            panic!("{drift}");
        }
    }
}

#[test]
fn netlist_probe_values_are_rederived_under_the_pinned_oracle() {
    let Some(workflow) = repo_workflow(NETLIST_WORKFLOW) else {
        return;
    };
    if let Err(drift) = check_pinned_oracle_job(NETLIST_WORKFLOW, &workflow, NETLIST_PROBES) {
        panic!("{drift}");
    }
}

#[test]
fn a_job_on_the_pinned_oracle_passes() {
    let workflow = workflow_from(&[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, PROBE_VALUES]);
    assert_eq!(
        check_pinned_oracle_job(NETLIST_WORKFLOW, &workflow, NETLIST_PROBES),
        Ok(())
    );
    assert_eq!(check_no_system_ngspice(NETLIST_WORKFLOW, &workflow), Ok(()));
}

#[test]
fn an_ngspice_installed_with_apt_fails() {
    let install = concat!(
        "      - name: Install ngspice\n",
        "        run: sudo apt-get update && sudo apt-get install -y ngspice",
    );
    assert_eq!(
        check_no_system_ngspice(NETLIST_WORKFLOW, &workflow_from(&[CHECKOUT, install])),
        Err(format!(
            "{NETLIST_WORKFLOW} takes its ngspice from apt, not {ORACLE}: sudo apt-get update && sudo apt-get install -y ngspice"
        ))
    );
}

#[test]
fn an_ngspice_handed_over_by_name_fails() {
    let bare = concat!(
        "      - name: Re-derive the expected values and compare\n",
        "        run: cargo test -p capsaicin-netlist --test probes -- --ignored\n",
        "        env:\n",
        "          CAPSAICIN_NGSPICE: ngspice",
    );
    let workflow = workflow_from(&[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, bare]);
    assert_eq!(
        check_no_system_ngspice(NETLIST_WORKFLOW, &workflow),
        Err(format!(
            "{NETLIST_WORKFLOW} takes its ngspice from a name that is not {ORACLE}: CAPSAICIN_NGSPICE=ngspice"
        ))
    );
    assert_eq!(
        check_pinned_oracle_job(NETLIST_WORKFLOW, &workflow, NETLIST_PROBES),
        Err(format!(
            "{NETLIST_WORKFLOW} does not hand the command the pinned oracle"
        ))
    );
}

#[test]
fn an_oracle_cache_of_its_own_fails() {
    const OWN_KEY: &str = "oracle-${{ runner.os }}-${{ runner.arch }}-netlist";
    let own = CACHE_RESTORE.replace(
        &format!("key: {ORACLE_CACHE_KEY}"),
        &format!("key: {OWN_KEY}"),
    );
    assert_eq!(
        check_pinned_oracle_job(
            NETLIST_WORKFLOW,
            &workflow_from(&[CHECKOUT, &own, PROVIDE_ORACLE, PROBE_VALUES]),
            NETLIST_PROBES,
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} keys the oracle cache `{OWN_KEY}`, so it shares no build with oracle.yml: `{ORACLE_CACHE_KEY}`"
        ))
    );
}

#[test]
fn an_oracle_cache_restored_after_it_was_provided_fails() {
    assert_eq!(
        check_pinned_oracle_job(
            NETLIST_WORKFLOW,
            &workflow_from(&[CHECKOUT, PROVIDE_ORACLE, CACHE_RESTORE, PROBE_VALUES]),
            NETLIST_PROBES,
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} restores the oracle cache at step 3, after the pinned oracle is provided at step 2, line 1"
        ))
    );
}

#[test]
fn probe_values_rederived_before_the_oracle_was_provided_fail() {
    assert_eq!(
        check_pinned_oracle_job(
            NETLIST_WORKFLOW,
            &workflow_from(&[CHECKOUT, CACHE_RESTORE, PROBE_VALUES, PROVIDE_ORACLE]),
            NETLIST_PROBES,
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} provides the pinned oracle at step 4, line 1, after the command runs at step 3, line 1"
        ))
    );
}

/// The corpus steps the comparison of the pinned BSIM4 decks rests on, as the
/// corpus workflow writes them: the sources materialized and verified, then
/// the PDK variables resolved from them and the comparison required not to
/// skip.
const CORPUS_SOURCES: &str = concat!(
    "      - name: Materialize and verify the sources\n",
    "        run: |\n",
    "          cargo run -q -p capsaicin-corpus -- fetch --home \"$CAPSAICIN_CORPUS_HOME\"\n",
    "          cargo run -q -p capsaicin-corpus -- verify --home \"$CAPSAICIN_CORPUS_HOME\"\n",
);
const CORPUS_COMPARE: &str = concat!(
    "      - name: Compare the pinned BSIM4 decks against the oracle references\n",
    "        env:\n",
    "          CARGO_PROFILE_TEST_OPT_LEVEL: \"1\"\n",
    "        run: |\n",
    "          eval \"$(cargo run -q -p capsaicin-corpus -- env --home \"$CAPSAICIN_CORPUS_HOME\")\"\n",
    "          CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test -p capsaicin --test bsim4_oracle\n",
);

/// The corpus-job check on a workflow whose one job runs `steps`.
fn bsim4_job_of(steps: &[&str]) -> Result<(), String> {
    check_pinned_bsim4_job(CORPUS_WORKFLOW, &workflow_from(steps))
}

#[test]
fn corpus_compares_the_pinned_bsim4_decks_under_the_verified_pdks() {
    let Some(workflow) = repo_workflow(CORPUS_WORKFLOW) else {
        return;
    };
    for check in [check_pinned_bsim4_job, check_corpus_paths] {
        if let Err(drift) = check(CORPUS_WORKFLOW, &workflow) {
            panic!("{drift}");
        }
    }
}

#[test]
fn a_corpus_job_that_compares_the_pinned_bsim4_decks_passes() {
    assert_eq!(
        bsim4_job_of(&[CHECKOUT, CORPUS_SOURCES, CORPUS_COMPARE]),
        Ok(())
    );
}

#[test]
fn a_comparison_that_may_skip_fails() {
    let may_skip = CORPUS_COMPARE.replace("CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test", "cargo test");
    assert_eq!(
        bsim4_job_of(&[CHECKOUT, CORPUS_SOURCES, &may_skip]),
        Err(format!(
            "{CORPUS_WORKFLOW} does not run `{BSIM4_ORACLE_TEST}` with {REQUIRE_PDK} set"
        ))
    );
}

#[test]
fn a_comparison_without_the_resolved_pdks_fails() {
    let unresolved = CORPUS_COMPARE.replace(
        "          eval \"$(cargo run -q -p capsaicin-corpus -- env --home \"$CAPSAICIN_CORPUS_HOME\")\"\n",
        "",
    );
    assert_eq!(
        bsim4_job_of(&[CHECKOUT, CORPUS_SOURCES, &unresolved]),
        Err(format!(
            "{CORPUS_WORKFLOW} does not resolve the PDK variables from the manifest"
        ))
    );
}

#[test]
fn a_comparison_before_the_sources_are_verified_fails() {
    assert_eq!(
        bsim4_job_of(&[CHECKOUT, CORPUS_COMPARE, CORPUS_SOURCES]),
        Err(format!(
            "{CORPUS_WORKFLOW} compares the pinned BSIM4 decks at step 2, line 2, before the sources are verified at step 3, line 2"
        ))
    );
}

/// `CORPUS_SOURCES` with the verification before the materialization.
const CORPUS_SOURCES_SWAPPED: &str = concat!(
    "      - name: Materialize and verify the sources\n",
    "        run: |\n",
    "          cargo run -q -p capsaicin-corpus -- verify --home \"$CAPSAICIN_CORPUS_HOME\"\n",
    "          cargo run -q -p capsaicin-corpus -- fetch --home \"$CAPSAICIN_CORPUS_HOME\"\n",
);

#[test]
fn sources_verified_before_they_are_materialized_fail() {
    assert_eq!(
        bsim4_job_of(&[CHECKOUT, CORPUS_SOURCES_SWAPPED, CORPUS_COMPARE]),
        Err(format!(
            "{CORPUS_WORKFLOW} verifies the sources at step 2, line 1, before it materializes them at step 2, line 2"
        ))
    );
}

/// A `paths:` filter over `paths`, as a workflow writes it under a trigger.
fn paths_filter(paths: &[&str]) -> String {
    let mut filter = String::from("    paths:\n");
    for path in paths {
        filter.push_str(&format!("      - {path}\n"));
    }
    filter
}

/// A workflow whose pull requests, and its pushes to main when `push` is
/// `Some`, are filtered by `paths`, and whose one job checks out.
fn workflow_filtered_by(pull_request: &[&str], push: Option<&[&str]>) -> String {
    format!(
        "on:\n  pull_request:\n{}  push:\n    branches:\n      - main\n{}jobs:\n  oracle-gate:\n    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@v7\n",
        paths_filter(pull_request),
        push.map(paths_filter).unwrap_or_default(),
    )
}

#[test]
fn a_paths_filter_naming_the_bsim4_sources_passes() {
    let mut paths = vec!["corpus/**", "capsaicin-corpus/**", "tools/oracle/**"];
    paths.extend(CORPUS_BSIM4_PATHS);
    let workflow = fixture(&workflow_filtered_by(&paths, Some(&paths)));
    assert_eq!(check_corpus_paths(CORPUS_WORKFLOW, &workflow), Ok(()));
}

#[test]
fn an_unfiltered_push_needs_no_entry() {
    let mut paths = vec!["corpus/**"];
    paths.extend(CORPUS_BSIM4_PATHS);
    let workflow = fixture(&workflow_filtered_by(&paths, None));
    assert_eq!(check_corpus_paths(CORPUS_WORKFLOW, &workflow), Ok(()));
}

#[test]
fn a_paths_filter_that_omits_the_bsim4_sources_fails() {
    let mut complete = vec!["corpus/**"];
    complete.extend(CORPUS_BSIM4_PATHS);
    let lacking: Vec<&str> = complete
        .iter()
        .copied()
        .filter(|path| *path != "capsaicin/src/bsim4/**")
        .collect();
    let workflow = fixture(&workflow_filtered_by(&complete, Some(&lacking)));
    assert_eq!(
        check_corpus_paths(CORPUS_WORKFLOW, &workflow),
        Err(format!(
            "{CORPUS_WORKFLOW} filters push without `capsaicin/src/bsim4/**`: a change to it would not run the pinned BSIM4 comparison"
        ))
    );
}

#[test]
fn a_paths_filter_that_omits_the_shared_identification_fails() {
    let complete = ["device-oracle/**", "tools/oracle/ngspice"];
    let lacking = ["tools/oracle/ngspice"];
    let filtered = fixture(&workflow_filtered_by(&complete, Some(&complete)));
    let unshared = fixture(&workflow_filtered_by(&complete, Some(&lacking)));
    assert_eq!(
        check_device_oracle_paths(DEVICE_ORACLE_WORKFLOW, &filtered),
        Ok(())
    );
    assert_eq!(
        check_device_oracle_paths(DEVICE_ORACLE_WORKFLOW, &unshared),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} filters push without `device-oracle/**`: a change to it would not run the reference tables from the pinned ngspice"
        ))
    );
}

/// A merge queue runs a workflow's checks on the queue's candidate commit
/// through the `merge_group` event. A workflow that gates pull requests but
/// does not declare it never reports there, and a required check that never
/// reports stalls the queue.
#[test]
fn workflows_that_gate_pull_requests_also_gate_merge_groups() {
    let Some(workflows) = workflows() else {
        return;
    };
    for (name, contents) in &workflows {
        let workflow = parse_workflow(name, contents).unwrap_or_else(|error| panic!("{error}"));
        let on = &workflow["on"];
        if !on["pull_request"].is_badvalue() {
            assert!(
                !on["merge_group"].is_badvalue(),
                "{name} runs on pull requests but declares no merge_group trigger"
            );
        }
    }
}

#[test]
fn vendored_trees_hold_no_rust() {
    if !in_checkout() {
        eprintln!("skipping: the vendored trees belong to the repository, not the crate");
        return;
    }
    let output = Command::new("git")
        .current_dir(repo_root())
        .args(["ls-files", "-z", "--"])
        .args(VENDORED_TREES)
        .output()
        .expect("failed to run git");
    assert!(
        output.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tracked = String::from_utf8(output.stdout).expect("git ls-files printed non-UTF-8 paths");
    let rust: Vec<&str> = tracked
        .split('\0')
        .filter(|path| path.ends_with(".rs") || path.ends_with("Cargo.toml"))
        .collect();
    assert!(
        rust.is_empty(),
        "nothing formats, lints or tests Rust under a vendored tree: {rust:?}"
    );
}

const ORACLE_MODELS: &str = "tools/oracle/osdi";
const ORACLE_MODELS_TEST: &str = "tools/oracle/test-osdi.sh";

/// Checks that the job of `oracle.yml` that runs the PSP and BSIM-CMG decks
/// waits for the oracle job and shares its cached build, provides the pinned
/// oracle and then its models, and only then runs the deck tests, on the
/// x86-64 image alone, or names the first line that drifts.
fn check_models_job(name: &str, job: &Yaml) -> Result<(), String> {
    let steps = job_steps(job);
    let lines = run_lines(&steps);
    if strings(&job["needs"]) != ["oracle"] {
        return Err(format!(
            "{name} does not wait for the oracle job, so it shares none of its build"
        ));
    }
    if job["runs-on"].as_str() != Some(X86_64_IMAGE) {
        return Err(format!(
            "{name} runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary"
        ));
    }
    let key = oracle_cache_step(name, &steps, "the oracle job")?;
    let provide = first_run_line(&lines, &[ORACLE, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned oracle"))?;
    let models = first_run_line(&lines, &[ORACLE_MODELS, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned models"))?;
    let run = first_run_line(&lines, &[ORACLE_MODELS_TEST])
        .ok_or_else(|| format!("{name} does not run the deck tests"))?;
    if key > lines[provide].step {
        return Err(format!(
            "{name} restores the oracle cache at step {}, after the pinned oracle is provided at {}",
            key + 1,
            lines[provide].at()
        ));
    }
    if provide > models {
        return Err(format!(
            "{name} provides the models at {}, before the oracle is provided at {}",
            lines[models].at(),
            lines[provide].at()
        ));
    }
    if models > run {
        return Err(format!(
            "{name} runs the deck tests at {}, before the models are provided at {}",
            lines[run].at(),
            lines[models].at()
        ));
    }
    Ok(())
}

#[test]
fn psp_and_bsimcmg_decks_run_under_the_pinned_oracle_and_its_models() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let models = &workflow["jobs"][MODELS_JOB];
    assert!(
        !models.is_badvalue(),
        "{ORACLE_WORKFLOW} has no {MODELS_JOB} job"
    );
    if let Err(drift) = check_models_job(ORACLE_WORKFLOW, models) {
        panic!("{drift}");
    }
}

/// The models job of `oracle.yml` as it opens: waiting for the oracle job,
/// on the x86-64 image.
const MODELS_HEADER: &str = "    needs: oracle\n    runs-on: ubuntu-24.04\n";

/// The pinned PSP and BSIM-CMG models, compiled and verified.
const PROVIDE_MODELS: &str = concat!(
    "      - name: Provide the pinned PSP and BSIM-CMG models\n",
    "        run: tools/oracle/osdi --version\n",
);

/// The two decks run through the oracle against their expected files.
const MODELS_DECKS: &str = concat!(
    "      - name: Run the PSP and BSIM-CMG decks against their expected files\n",
    "        run: tools/oracle/test-osdi.sh\n",
);

/// The models job of `oracle.yml`, with the given opening lines and `steps`,
/// each step already indented for its `steps:` block.
fn models_job(header: &str, steps: &[&str]) -> String {
    let mut job = String::from(header);
    job.push_str("    steps:\n");
    job.push_str(&steps.join("\n"));
    job.push('\n');
    job
}

/// The steps the deck tests rest on: the cache restored, the oracle and then
/// its models provided.
const DECK_STEPS: [&str; 5] = [
    CHECKOUT,
    CACHE_RESTORE,
    PROVIDE_ORACLE,
    PROVIDE_MODELS,
    MODELS_DECKS,
];

/// The models-job check on a job that opens with `header` and runs `steps`.
fn deck_job_of(header: &str, steps: &[&str]) -> Result<(), String> {
    check_models_job(ORACLE_WORKFLOW, &fixture(&models_job(header, steps)))
}

#[test]
fn a_deck_job_on_the_pinned_oracle_and_its_models_passes() {
    assert_eq!(deck_job_of(MODELS_HEADER, &DECK_STEPS), Ok(()));
}

#[test]
fn a_deck_job_that_does_not_wait_for_the_oracle_fails() {
    assert_eq!(
        deck_job_of("    runs-on: ubuntu-24.04\n", &DECK_STEPS),
        Err(format!(
            "{ORACLE_WORKFLOW} does not wait for the oracle job, so it shares none of its build"
        ))
    );
}

#[test]
fn a_deck_job_on_an_arm64_runner_fails() {
    assert_eq!(
        deck_job_of(
            "    needs: oracle\n    runs-on: ubuntu-24.04-arm\n",
            &DECK_STEPS
        ),
        Err(format!(
            "{ORACLE_WORKFLOW} runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary"
        ))
    );
}

#[test]
fn a_deck_job_with_an_oracle_cache_of_its_own_fails() {
    const OWN_KEY: &str = "oracle-${{ runner.os }}-${{ runner.arch }}-models";
    let own = CACHE_RESTORE.replace(
        &format!("key: {ORACLE_CACHE_KEY}"),
        &format!("key: {OWN_KEY}"),
    );
    assert_eq!(
        deck_job_of(
            MODELS_HEADER,
            &[CHECKOUT, &own, PROVIDE_ORACLE, PROVIDE_MODELS, MODELS_DECKS],
        ),
        Err(format!(
            "{ORACLE_WORKFLOW} keys the oracle cache `{OWN_KEY}`, so it shares no build with the oracle job: `{ORACLE_CACHE_KEY}`"
        ))
    );
}

#[test]
fn deck_tests_run_before_the_models_are_provided_fail() {
    assert_eq!(
        deck_job_of(
            MODELS_HEADER,
            &[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, MODELS_DECKS, PROVIDE_MODELS],
        ),
        Err(format!(
            "{ORACLE_WORKFLOW} runs the deck tests at step 4, line 1, before the models are provided at step 5, line 1"
        ))
    );
}
