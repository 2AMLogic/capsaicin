//! The contract of `.github/workflows/ci.yml` and `rust-toolchain.toml`, the
//! trigger `.github/workflows/licence.yml` and `.github/workflows/oracle.yml`
//! share with `ci.yml`, and the `cancel-in-progress` line `oracle.yml` shares
//! with it.
//!
//! The workflow is the gate every change passes through, so its contract is
//! pinned here and checked by the test step it defines, on every architecture
//! in its matrix. The licence gate and the oracle run on the same events, so
//! the trigger test holds all three workflows to them. A run on main is never
//! cancelled, so the cancellation test holds `ci.yml` and the oracle to that.
//! Every workflow under `.github/workflows/` also pins the same runner image
//! and `actions/checkout` major. These files belong to the repository, not to
//! the crate: a packaged crate carries this test without them, and the tests
//! then skip.
//!
//! The clippy and test commands enable the `faer` feature of `capsaicin`,
//! which is off by default (`capsaicin/Cargo.toml`). Cargo skips a target
//! whose `required-features` are not met, and compiles a `cfg`-gated test
//! away, without a failure either way, so without the flag the `faer` tests,
//! the `faer` half of `solver_alloc.rs` and the `solver` benchmark would
//! leave CI silently. The two commands are pinned with their flag.
//!
//! The benchmarks have their own workflow, `bench.yml`, which runs the
//! command `docs/benchmarks.md` documents, and the one test that launches a
//! bench target, which the `cargo test` job leaves ignored.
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
//! comparison, and to the oracle identification `capsaicin-corpus` links to
//! find the oracle its `run` and `size` commands report under.
//!
//! The trigger and cancellation contracts name their workflows one at a time
//! rather than walking `.github/workflows/`. A walk needs a table of expected
//! values that reconciles the per-workflow exceptions: `licence.yml` cancels
//! any run off main, and `spec-route-gate.yml` is `pull_request:`-only on
//! purpose. Until that table exists, a new workflow file is pinned only once it
//! is named here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Trees vendored from other projects. They are not workspace members, so no
/// cargo command reads them. `vendored_trees_hold_no_rust` keeps them free of
/// Rust source and Cargo manifests, which keeps that true.
const VENDORED_TREES: [&str; 4] = [".loom", ".claude", ".codex", ".agents"];

const WORKFLOW: &str = ".github/workflows/ci.yml";
const LICENCE_WORKFLOW: &str = ".github/workflows/licence.yml";
const ORACLE_WORKFLOW: &str = ".github/workflows/oracle.yml";
const DEVICE_ORACLE_WORKFLOW: &str = ".github/workflows/device-oracle.yml";
const BENCH_WORKFLOW: &str = ".github/workflows/bench.yml";
const BENCHMARKS_DOC: &str = "docs/benchmarks.md";
const REPLAY_TEST: &str = "run: cargo test -p capsaicin-criterion --test replay -- --ignored";
const NETLIST_WORKFLOW: &str = ".github/workflows/netlist.yml";
const CORPUS_WORKFLOW: &str = ".github/workflows/corpus.yml";
const WORKFLOWS: &str = ".github/workflows";
/// The one file that names the pdks commit the oracle, and the device-oracle
/// workflow's PDK install, are built from.
const ORACLE_PIN: &str = "tools/oracle/ngspice.lock";
/// The wrapper every workflow runs the oracle through.
const ORACLE: &str = "tools/oracle/ngspice";
/// Where `oracle.yml` caches the oracle build and the key it saves it under,
/// which a workflow must share to reuse the build rather than repeat it.
const ORACLE_CACHE_PATH: &str = "path: ~/.cache/capsaicin/oracle";
const ORACLE_CACHE_KEY: &str = "key: oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice') }}";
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
/// `capsaicin-bench` and `capsaicin-profile`, and that `capsaicin-corpus`
/// links to find the oracle its `run` and `size` commands report under. The
/// device-oracle and corpus workflows are filtered by paths, so each of
/// their filters must name it: a change to it moves which simulator the
/// reference tables come from and what those commands report.
const DEVICE_ORACLE_IDENTIFICATION: [&str; 1] = ["device-oracle/**"];
const TOOLCHAIN: &str = "rust-toolchain.toml";
const WORKSPACE: &str = "Cargo.toml";

const ON_PULL_REQUESTS_AND_PUSHES_TO_MAIN: [&str; 3] =
    [WORKFLOW, LICENCE_WORKFLOW, ORACLE_WORKFLOW];

/// The line that cancels a superseded pull-request run and never a run on
/// main, as `ci.yml` and `oracle.yml` write it. `licence.yml` words it
/// differently, so it is not pinned here.
const CANCEL_PULL_REQUEST_RUNS_ONLY: &str =
    "cancel-in-progress: ${{ github.event_name == 'pull_request' }}";

/// The workflows whose cancellation is pinned, each with the
/// `cancel-in-progress` line it must carry.
const CANCEL_IN_PROGRESS_BY_WORKFLOW: [(&str, &str); 2] = [
    (WORKFLOW, CANCEL_PULL_REQUEST_RUNS_ONLY),
    (ORACLE_WORKFLOW, CANCEL_PULL_REQUEST_RUNS_ONLY),
];

/// The runner images a workflow may pin, and the `actions/checkout` major it
/// uses. `CONTRIBUTING.md` records the choice.
const RUNNER_IMAGES: [&str; 2] = ["ubuntu-24.04", "ubuntu-24.04-arm"];
const CHECKOUT_MAJOR: &str = "v7";

const FMT: &str = "cargo fmt --all --check";
const CLIPPY: &str =
    "cargo clippy --workspace --all-targets --features capsaicin/faer -- -D warnings";
const TEST: &str = "cargo test --workspace --features capsaicin/faer";

