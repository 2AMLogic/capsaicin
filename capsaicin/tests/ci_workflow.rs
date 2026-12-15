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
const WORKFLOWS: &str = ".github/workflows";
const TOOLCHAIN: &str = "rust-toolchain.toml";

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
const CLIPPY: &str = "cargo clippy --workspace --all-targets -- -D warnings";
const TEST: &str = "cargo test --workspace";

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
    line.len() - line.trim_start().len()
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
        let mut pins = 0;
        for line in contents.lines().map(str::trim) {
            // A step's first key carries the list dash; later keys do not.
            let line = line.strip_prefix("- ").unwrap_or(line);
            if let Some(runner) = line.strip_prefix("runs-on:") {
                pins += 1;
                let runner = runner.trim();
                assert!(
                    RUNNER_IMAGES.contains(&runner) || runner == "${{ matrix.os }}",
                    "{name} runs on {runner}, not a pinned runner image"
                );
            } else if let Some(matrix) = line.strip_prefix("os:") {
                pins += 1;
                let matrix = matrix.trim().trim_matches(['[', ']']);
                // A block-list matrix leaves `os:` empty; its items are not read.
                for image in matrix.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                    assert!(
                        RUNNER_IMAGES.contains(&image),
                        "{name} puts {image} in its matrix, not a pinned runner image"
                    );
                }
            } else if let Some(major) = line.strip_prefix("uses: actions/checkout@") {
                pins += 1;
                let major = major.trim();
                assert_eq!(
                    major, CHECKOUT_MAJOR,
                    "{name} checks out with actions/checkout@{major}, not @{CHECKOUT_MAJOR}"
                );
            }
        }
        assert!(
            pins > 0,
            "{name} pins neither a runner nor the checkout action"
        );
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
