//! The contract of `.github/workflows/release.yml`: it starts on a version
//! tag and on nothing else, every gate of `ci.yml` and of `licence.yml` runs
//! before the publish, and the publish waits on all of them.
//!
//! A publish to crates.io cannot be undone, so the trigger and the gating are
//! pinned here and checked by the `cargo test --workspace` step of `ci.yml`,
//! on every architecture in its matrix. The gate jobs run the same commands as
//! `ci.yml` and `licence.yml`, and the same assertions hold them to those
//! commands. The runner images and the `actions/checkout` major are pinned for
//! every workflow by `ci_workflow.rs`. This file belongs to the repository,
//! not to the crate: a packaged crate carries this test without it, and the
//! tests then skip.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKFLOW: &str = ".github/workflows/release.yml";

/// The tags that start a release: every tag that names a version.
const TAGS: [&str; 1] = ["v*"];

/// The jobs a publish waits on, each with the command it runs: the three CI
/// gates and the three licence-gate checks, as `ci.yml` and `licence.yml` run
/// them.
const GATES: [(&str, &str); 6] = [
    ("fmt", "cargo fmt --all --check"),
    (
        "clippy",
        "cargo clippy --workspace --all-targets -- -D warnings",
    ),
    ("test", "cargo test --workspace"),
    ("cargo-deny", "cargo deny check licenses sources"),
    ("notice-scan", "scripts/notice-scan.sh"),
    (
        "third-party-licences",
        "scripts/third-party-licences.sh --check",
    ),
];

/// The jobs that run cargo, and so install the toolchain `rust-toolchain.toml`
/// names first.
const WITH_TOOLCHAIN: [&str; 4] = ["fmt", "clippy", "test", "publish"];

/// The jobs that run on every architecture in the CI matrix.
const ON_BOTH_ARCHITECTURES: [&str; 2] = ["clippy", "test"];
const RUNNER_IMAGES: [&str; 2] = ["ubuntu-24.04", "ubuntu-24.04-arm"];

const PUBLISH: &str = "publish";
const PUBLISH_COMMAND: &str = "cargo publish --workspace --locked";

/// The GitHub environment the publish job runs in. Its protection rules, set
/// in the repository settings, are where a reviewer holds a release.
const ENVIRONMENT: &str = "environment: release";

/// The check that the tag names the workspace version. Each part comes before
/// the publish, so a tag that names another version publishes nothing. The
/// extraction pins the whole `jq` filter: `jq -r` prints an array as
/// multi-line JSON, which never equals the tag, so the filter must end in
/// `.[]` to emit bare version strings.
const VERSION_CHECK: [&str; 2] = [
    "cargo metadata --format-version 1 --no-deps | jq -r '[.packages[].version] | unique | .[]'",
    "${GITHUB_REF_NAME#v}",
];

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

/// The keys directly under a block: the lines at the indent of its first line,
/// without their values. A comment is not a key.
fn keys<'a>(block: &[&'a str]) -> Vec<&'a str> {
    let Some(first) = block.iter().position(|line| !line.trim().is_empty()) else {
        return Vec::new();
    };
    let depth = indent(block[first]);
    block
        .iter()
        .filter(|line| {
            !line.trim().is_empty() && indent(line) == depth && !line.trim_start().starts_with('#')
        })
        .map(|line| line.trim().split(':').next().unwrap())
        .collect()
}

/// The items of a key that takes a list, from either spelling: `key: [a, b]`
/// on one line, or `key:` over `- a` items. An absent key has none.
fn list(block: &[&str], key: &str) -> Vec<String> {
    let key = format!("{key}:");
    let Some(start) = block.iter().position(|line| line.trim().starts_with(&key)) else {
        return Vec::new();
    };
    let inline = block[start].trim()[key.len()..].trim();
    let items: Vec<&str> = if inline.is_empty() {
        let depth = indent(block[start]);
        block[start + 1..]
            .iter()
            .take_while(|line| line.trim().starts_with("- ") && indent(line) > depth)
            .map(|line| line.trim()[2..].trim())
            .collect()
    } else {
        inline
            .trim_matches(['[', ']'])
            .split(',')
            .map(str::trim)
            .collect()
    };
    items
        .into_iter()
        .map(|item| item.trim_matches(['"', '\'']).to_string())
        .collect()
}