const INSTALL_TOOLCHAIN: &str = "run: rustup toolchain install";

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

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// The lines under the first line whose trimmed text is `key`, up to the next
/// line indented no deeper than it.
fn block<'a>(lines: &[&'a str], key: &str) -> Vec<&'a str> {
    let start = lines
        .iter()
        .position(|line| line.trim() == key)
        .unwrap_or_else(|| panic!("no {key} line"));
    let depth = indent(lines[start]);
    lines[start + 1..]
        .iter()
        .copied()
        .take_while(|line| line.trim().is_empty() || indent(line) > depth)
        .collect()
}

fn has(lines: &[&str], text: &str) -> bool {
    lines.iter().any(|line| line.trim() == text)
}

/// [`block`] as an `Option`: `None` when no line's trimmed text is `key`.
fn maybe_block<'a>(lines: &[&'a str], key: &str) -> Option<Vec<&'a str>> {
    lines
        .iter()
        .any(|line| line.trim() == key)
        .then(|| block(lines, key))
}

/// The branches a `push:` block is limited to, from either spelling of its
/// list: `branches: [main]` on one line, or `branches:` over `- main` items.
/// An unfiltered `push:` has none.
fn push_branches(push: &[&str]) -> Vec<String> {
    let Some(branches) = push
        .iter()
        .position(|line| line.trim().starts_with("branches:"))
    else {
        return Vec::new();
    };
    let inline = push[branches].trim()["branches:".len()..].trim();
    let depth = indent(push[branches]);
    let items: Vec<&str> = if inline.is_empty() {
        push[branches + 1..]
            .iter()
            .take_while(|line| line.trim().starts_with("- ") && indent(line) > depth)
            .map(|line| line.trim()["- ".len()..].trim())
            .collect()
    } else {
        inline
            .trim_matches(['[', ']'])
            .split(',')
            .map(str::trim)
            .filter(|branch| !branch.is_empty())
            .collect()
    };
    items
        .iter()
        .map(|branch| branch.trim_matches(['"', '\'']).to_string())
        .collect()
}

/// The runner list of a job's `matrix.os`.
fn matrix_os(job: &[&str]) -> Vec<String> {
    let line = block(job, "matrix:")
        .into_iter()
        .find(|line| line.trim().starts_with("os:"))
        .expect("an os list in the matrix");
    line.trim()
        .trim_start_matches("os:")
        .trim()
        .trim_matches(['[', ']'])
        .split(',')
        .map(|runner| runner.trim().trim_matches(['"', '\'']).to_string())
        .collect()
}

/// `text` without the spaces and tabs at either end. Only those two are
/// white space in YAML, so a nonbreaking space stays: it is part of the value
/// a line asks for.
fn trim_yaml_white(text: &str) -> &str {
    text.trim_matches([' ', '\t'])
}

/// The items of the block sequence under `os`, a line with nothing after its
/// colon: the `- ` lines that follow, indented no less than it, up to the
/// first line that is neither one nor blank or a comment. A line indented
/// deeper than the item above it continues that item's plain scalar, as YAML
/// folds it, so its text joins the item after a space: a continuation the
/// guard cannot read as an image is then reported, not skipped.
fn block_sequence(lines: &[&str], os: usize) -> Vec<String> {
    let depth = indent(lines[os]);
    let mut items: Vec<(usize, String)> = Vec::new();
    for line in &lines[os + 1..] {
        let text = trim_yaml_white(line);
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if indent(line) >= depth && text.starts_with("- ") {
            items.push((indent(line), text["- ".len()..].to_string()));
        } else if let Some((_, item)) = items.last_mut().filter(|(at, _)| indent(line) > *at) {
            item.push(' ');
            item.push_str(text);
        } else {
            break;
        }
    }
    items
        .into_iter()
        .map(|(_, item)| trim_yaml_white(&item).to_string())
        .collect()
}

/// Checks that a workflow pins its runner image and its `actions/checkout`
/// major as `CONTRIBUTING.md` records, or names the first pin that drifts.
fn check_pins(name: &str, contents: &str) -> Result<(), String> {
    let lines: Vec<&str> = contents.lines().collect();
    let mut pins = 0;
    for (index, line) in lines.iter().enumerate() {
        // A step's first key carries the list dash; later keys do not.
        let line = trim_yaml_white(line);
        let line = line.strip_prefix("- ").unwrap_or(line);
        if let Some(runner) = line.strip_prefix("runs-on:") {
            pins += 1;
            let runner = trim_yaml_white(runner);
            if !(RUNNER_IMAGES.contains(&runner) || runner == "${{ matrix.os }}") {
                return Err(format!(
                    "{name} runs on {runner}, not a pinned runner image"
                ));
            }
        } else if let Some(matrix) = line.strip_prefix("os:") {
            pins += 1;
            // Inline, the images follow the colon; as a block sequence, the
            // line is bare and they are the items below it.
            let images: Vec<String> = if trim_yaml_white(matrix).is_empty() {
                block_sequence(&lines, index)
            } else {
                trim_yaml_white(matrix)
                    .trim_matches(['[', ']'])
                    .split(',')
                    .map(trim_yaml_white)
                    .filter(|image| !image.is_empty())
                    .map(str::to_string)
                    .collect()
            };
            for image in images {
                if !RUNNER_IMAGES.contains(&image.as_str()) {
                    return Err(format!(
                        "{name} puts {image} in its matrix, not a pinned runner image"
                    ));
                }
            }
        } else if let Some(reference) = line.strip_prefix("uses: actions/checkout@") {
            pins += 1;
            if !checkout_at_major(reference) {
                return Err(format!(
                    "{name} checks out with actions/checkout@{reference}, not @{CHECKOUT_MAJOR} or a commit SHA with a `# {CHECKOUT_MAJOR}` comment"
                ));
            }
        }
    }
    if pins == 0 {
        return Err(format!(
            "{name} pins neither a runner nor the checkout action"
        ));
    }
    Ok(())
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

/// A `uses:` reference with its YAML comment split off: a `#` that follows
/// a space or tab starts one, and YAML reads nothing after it. Only those
/// two count as white space, as in YAML: a nonbreaking space is part of the
/// reference.
fn split_off_comment(reference: &str) -> (&str, Option<&str>) {
    let comment = reference
        .match_indices('#')
        .find_map(|(at, _)| reference[..at].ends_with([' ', '\t']).then_some(at));
    let Some(comment) = comment else {
        return (reference, None);
    };
    (
        reference[..comment].trim_end_matches([' ', '\t']),
        Some(reference[comment + 1..].trim()),
    )
}

/// Whether the text that follows `actions/checkout@` pins the major as
/// `CONTRIBUTING.md` records: by its tag, or by a full commit SHA that a
/// trailing comment places in the major.
fn checkout_at_major(reference: &str) -> bool {
    let (reference, comment) = split_off_comment(reference);
    reference == CHECKOUT_MAJOR
        || (is_commit_sha(reference) && comment.is_some_and(names_checkout_major))
}

/// The 40-hexadecimal-digit runs of a line: full commit SHAs.
fn commit_shas(line: &str) -> Vec<&str> {
    line.split(|c: char| !c.is_ascii_hexdigit())
        .filter(|run| run.len() == 40)
        .collect()
}

/// The first line that is not a comment and carries every one of `texts`.
fn first_line_with(lines: &[&str], texts: &[&str]) -> Option<usize> {
    lines.iter().position(|line| {
        let text = line.trim();
        !text.starts_with('#') && texts.iter().all(|needle| text.contains(needle))
    })
}

/// Checks that the device-oracle workflow reads the pdks commit it installs
/// the PDK model files at from the oracle pin and writes none itself, or
/// names the first line that drifts.
fn check_pdks_pin(name: &str, contents: &str) -> Result<(), String> {
    let lines: Vec<&str> = contents.lines().collect();
    for line in &lines {
        let text = line.trim().trim_start_matches("- ");
        for sha in commit_shas(text) {
            // An action is pinned by the commit it is used at; that is the
            // one commit a workflow may write.
            if !text.starts_with("uses:") {
                return Err(format!(
                    "{name} writes the commit {sha}: the pdks commit is read from {ORACLE_PIN}"
                ));
            }
        }
    }
    let line = |texts: &[&str], drift: &str| {
        first_line_with(&lines, texts).ok_or_else(|| format!("{name} {drift}"))
    };
    let checkout = line(&["uses: actions/checkout@"], "does not check out")?;
    let pin = line(
        &["PDKS_REF", ORACLE_PIN],
        &format!("reads no PDKS_REF from {ORACLE_PIN}"),
    )?;
    let export = line(
        &["PDKS_COMMIT=", ">> \"$GITHUB_ENV\""],
        "does not hand the pdks commit to the job",
    )?;
    let cache = line(&["path: .pdks"], "caches no PDK install")?;
    line(
        &["key: pdks-${{ env.PDKS_COMMIT }}"],
        "does not key the PDK install on the pdks commit",
    )?;
    line(
        &["checkout \"$PDKS_COMMIT\""],
        "does not check out the pdks commit",
    )?;
    if pin < checkout {
        return Err(format!(
            "{name} reads the pdks commit on line {}, before its checkout on line {}: {ORACLE_PIN} is not there yet",
            pin + 1,
            checkout + 1
        ));
    }
    if export > cache {
        return Err(format!(
            "{name} hands the pdks commit to the job on line {}, after the PDK install is cached on line {}",
            export + 1,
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
fn check_no_system_ngspice(name: &str, contents: &str) -> Result<(), String> {
    for line in contents.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        let installs = runs_apt(line) && line.contains("ngspice");
        let names_another =
            (line.contains("NGSPICE:") || line.contains("NGSPICE=")) && !line.contains(ORACLE);
        if installs || names_another {
            let source = if installs {
                format!("apt, not {ORACLE}")
            } else {
                format!("a name that is not {ORACLE}")
            };
            return Err(format!("{name} takes its ngspice from {source}: {line}"));
        }
    }
    Ok(())
}

/// Checks that a workflow restores the oracle from the cache `oracle.yml`
/// fills, provides the pinned oracle, and only then runs `command` under a
/// `CAPSAICIN_NGSPICE` that names the wrapper, or names the first line that
/// drifts.
fn check_pinned_oracle_job(name: &str, contents: &str, command: &str) -> Result<(), String> {
    let lines: Vec<&str> = contents.lines().collect();
    let line = |texts: &[&str], drift: &str| {
        first_line_with(&lines, texts).ok_or_else(|| format!("{name} {drift}"))
    };
    line(&[ORACLE_CACHE_PATH], "does not restore the oracle cache")?;
    let key = line(&["key: oracle-"], "keys no oracle cache")?;
    if lines[key].trim() != ORACLE_CACHE_KEY {
        return Err(format!(
            "{name} keys the oracle cache `{}`, so it shares no build with oracle.yml: `{ORACLE_CACHE_KEY}`",
            lines[key].trim()
        ));
    }
    let provide = line(&[ORACLE, "--version"], "does not provide the pinned oracle")?;
    let run = line(&[command], "does not run `{command}`")?;
    line(
        &["CAPSAICIN_NGSPICE:", ORACLE],
        "does not hand the command the pinned oracle",
    )?;
    if provide > run {
        return Err(format!(
            "{name} provides the pinned oracle on line {}, after the command runs on line {}",
            provide + 1,
            run + 1
        ));
    }
    if key > provide {
        return Err(format!(
            "{name} restores the oracle cache on line {}, after the pinned oracle is provided on line {}",
            key + 1,
            provide + 1
        ));
    }
    Ok(())
}

/// Checks that the corpus workflow materializes and verifies the sources the
/// manifest pins, then compares the pinned BSIM4 decks under the PDK
/// variables resolved from them and required not to skip, or names the first
/// line that drifts.
fn check_pinned_bsim4_job(name: &str, contents: &str) -> Result<(), String> {
    let lines: Vec<&str> = contents.lines().collect();
    let line = |texts: &[&str], drift: &str| {
        first_line_with(&lines, texts).ok_or_else(|| format!("{name} {drift}"))
    };
    let fetch = line(
        &["capsaicin-corpus -- fetch"],
        "does not materialize the pinned sources",
    )?;
    let verify = line(
        &["capsaicin-corpus -- verify"],
        "does not verify the sources against their pins",
    )?;
    let env = line(
        &[CORPUS_ENV],
        "does not resolve the PDK variables from the manifest",
    )?;
    let compare = line(
        &[BSIM4_ORACLE_TEST, REQUIRE_PDK],
        &format!("does not run `{BSIM4_ORACLE_TEST}` with {REQUIRE_PDK} set"),
    )?;
    if verify < fetch {
        return Err(format!(
            "{name} verifies the sources on line {}, before it materializes them on line {}",
            verify + 1,
            fetch + 1
        ));
    }
    if compare < verify {
        return Err(format!(
            "{name} compares the pinned BSIM4 decks on line {}, before the sources are verified on line {}",
            compare + 1,
            verify + 1
        ));
    }
    if compare < env {
        return Err(format!(
            "{name} compares the pinned BSIM4 decks on line {}, before the PDK variables are resolved on line {}",
            compare + 1,
            env + 1
        ));
    }
    Ok(())
}

/// Checks that every `paths:` filter of a pull request or of a push to main
/// names each path in `required`, or names the first path a filter lacks: a
/// change to it would not run `runs`. An unfiltered trigger runs on every
/// change, so it needs no entry.
fn check_paths(name: &str, contents: &str, required: &[&str], runs: &str) -> Result<(), String> {
    let lines: Vec<&str> = contents.lines().collect();
    let on = block(&lines, "on:");
    for trigger in ["pull_request:", "push:"] {
        let Some(paths) = maybe_block(&on, trigger).and_then(|t| maybe_block(&t, "paths:")) else {
            continue;
        };
        for path in required {
            if !has(&paths, &format!("- {path}")) {
                return Err(format!(
                    "{name} filters {trigger} without `{path}`: a change to it would not run {runs}"
                ));
            }
        }
    }
    Ok(())
}

/// The corpus workflow, on every path that can move the pinned BSIM4
/// comparison and on the oracle identification its crate links.
fn check_corpus_paths(name: &str, contents: &str) -> Result<(), String> {
    check_paths(
        name,
        contents,
        &CORPUS_BSIM4_PATHS,
        "the pinned BSIM4 comparison",
    )?;
    check_paths(
        name,
        contents,
        &DEVICE_ORACLE_IDENTIFICATION,
        "the CI-gate decks under the oracle",
    )
}

/// The device-oracle workflow, on the oracle identification the harness
/// shares.
fn check_device_oracle_paths(name: &str, contents: &str) -> Result<(), String> {
    check_paths(
        name,
        contents,
        &DEVICE_ORACLE_IDENTIFICATION,
        "the reference tables from the pinned ngspice",
    )
}

/// The same `matrix.os` over two images, as an inline list, a block sequence,
/// and a block sequence indented level with its `os:` key, which YAML allows.
fn matrix_forms(first: &str, last: &str) -> [String; 3] {
    [
        format!("        os: [{first}, {last}]"),
        format!("        os:\n          - {first}\n          - {last}"),
        format!("        os:\n        - {first}\n        - {last}"),
    ]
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

#[test]
fn runs_on_pull_requests_and_on_pushes_to_main() {
    for path in ON_PULL_REQUESTS_AND_PUSHES_TO_MAIN {
        let Some(workflow) = repo_file(path) else {
            continue;
        };
        let lines: Vec<&str> = workflow.lines().collect();
        let on = block(&lines, "on:");
        assert!(has(&on, "pull_request:"), "{path}: no pull_request trigger");
        assert!(
            block(&on, "pull_request:")
                .iter()
                .all(|line| line.trim().is_empty()),
            "{path}: the pull_request trigger is filtered"
        );
        let push = block(&on, "push:");
        assert_eq!(
            push_branches(&push),
            ["main"],
            "{path}: pushes are not limited to main"
        );
    }
}

#[test]
fn cancels_superseded_pull_request_runs_but_never_main() {
    for (path, expected) in CANCEL_IN_PROGRESS_BY_WORKFLOW {
        let Some(workflow) = repo_file(path) else {
            continue;
        };
        let lines: Vec<&str> = workflow.lines().collect();
        let concurrency = block(&lines, "concurrency:");
        assert!(
            concurrency
                .iter()
                .any(|line| line.trim().starts_with("group:")),
            "{path}: no concurrency group"
        );
        assert!(
            has(&concurrency, expected),
            "{path}: cancel-in-progress must read `{expected}`, so that a run on main is never cancelled"
        );
    }
}

#[test]
fn checks_formatting() {
    let Some(workflow) = repo_file(WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let fmt = block(&lines, "fmt:");
    assert!(has(&fmt, &format!("run: {FMT}")), "no fmt check");
    assert!(
        has(&fmt, INSTALL_TOOLCHAIN),
        "fmt does not use the pinned toolchain"
    );
}

#[test]
fn lints_and_tests_on_both_architectures() {
    let Some(workflow) = repo_file(WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    for (job, command) in [("clippy:", CLIPPY), ("test:", TEST)] {
        let job_lines = block(&lines, job);
        assert!(
            has(&job_lines, &format!("run: {command}")),
            "{job} does not run `{command}`"
        );
        assert!(
            has(&job_lines, "runs-on: ${{ matrix.os }}"),
            "{job} does not run on its matrix"
        );
        assert!(
            has(&job_lines, INSTALL_TOOLCHAIN),
            "{job} does not use the pinned toolchain"
        );
        let runners = matrix_os(&job_lines);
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
        if let Err(drift) = check_pins(name, contents) {
            panic!("{drift}");
        }
    }
}

#[test]
fn a_block_sequence_matrix_of_pinned_images_passes() {
    for matrix in matrix_forms("ubuntu-24.04", "ubuntu-24.04-arm") {
        assert_eq!(check_pins("ci.yml", &workflow_with_matrix(&matrix)), Ok(()));
    }
}

#[test]
fn a_drifted_block_sequence_matrix_fails_as_an_inline_one_does() {
    for drifted in [
        ["ubuntu-latest", "ubuntu-24.04-arm"],
        ["ubuntu-24.04", "ubuntu-latest"],
    ] {
        for matrix in matrix_forms(drifted[0], drifted[1]) {
            assert_eq!(
                check_pins("ci.yml", &workflow_with_matrix(&matrix)),
                Err(
                    "ci.yml puts ubuntu-latest in its matrix, not a pinned runner image"
                        .to_string()
                ),
                "{matrix:?}"
            );
        }
    }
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

#[test]
fn a_checkout_at_the_major_passes_by_tag_or_by_commented_commit() {
    for reference in [
        CHECKOUT_MAJOR.to_string(),
        format!("{CHECKOUT_MAJOR} # {CHECKOUT_MAJOR}.0.0"),
        format!("{CHECKOUT_COMMIT} # {CHECKOUT_MAJOR}"),
        format!("{CHECKOUT_COMMIT} # {CHECKOUT_MAJOR}.0.0"),
    ] {
        assert_eq!(
            check_pins("ci.yml", &workflow_with_checkout(&reference)),
            Ok(()),
            "{reference}"
        );
    }
}

#[test]
fn a_checkout_at_a_commit_no_comment_places_in_the_major_fails() {
    for reference in [
        CHECKOUT_COMMIT.to_string(),
        format!("{CHECKOUT_COMMIT} # v6"),
        format!("{CHECKOUT_COMMIT}# {CHECKOUT_MAJOR}"),
        // A nonbreaking space is not YAML white space: it stays in the
        // reference, which then names no commit.
        format!("{CHECKOUT_COMMIT}\u{a0}# {CHECKOUT_MAJOR}"),
        format!("{CHECKOUT_COMMIT}\u{a0} # {CHECKOUT_MAJOR}"),
    ] {
        assert_eq!(
            check_pins("ci.yml", &workflow_with_checkout(&reference)),
            Err(checkout_drift(&reference)),
            "{reference}"
        );
    }
}

#[test]
fn a_checkout_at_another_tag_or_another_ref_fails() {
    for reference in ["v4", "main", "3d3c42e5aac5ba805825d # v7"] {
        assert_eq!(
            check_pins("ci.yml", &workflow_with_checkout(reference)),
            Err(checkout_drift(reference)),
            "{reference}"
        );
    }
}

#[test]
fn a_trailing_nonbreaking_space_on_a_checkout_pin_fails() {
    let reference = format!("{CHECKOUT_MAJOR}\u{a0}");
    assert_eq!(
        check_pins("ci.yml", &workflow_with_checkout(&reference)),
        Err(checkout_drift(&reference))
    );
}

#[test]
fn a_trailing_nonbreaking_space_on_a_runner_label_fails() {
    for runner in ["ubuntu-24.04", "${{ matrix.os }}"] {
        let workflow = workflow_with_checkout(CHECKOUT_MAJOR)
            .replace("runs-on: ubuntu-24.04", &format!("runs-on: {runner}\u{a0}"));
        assert_eq!(
            check_pins("ci.yml", &workflow),
            Err(format!(
                "ci.yml runs on {runner}\u{a0}, not a pinned runner image"
            )),
            "{runner}"
        );
    }
}

/// The drift of a workflow that puts `image` in its matrix.
fn matrix_drift(image: &str) -> String {
    format!("ci.yml puts {image} in its matrix, not a pinned runner image")
}

#[test]
fn a_trailing_nonbreaking_space_in_a_matrix_fails_in_every_spelling() {
    let (pinned, drifted) = ("ubuntu-24.04", "ubuntu-24.04-arm\u{a0}");
    for matrix in matrix_forms(pinned, drifted) {
        assert_eq!(
            check_pins("ci.yml", &workflow_with_matrix(&matrix)),
            Err(matrix_drift(drifted)),
            "{matrix:?}"
        );
    }
    for (matrix, image) in [
        (
            format!("        os: [{pinned}, ubuntu-24.04-arm]\u{a0}"),
            "ubuntu-24.04-arm]\u{a0}",
        ),
        ("        os:\u{a0}".to_string(), "\u{a0}"),
    ] {
        assert_eq!(
            check_pins("ci.yml", &workflow_with_matrix(&matrix)),
            Err(matrix_drift(image)),
            "{matrix:?}"
        );
    }
}

#[test]
fn a_nonbreaking_space_continuation_in_a_block_sequence_fails_and_keeps_scanning() {
    // YAML folds the indented line into the first item, so it reads as
    // `ubuntu-24.04 \u{a0}`; the scan must not stop there and skip the rest.
    let os = "        os:\n          - ubuntu-24.04\n            \u{a0}\n          - ubuntu-22.04";
    assert_eq!(
        check_pins("ci.yml", &workflow_with_matrix(os)),
        Err(matrix_drift("ubuntu-24.04 \u{a0}"))
    );
}

#[test]
fn device_oracle_takes_its_pdks_commit_from_the_oracle_pin() {
    let Some(workflow) = repo_file(DEVICE_ORACLE_WORKFLOW) else {
        return;
    };
    if let Err(drift) = check_pdks_pin(DEVICE_ORACLE_WORKFLOW, &workflow) {
        panic!("{drift}");
    }
}

#[test]
fn device_oracle_runs_on_a_change_to_the_oracle_identification_it_shares() {
    let Some(workflow) = repo_file(DEVICE_ORACLE_WORKFLOW) else {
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
            &workflow_with_steps(&[CHECKOUT, PIN_READ, PDK_INSTALL]),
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
            &workflow_with_steps(&[CHECKOUT, &written, PDK_INSTALL]),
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
            &workflow_with_steps(&[PIN_READ, CHECKOUT, PDK_INSTALL]),
        ),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} reads the pdks commit on line 7, before its checkout on line 9: {ORACLE_PIN} is not there yet"
        ))
    );
}

#[test]
fn a_pdks_commit_handed_over_after_the_cache_fails() {
    let late = workflow_with_steps(&[CHECKOUT, PDK_INSTALL, PIN_READ]);
    assert_eq!(
        check_pdks_pin(DEVICE_ORACLE_WORKFLOW, &late),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} hands the pdks commit to the job on line 16, after the PDK install is cached on line 9"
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
    "        run: tools/oracle/ngspice --version",
);

/// The probe values re-derived under the pinned oracle.
const PROBE_VALUES: &str = concat!(
    "      - name: Re-derive the expected values and compare\n",
    "        run: cargo test -p capsaicin-netlist --test probes -- --ignored\n",
    "        env:\n",
    "          CAPSAICIN_NGSPICE: ${{ github.workspace }}/tools/oracle/ngspice",
);

#[test]
fn no_workflow_runs_an_ngspice_that_is_not_the_pinned_oracle() {
    let Some(workflows) = workflows() else {
        return;
    };
    for (name, contents) in &workflows {
        if let Err(drift) = check_no_system_ngspice(name, contents) {
            panic!("{drift}");
        }
    }
}

#[test]
fn netlist_probe_values_are_rederived_under_the_pinned_oracle() {
    let Some(workflow) = repo_file(NETLIST_WORKFLOW) else {
        return;
    };
    if let Err(drift) = check_pinned_oracle_job(NETLIST_WORKFLOW, &workflow, NETLIST_PROBES) {
        panic!("{drift}");
    }
}

#[test]
fn a_job_on_the_pinned_oracle_passes() {
    let workflow = workflow_with_steps(&[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, PROBE_VALUES]);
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
        check_no_system_ngspice(
            NETLIST_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, install]),
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} takes its ngspice from apt, not {ORACLE}: run: sudo apt-get update && sudo apt-get install -y ngspice"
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
    let workflow = workflow_with_steps(&[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, bare]);
    assert_eq!(
        check_no_system_ngspice(NETLIST_WORKFLOW, &workflow),
        Err(format!(
            "{NETLIST_WORKFLOW} takes its ngspice from a name that is not {ORACLE}: CAPSAICIN_NGSPICE: ngspice"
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
    const OWN_KEY: &str = "key: oracle-${{ runner.os }}-${{ runner.arch }}-netlist";
    let own = CACHE_RESTORE.replace(
        "key: oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice') }}",
        OWN_KEY,
    );
    assert_eq!(
        check_pinned_oracle_job(
            NETLIST_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, &own, PROVIDE_ORACLE, PROBE_VALUES]),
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
            &workflow_with_steps(&[CHECKOUT, PROVIDE_ORACLE, CACHE_RESTORE, PROBE_VALUES]),
            NETLIST_PROBES,
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} restores the oracle cache on line 12, after the pinned oracle is provided on line 7"
        ))
    );
}

#[test]
fn probe_values_rederived_before_the_oracle_was_provided_fail() {
    assert_eq!(
        check_pinned_oracle_job(
            NETLIST_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, CACHE_RESTORE, PROBE_VALUES, PROVIDE_ORACLE]),
            NETLIST_PROBES,
        ),
        Err(format!(
            "{NETLIST_WORKFLOW} provides the pinned oracle on line 16, after the command runs on line 12"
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

#[test]
fn corpus_compares_the_pinned_bsim4_decks_under_the_verified_pdks() {
    let Some(workflow) = repo_file(CORPUS_WORKFLOW) else {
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
    let workflow = workflow_with_steps(&[CHECKOUT, CORPUS_SOURCES, CORPUS_COMPARE]);
    assert_eq!(check_pinned_bsim4_job(CORPUS_WORKFLOW, &workflow), Ok(()));
}

#[test]
fn a_comparison_that_may_skip_fails() {
    let may_skip = CORPUS_COMPARE.replace("CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test", "cargo test");
    assert_eq!(
        check_pinned_bsim4_job(
            CORPUS_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, CORPUS_SOURCES, &may_skip]),
        ),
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
        check_pinned_bsim4_job(
            CORPUS_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, CORPUS_SOURCES, &unresolved]),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} does not resolve the PDK variables from the manifest"
        ))
    );
}