/// The jobs under `jobs:`, each as its name and its lines. A comment is not
/// a job.
fn jobs<'a>(lines: &[&'a str]) -> Vec<(String, Vec<&'a str>)> {
    let block = block(lines, "jobs:");
    let Some(first) = block.iter().position(|line| !line.trim().is_empty()) else {
        return Vec::new();
    };
    let depth = indent(block[first]);
    let mut jobs: Vec<(String, Vec<&str>)> = Vec::new();
    for line in block {
        if line.trim_start().starts_with('#') {
            continue;
        }
        if !line.trim().is_empty() && indent(line) == depth {
            jobs.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some((_, lines)) = jobs.last_mut() {
            lines.push(line);
        }
    }
    jobs
}

/// The lines of a named job.
fn job<'a>(jobs: &[(String, Vec<&'a str>)], name: &str) -> Vec<&'a str> {
    jobs.iter()
        .find(|(job, _)| job == name)
        .unwrap_or_else(|| panic!("no {name} job"))
        .1
        .clone()
}

/// The position of the first line that holds `parts`, or `usize::MAX` when
/// none does.
fn position(lines: &[&str], parts: &[&str]) -> usize {
    lines
        .iter()
        .position(|line| parts.iter().all(|part| line.contains(part)))
        .unwrap_or(usize::MAX)
}

#[test]
fn starts_on_a_version_tag_and_on_nothing_else() {
    let Some(workflow) = repo_file(WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let on = block(&lines, "on:");
    assert_eq!(keys(&on), ["push"], "the release starts on another event");
    let push = block(&on, "push:");
    assert_eq!(
        keys(&push),
        ["tags"],
        "the release starts on more than tags"
    );
    assert_eq!(
        list(&push, "tags"),
        TAGS,
        "the release does not start on a version tag"
    );
}

#[test]
fn every_gate_runs_before_the_publish() {
    let Some(workflow) = repo_file(WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let jobs = jobs(&lines);
    let publish = job(&jobs, PUBLISH);
    for (gate, command) in GATES {
        let gate_lines = job(&jobs, gate);
        assert!(
            has(&gate_lines, &format!("run: {command}")),
            "{gate} does not run `{command}`"
        );
        assert!(
            list(&publish, "needs").contains(&gate.to_string()),
            "the publish does not wait on {gate}"
        );
    }
    for name in WITH_TOOLCHAIN {
        assert!(
            has(&job(&jobs, name), "run: rustup toolchain install"),
            "{name} does not use the pinned toolchain"
        );
    }
    for name in ON_BOTH_ARCHITECTURES {
        let gate_lines = job(&jobs, name);
        assert!(
            has(&gate_lines, "runs-on: ${{ matrix.os }}"),
            "{name} does not run on its matrix"
        );
        assert_eq!(
            list(&block(&gate_lines, "matrix:"), "os"),
            RUNNER_IMAGES,
            "{name} does not run on both architectures"
        );
    }
}

#[test]
fn publishes_from_the_publish_job_only_after_the_tag_check() {
    let Some(workflow) = repo_file(WORKFLOW) else {
        return;
    };
    let lines: Vec<&str> = workflow.lines().collect();
    let jobs = jobs(&lines);
    let publishing: Vec<&str> = jobs
        .iter()
        .filter(|(_, lines)| lines.iter().any(|line| line.contains("cargo publish")))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        publishing,
        [PUBLISH],
        "`cargo publish` runs outside the publish job"
    );
    let publish = job(&jobs, PUBLISH);
    assert!(
        has(&publish, &format!("run: {PUBLISH_COMMAND}")),
        "the publish job does not run `{PUBLISH_COMMAND}`"
    );
    assert!(
        has(&publish, ENVIRONMENT),
        "the publish job runs in no environment"
    );
    let publish_step = position(&publish, &[PUBLISH_COMMAND]);
    let version_step = "- name: Check the tag names the workspace version";
    assert!(
        position(&publish, &[version_step]) < publish_step,
        "the version check does not come before the publish"
    );
    let check = block(&publish, version_step);
    let script = block(&check, "run: |").join("\n");
    for part in VERSION_CHECK {
        assert!(
            script.contains(part),
            "the tag is never checked against the version: no {part}"
        );
    }

    // Execute the workflow's own shell step in the workspace, with a tag
    // derived from the crate version and a different version of that tag.
    let matching_tag = format!("v{}", env!("CARGO_PKG_VERSION"));
    let mismatched_tag = format!("{matching_tag}-mismatch");
    for (tag, expected) in [(matching_tag, 0), (mismatched_tag, 1)] {
        let output = Command::new("bash")
            .args(["-e", "-c", &script])
            .current_dir(repo_root())
            .env("GITHUB_REF_NAME", &tag)
            .output()
            .expect("run the release version check");
        assert_eq!(
            output.status.code(),
            Some(expected),
            "unexpected version-check result for {tag}: {output:?}"
        );
    }
}