#[test]
fn a_comparison_before_the_sources_are_verified_fails() {
    assert_eq!(
        check_pinned_bsim4_job(
            CORPUS_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, CORPUS_COMPARE, CORPUS_SOURCES]),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} compares the pinned BSIM4 decks on line 11, before the sources are verified on line 16"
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
        check_pinned_bsim4_job(
            CORPUS_WORKFLOW,
            &workflow_with_steps(&[CHECKOUT, CORPUS_SOURCES_SWAPPED, CORPUS_COMPARE]),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} verifies the sources on line 8, before it materializes them on line 9"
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
fn a_paths_filter_naming_every_corpus_input_passes() {
    let mut paths = vec!["corpus/**", "capsaicin-corpus/**", "tools/oracle/**"];
    paths.extend(CORPUS_BSIM4_PATHS);
    paths.extend(DEVICE_ORACLE_IDENTIFICATION);
    assert_eq!(
        check_corpus_paths(CORPUS_WORKFLOW, &workflow_filtered_by(&paths, Some(&paths))),
        Ok(())
    );
}

#[test]
fn an_unfiltered_push_needs_no_entry() {
    let mut paths = vec!["corpus/**"];
    paths.extend(CORPUS_BSIM4_PATHS);
    paths.extend(DEVICE_ORACLE_IDENTIFICATION);
    assert_eq!(
        check_corpus_paths(CORPUS_WORKFLOW, &workflow_filtered_by(&paths, None)),
        Ok(())
    );
}

#[test]
fn a_paths_filter_that_omits_the_bsim4_sources_fails() {
    let mut complete = vec!["corpus/**"];
    complete.extend(CORPUS_BSIM4_PATHS);
    complete.extend(DEVICE_ORACLE_IDENTIFICATION);
    let lacking: Vec<&str> = complete
        .iter()
        .copied()
        .filter(|path| *path != "capsaicin/src/bsim4/**")
        .collect();
    assert_eq!(
        check_corpus_paths(
            CORPUS_WORKFLOW,
            &workflow_filtered_by(&complete, Some(&lacking)),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} filters push: without `capsaicin/src/bsim4/**`: a change to it would not run the pinned BSIM4 comparison"
        ))
    );
}

#[test]
fn a_corpus_paths_filter_that_omits_the_identification_fails() {
    let mut complete = vec!["corpus/**"];
    complete.extend(CORPUS_BSIM4_PATHS);
    complete.extend(DEVICE_ORACLE_IDENTIFICATION);
    let lacking: Vec<&str> = complete
        .iter()
        .copied()
        .filter(|path| *path != "device-oracle/**")
        .collect();
    let not_run = "a change to it would not run the CI-gate decks under the oracle";
    assert_eq!(
        check_corpus_paths(
            CORPUS_WORKFLOW,
            &workflow_filtered_by(&lacking, Some(&complete)),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} filters pull_request: without `device-oracle/**`: {not_run}"
        ))
    );
    assert_eq!(
        check_corpus_paths(
            CORPUS_WORKFLOW,
            &workflow_filtered_by(&complete, Some(&lacking)),
        ),
        Err(format!(
            "{CORPUS_WORKFLOW} filters push: without `device-oracle/**`: {not_run}"
        ))
    );
}

#[test]
fn a_paths_filter_that_omits_the_shared_identification_fails() {
    let complete = ["device-oracle/**", "tools/oracle/ngspice"];
    let lacking = ["tools/oracle/ngspice"];
    assert_eq!(
        check_device_oracle_paths(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_filtered_by(&complete, Some(&complete)),
        ),
        Ok(())
    );
    assert_eq!(
        check_device_oracle_paths(
            DEVICE_ORACLE_WORKFLOW,
            &workflow_filtered_by(&complete, Some(&lacking)),
        ),
        Err(format!(
            "{DEVICE_ORACLE_WORKFLOW} filters push: without `device-oracle/**`: a change to it would not run the reference tables from the pinned ngspice"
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
        let lines: Vec<&str> = contents.lines().collect();
        let on = block(&lines, "on:");
        if has(&on, "pull_request:") {
            assert!(
                has(&on, "merge_group:"),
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
fn check_models_job(name: &str, job: &str) -> Result<(), String> {
    let lines: Vec<&str> = job.lines().collect();
    let line = |texts: &[&str], drift: &str| {
        first_line_with(&lines, texts).ok_or_else(|| format!("{name} {drift}"))
    };
    if !has(&lines, "needs: oracle") {
        return Err(format!(
            "{name} does not wait for the oracle job, so it shares none of its build"
        ));
    }
    if !has(&lines, "runs-on: ubuntu-24.04") {
        return Err(format!(
            "{name} runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary"
        ));
    }
    let key = line(&["key: oracle-"], "keys no oracle cache")?;
    if lines[key].trim() != ORACLE_CACHE_KEY {
        return Err(format!(
            "{name} keys the oracle cache `{}`, so it shares no build with the oracle job: `{ORACLE_CACHE_KEY}`",
            lines[key].trim()
        ));
    }
    let provide = line(&[ORACLE, "--version"], "does not provide the pinned oracle")?;
    let models = line(
        &[ORACLE_MODELS, "--version"],
        "does not provide the pinned models",
    )?;
    let run = line(&[ORACLE_MODELS_TEST], "does not run the deck tests")?;
    if key > provide {
        return Err(format!(
            "{name} restores the oracle cache on line {}, after the pinned oracle is provided on line {}",
            key + 1,
            provide + 1
        ));
    }
    if provide > models {
        return Err(format!(
            "{name} provides the models on line {}, before the oracle is provided on line {}",
            models + 1,
            provide + 1
        ));
    }
    if models > run {
        return Err(format!(
            "{name} runs the deck tests on line {}, before the models are provided on line {}",
            run + 1,
            models + 1
        ));
    }
    Ok(())
}

#[test]
fn psp_and_bsimcmg_decks_run_under_the_pinned_oracle_and_its_models() {
    let Some(workflow) = repo_file(ORACLE_WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let jobs = block(&lines, "jobs:");
    let models = block(&jobs, "models:");
    assert!(!models.is_empty(), "{ORACLE_WORKFLOW} has no models job");
    if let Err(drift) = check_models_job(ORACLE_WORKFLOW, &models.join("\n")) {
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

#[test]
fn a_deck_job_on_the_pinned_oracle_and_its_models_passes() {
    let job = models_job(
        MODELS_HEADER,
        &[
            CHECKOUT,
            CACHE_RESTORE,
            PROVIDE_ORACLE,
            PROVIDE_MODELS,
            MODELS_DECKS,
        ],
    );
    assert_eq!(check_models_job(ORACLE_WORKFLOW, &job), Ok(()));
}

#[test]
fn a_deck_job_that_does_not_wait_for_the_oracle_fails() {
    let job = models_job(
        "    runs-on: ubuntu-24.04\n",
        &[
            CHECKOUT,
            CACHE_RESTORE,
            PROVIDE_ORACLE,
            PROVIDE_MODELS,
            MODELS_DECKS,
        ],
    );
    assert_eq!(
        check_models_job(ORACLE_WORKFLOW, &job),
        Err(format!(
            "{ORACLE_WORKFLOW} does not wait for the oracle job, so it shares none of its build"
        ))
    );
}

#[test]
fn a_deck_job_on_an_arm64_runner_fails() {
    let job = models_job(
        "    needs: oracle\n    runs-on: ubuntu-24.04-arm\n",
        &[
            CHECKOUT,
            CACHE_RESTORE,
            PROVIDE_ORACLE,
            PROVIDE_MODELS,
            MODELS_DECKS,
        ],
    );
    assert_eq!(
        check_models_job(ORACLE_WORKFLOW, &job),
        Err(format!(
            "{ORACLE_WORKFLOW} runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary"
        ))
    );
}

#[test]
fn a_deck_job_with_an_oracle_cache_of_its_own_fails() {
    const OWN_KEY: &str = "key: oracle-${{ runner.os }}-${{ runner.arch }}-models";
    let own = CACHE_RESTORE.replace(
        "key: oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice') }}",
        OWN_KEY,
    );
    let job = models_job(
        MODELS_HEADER,
        &[CHECKOUT, &own, PROVIDE_ORACLE, PROVIDE_MODELS, MODELS_DECKS],
    );
    assert_eq!(
        check_models_job(ORACLE_WORKFLOW, &job),
        Err(format!(
            "{ORACLE_WORKFLOW} keys the oracle cache `{OWN_KEY}`, so it shares no build with the oracle job: `{ORACLE_CACHE_KEY}`"
        ))
    );
}

#[test]
fn deck_tests_run_before_the_models_are_provided_fail() {
    let job = models_job(
        MODELS_HEADER,
        &[
            CHECKOUT,
            CACHE_RESTORE,
            PROVIDE_ORACLE,
            MODELS_DECKS,
            PROVIDE_MODELS,
        ],
    );
    assert_eq!(
        check_models_job(ORACLE_WORKFLOW, &job),
        Err(format!(
            "{ORACLE_WORKFLOW} runs the deck tests on line 13, before the models are provided on line 16"
        ))
    );
}

#[test]
fn benchmarks_run_in_their_own_workflow_never_in_the_test_job() {
    let (Some(workflow), Some(bench)) = (repo_file(WORKFLOW), repo_file(BENCH_WORKFLOW)) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let test = block(&lines, "test:");
    assert!(
        !test.iter().any(|line| line.trim().contains("cargo bench")),
        "the test job runs a benchmark"
    );
    let lines: Vec<&str> = bench.lines().collect();
    let job = block(&lines, "bench:");
    assert!(
        has(&job, INSTALL_TOOLCHAIN),
        "bench does not use the pinned toolchain"
    );
    assert!(
        job.iter()
            .any(|line| line.trim().starts_with("run: cargo bench ")),
        "bench does not run `cargo bench`"
    );
    assert!(has(&job, REPLAY_TEST), "bench does not replay a record");
    assert!(
        !workflow.contains("--ignored") && !workflow.contains("--include-ignored"),
        "the test job runs ignored tests, which launch a bench target"
    );
}

#[test]
fn the_benchmark_workflow_runs_the_documented_command() {
    let (Some(bench), Some(doc)) = (repo_file(BENCH_WORKFLOW), repo_file(BENCHMARKS_DOC)) else {
        return;
    };
    let documented: Vec<&str> = doc.lines().map(str::trim).collect();
    let commands: Vec<&str> = bench
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix("run: cargo bench "))
        .collect();
    assert!(
        !commands.is_empty(),
        "no `run: cargo bench` step in {BENCH_WORKFLOW}"
    );
    for command in commands {
        let command = format!("cargo bench {command}");
        assert!(
            documented.contains(&command.as_str()),
            "{BENCH_WORKFLOW} runs `{command}`, which {BENCHMARKS_DOC} does not give"
        );
    }
}

#[test]
fn no_bench_target_runs_as_a_test() {
    let Some(workspace) = repo_file(WORKSPACE) else {
        return;
    };
    let members = workspace
        .lines()
        .find_map(|line| line.trim().strip_prefix("members = ["))
        .unwrap_or_else(|| panic!("no members list in {WORKSPACE}"));
    let members: Vec<&str> = members
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .filter(|member| !member.is_empty())
        .collect();
    assert!(!members.is_empty(), "no workspace members in {WORKSPACE}");
    for member in members {
        let member = member.trim_matches('"');
        let manifest = repo_file(&format!("{member}/Cargo.toml"))
            .unwrap_or_else(|| panic!("no manifest for workspace member {member}"));
        let lines: Vec<&str> = manifest.lines().collect();
        for (start, line) in lines.iter().enumerate() {
            if line.trim() != "[[bench]]" {
                continue;
            }
            let table: Vec<&str> = lines[start + 1..]
                .iter()
                .take_while(|line| !line.trim().starts_with('['))
                .copied()
                .collect();
            assert!(
                !has(&table, "test = true"),
                "{member}/Cargo.toml runs a bench target under `cargo test`"
            );
        }
    }
}
