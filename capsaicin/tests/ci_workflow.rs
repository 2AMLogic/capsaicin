//! Repository workflow contracts. All checks share one parse of each workflow.
//! The YAML parser retains source spans so a checkout pinned by commit can be
//! checked against the major in the comment on that particular reference.
//! Packaged crates lack the repository files and skip the real-file checks.
//!
//! Runner and checkout pins, merge-queue triggers and the ban on system
//! ngspice apply to every workflow. Other contracts name their workflows:
//! event filters, concurrency, toolchains, and the steps that must restore
//! the pinned oracle, PDKs and models before the tests that consume them.
//! The corpus filters include the shared oracle resolver used by its
//! `run` and `size` commands.
//! `ci.yml` enables the `faer` feature, or Cargo would skip its tests and bench
//! target without a failure. Benchmarks run in `bench.yml`, never in that job.

use std::collections::BTreeMap;
use std::fs;
use std::iter::once;
use std::mem;
use std::path::Path;
use std::process::Command;
use std::slice::from_ref;
use std::sync::LazyLock;

use saphyr::{LoadableYamlNode, MarkedYamlOwned as Yaml, SafelyIndex, YamlDataOwned};

mod repo_files;
use repo_files::{in_checkout, repo_file, repo_root};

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
const REPLAY_TEST: &str = "cargo test -p capsaicin-criterion --test replay -- --ignored";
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
const ORACLE_CACHE_KEY: &str = "oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice', 'tools/oracle/install-lock.sh') }}";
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
const CORPUS_BSIM4_PATHS: [&str; 8] = [
    "capsaicin/src/bsim4/**",
    "capsaicin/tests/bsim4_oracle.rs",
    "capsaicin/tests/bsim4_cell_oracle.rs",
    "capsaicin/tests/bsim4_cell_decks/**",
    "capsaicin/tests/bsim4_port/**",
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
const CLIPPY: &str =
    "cargo clippy --workspace --all-targets --features capsaicin/faer -- -D warnings";
const TEST: &str = "cargo test --workspace --features capsaicin/faer";

const INSTALL_TOOLCHAIN: &str = "rustup toolchain install";

struct Workflow {
    source: String,
    yaml: Yaml,
}

fn workflows() -> Option<&'static BTreeMap<String, Workflow>> {
    static FILES: LazyLock<BTreeMap<String, Workflow>> = LazyLock::new(|| {
        let dir = repo_root().join(WORKFLOWS);
        fs::read_dir(&dir)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", dir.display()))
            .map(|entry| entry.expect("a workflow directory entry").path())
            .filter(|path| {
                matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("yml" | "yaml")
                )
            })
            .map(|path| {
                let name = format!(
                    "{WORKFLOWS}/{}",
                    path.file_name().unwrap().to_string_lossy()
                );
                let source = fs::read_to_string(path).unwrap_or_else(|err| panic!("{name}: {err}"));
                let yaml = parse_workflow(&name, &source);
                (name, Workflow { source, yaml })
            })
            .collect()
    });
    in_checkout().then(|| &*FILES)
}

fn parse_workflow(name: &str, contents: &str) -> Yaml {
    let documents = Yaml::load_from_str(contents).unwrap_or_else(|err| panic!("{name}: {err}"));
    let [workflow] = documents.try_into().unwrap_or_else(|docs: Vec<Yaml>| {
        panic!("{name} holds {} YAML documents, not one", docs.len())
    });
    workflow
}

fn repo_workflow(path: &str) -> Option<&'static Yaml> {
    Some(&workflows()?[path].yaml)
}

fn fixture(contents: &str) -> Yaml {
    parse_workflow("fixture.yml", contents)
}

fn field<'a>(node: &'a Yaml, path: &[&str]) -> Option<&'a Yaml> {
    path.iter().try_fold(node, |node, key| node.get(*key))
}

fn text(value: Option<&Yaml>) -> Option<&str> {
    value?.data.as_str()
}

/// Every mapping entry of a workflow, the nested ones included, in document
/// order.
fn entries(yaml: &Yaml) -> Vec<(&Yaml, &Yaml)> {
    match &yaml.data {
        YamlDataOwned::Mapping(hash) => hash
            .iter()
            .flat_map(|entry| once(entry).chain(entries(entry.1)))
            .collect(),
        YamlDataOwned::Sequence(items) => items.iter().flat_map(entries).collect(),
        _ => Vec::new(),
    }
}

/// A sequence of strings. A single non-string invalidates the whole list.
fn string_list(value: Option<&Yaml>) -> Option<Vec<&str>> {
    value?
        .data
        .as_vec()?
        .iter()
        .map(|item| item.data.as_str())
        .collect()
}

/// The pipelines of an input, each command under the name of the input that
/// holds it. The input name is significant even for an empty value. Inputs
/// can carry scripts in other languages, so keep their comment text for
/// inspection.
fn named_pipelines((name, value): (&Yaml, &Yaml)) -> Vec<Vec<(String, String)>> {
    let name = name.data.as_str().unwrap_or_default();
    let value = value.data.as_str().unwrap_or_default();
    let named = |part: &str| (format!("{name}={part}"), part.to_owned());
    let mut parts = Vec::new();
    for line in value.lines().chain(value.is_empty().then_some("")) {
        let commands = pipelines(line, false);
        if commands.is_empty() {
            parts.push(vec![named(line.trim())]);
        }
        parts.extend(
            commands
                .into_iter()
                .map(|pipeline| pipeline.into_iter().map(|(_, part)| named(part)).collect()),
        );
    }
    parts
}

/// Every line of every variable every `env:` block sets, as `NAME=command`
/// in its pipeline, in document order.
fn assignments(yaml: &Yaml) -> Vec<Vec<(String, String)>> {
    entries(yaml)
        .into_iter()
        .filter(|(key, _)| key.data.as_str() == Some("env"))
        .filter_map(|(_, env)| env.data.as_mapping())
        .flatten()
        .flat_map(named_pipelines)
        .collect()
}

/// The steps of a job, in the order the job runs them.
fn job_steps(job: &Yaml) -> Vec<&Yaml> {
    job.get("steps")
        .and_then(|steps| steps.data.as_vec())
        .into_iter()
        .flatten()
        .collect()
}

/// The steps of every job of a workflow, in document order.
fn steps(workflow: &Yaml) -> Vec<&Yaml> {
    jobs(workflow).flat_map(job_steps).collect()
}

fn jobs(workflow: &Yaml) -> impl Iterator<Item = &Yaml> {
    workflow
        .get("jobs")
        .and_then(|jobs| jobs.data.as_mapping())
        .into_iter()
        .flat_map(|jobs| jobs.values())
}

/// Values of the selected matrix axes, including overrides in include rows.
fn matrix_values(job: &Yaml, select: impl Fn(&str) -> bool) -> impl Iterator<Item = &Yaml> {
    let matrix = field(job, &["strategy", "matrix"]);
    let includes = matrix.and_then(|matrix| matrix.get("include")?.data.as_vec());
    matrix
        .into_iter()
        .chain(includes.into_iter().flatten())
        .filter_map(|row| row.data.as_mapping())
        .flatten()
        .filter(move |(key, _)| key.data.as_str().is_some_and(&select))
        .flat_map(|(_, value)| value.data.as_vec().map_or(from_ref(value), Vec::as_slice))
}

/// Whether a step of a job runs `command`.
fn runs(job: &Yaml, command: &str) -> bool {
    job_steps(job)
        .iter()
        .any(|step| text(step.get("run")) == Some(command))
}

/// The first of `steps` that `holds`, as its place among them.
fn first_step(steps: &[&Yaml], holds: impl Fn(&Yaml) -> bool) -> Option<usize> {
    steps.iter().position(|step| holds(step))
}

/// A command match, ordered by its position in the parsed job script.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct RunPosition {
    step: usize,
    line: usize,
    column: usize,
}

impl RunPosition {
    fn at(self) -> String {
        format!("step {}, line {}", self.step + 1, self.line + 1)
    }

    fn locations(self, other: Self) -> (String, String) {
        let (first, second) = (self.at(), other.at());
        if (self.step, self.line) == (other.step, other.line) {
            return (
                format!("{first}, column {}", self.column + 1),
                format!("{second}, column {}", other.column + 1),
            );
        }
        (first, second)
    }
}

/// Separate one parsed script line into its pipelines: the commands a `|`
/// or `|&` joins, in the order they run. `&&`, `||`, `;` and `&` start the
/// next pipeline, which takes nothing from the one before. Keep quoted and
/// escaped operators and redirections in their command. Offsets are bytes
/// into the original line for order diagnostics.
fn pipelines(line: &str, shell_comments: bool) -> Vec<Vec<(usize, &str)>> {
    /// Adds the command in `line[start..end]`, when it holds one.
    fn emit<'a>(commands: &mut Vec<(usize, &'a str)>, line: &'a str, start: usize, end: usize) {
        let part = line[start..end].trim_ascii_start();
        if !part.is_empty() {
            commands.push((end - part.len(), part.trim_ascii_end()));
        }
    }
    /// Ends the pipeline, keeping it when it holds a command.
    fn close<'a>(pipelines: &mut Vec<Vec<(usize, &'a str)>>, commands: &mut Vec<(usize, &'a str)>) {
        if !commands.is_empty() {
            pipelines.push(mem::take(commands));
        }
    }
    let mut pipelines = Vec::new();
    let mut commands = Vec::new();
    let mut start = 0;
    let mut quote = None;
    let mut chars = line.char_indices().peekable();
    let mut end = line.len();
    while let Some((i, c)) = chars.next() {
        match c {
            // Actions evaluates expressions before the shell sees the line.
            '$' if line[i..].starts_with("${{") => {
                let mut string = false;
                while let Some((_, ch)) = chars.next() {
                    if ch == '\'' {
                        string = !string;
                    } else if ch == '}' && !string && chars.next_if(|(_, c)| *c == '}').is_some() {
                        break;
                    }
                }
            }
            '\\' if quote != Some('\'') => {
                chars.next_if(|(offset, _)| !line[*offset..].starts_with("${{"));
            }
            _ if quote == Some(c) => quote = None,
            _ if quote.is_some() => (),
            '\'' | '"' => quote = Some(c),
            '#' if shell_comments && (i == start || line[..i].ends_with([' ', '\t'])) => {
                end = i;
                break;
            }
            // File descriptor duplication, clobber and combined output redirects.
            '<' | '>' if chars.next_if(|(_, c)| *c == '&' || *c == '|').is_some() => (),
            '&' if chars.peek().is_some_and(|(_, c)| *c == '>') => (),
            ';' | '|' | '&' => {
                emit(&mut commands, line, start, i);
                // `|` and `|&` keep the pipeline. `||`, `&&` and `;;` are
                // list operators, their second character taken with the first.
                let second = chars
                    .next_if(|(_, next)| *next == c || (c == '|' && *next == '&'))
                    .map(|(_, next)| next);
                start = i + 1 + usize::from(second.is_some());
                if !matches!((c, second), ('|', None | Some('&'))) {
                    close(&mut pipelines, &mut commands);
                }
            }
            _ => (),
        }
    }
    emit(&mut commands, line, start, end);
    close(&mut pipelines, &mut commands);
    pipelines
}

/// The commands on one parsed script line, in order, without the pipelines
/// that join them.
fn command_parts(line: &str, shell_comments: bool) -> Vec<(usize, &str)> {
    pipelines(line, shell_comments)
        .into_iter()
        .flatten()
        .collect()
}

#[test]
fn shell_operators_only_separate_commands_when_unquoted() {
    let cmd = r#"echo 'a;b' "c&&d" e\|f 2>&1 HOOK=${{ inputs.hook || '}} | default' }}"#;
    for separator in ["&&", "||", ";", "|", "&"] {
        let line = format!("{cmd} {separator} cargo --version # ignore && echo");
        assert_eq!(
            command_parts(&line, true),
            [(0, cmd), (line.find("cargo").unwrap(), "cargo --version")]
        );
    }
}

#[test]
fn only_unquoted_pipes_join_commands_into_one_pipeline() {
    let cmd = r#"echo 'a|b' "c||d" e\|f 2>&1 HOOK=${{ inputs.hook || '}} | default' }}"#;
    for separator in ["&&", "||", ";", "&"] {
        let line = format!("{cmd} |& tee log.txt | cat{separator}cargo --version # ignore | echo");
        let at = |part: &'static str| (line.find(part).unwrap(), part);
        assert_eq!(
            pipelines(&line, true),
            [
                vec![at(cmd), at("tee log.txt"), at("cat")],
                vec![at("cargo --version")]
            ],
            "{separator}"
        );
    }
    assert_eq!(
        pipelines("a | b; c && d |& e || f & g", true),
        [
            vec![(0, "a"), (4, "b")],
            vec![(7, "c")],
            vec![(12, "d"), (17, "e")],
            vec![(22, "f")],
            vec![(26, "g")],
        ]
    );
    assert!(pipelines("  # comment | apt", true).is_empty());
}

/// Find the first command carrying every fragment, including its position
/// within a folded YAML scalar.
fn first_run_match(steps: &[&Yaml], fragments: &[&str]) -> Option<RunPosition> {
    let (anchor, required) = fragments.split_first()?;
    first_run_position(steps, |command| {
        command
            .find(anchor)
            .filter(|_| required.iter().all(|part| command.contains(part)))
    })
}

fn first_run_position(
    steps: &[&Yaml],
    matching_offset: impl Fn(&str) -> Option<usize>,
) -> Option<RunPosition> {
    for (step, yaml) in steps.iter().enumerate() {
        let Some(script) = text(yaml.get("run")) else {
            continue;
        };
        for (line, source) in script.lines().enumerate() {
            for (start, command) in command_parts(source, true) {
                if let Some(offset) = matching_offset(command) {
                    return Some(RunPosition {
                        step,
                        line,
                        column: source[..start + offset].chars().count(),
                    });
                }
            }
        }
    }
    None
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

/// The major comment following this particular checkout reference.
fn checkout_comment<'a>(contents: &'a str, value: &Yaml) -> Option<&'a str> {
    let suffix_at = |index| {
        contents
            .char_indices()
            .nth(index)
            .map(|(byte, _)| &contents[byte..])
    };
    let mut source = suffix_at(value.span.start.index())?;
    // The span starts at the anchor, when present, rather than the scalar.
    if source.starts_with('&') {
        let (_, scalar) = source.split_once([' ', '\t', '\r', '\n'])?;
        source = scalar.trim_ascii_start();
    }
    // Saphyr includes the trailing comment in a quoted scalar's span. A
    // checkout SHA contains neither quote, so the next matching quote ends it.
    let rest = match source.chars().next()? {
        quote @ ('\'' | '"') => source[1..].split_once(quote)?.1,
        _ => suffix_at(value.span.end.index())?,
    };
    rest.lines()
        .next()?
        .trim_start_matches([' ', '\t', '}', ']'])
        .strip_prefix('#')
        .map(str::trim)
}

/// The first full commit SHA of a text: a run of 40 hexadecimal digits.
fn commit_sha(text: &str) -> Option<&str> {
    text.split(|c: char| !c.is_ascii_hexdigit())
        .find(|run| run.len() == 40)
}

/// Checks that each job pins its runner image and its steps' `actions/checkout`
/// major as `CONTRIBUTING.md` records, or names the first pin that drifts.
fn check_pins(name: &str, contents: &str, workflow: &Yaml) -> Result<(), String> {
    let mut pins = 0;
    for job in jobs(workflow) {
        if let Some(value) = job.get("runs-on") {
            pins += 1;
            let runner = text(Some(value)).map_or_else(|| format!("{value:?}"), str::to_string);
            if !RUNNER_IMAGES.contains(&runner.as_str()) && runner != MATRIX_RUNNER {
                return Err(format!(
                    "{name} runs on {runner}, not a pinned runner image"
                ));
            }
        }
        for entry in matrix_values(job, |key| key == "os") {
            let image = text(Some(entry))
                .ok_or_else(|| format!("{name} has a non-string matrix OS entry"))?;
            pins += 1;
            if !RUNNER_IMAGES.contains(&image) {
                return Err(format!(
                    "{name} puts {image} in its matrix, not a pinned runner image"
                ));
            }
        }
        for value in job_steps(job).iter().filter_map(|step| step.get("uses")) {
            let uses = text(Some(value)).unwrap_or_default();
            let Some(reference) = uses.strip_prefix("actions/checkout@") else {
                continue;
            };
            pins += 1;
            if reference != CHECKOUT_MAJOR
                && !(is_commit_sha(reference)
                    && checkout_comment(contents, value).is_some_and(names_checkout_major))
            {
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

/// Checks that the device-oracle workflow reads the pdks commit it installs
/// the PDK model files at from the oracle pin and writes none itself, or
/// names the first step that drifts.
fn check_pdks_pin(name: &str, workflow: &Yaml) -> Result<(), String> {
    for (key, value) in entries(workflow) {
        // An action is pinned by the commit it is used at; that is the one
        // commit a workflow may write.
        if key.data.as_str() == Some("uses") {
            continue;
        }
        let scalars = [key, value]
            .into_iter()
            .chain(value.data.as_vec().into_iter().flatten());
        if let Some(sha) = scalars
            .filter_map(|node| node.data.as_str())
            .find_map(commit_sha)
        {
            return Err(format!(
                "{name} writes the commit {sha}: the pdks commit is read from {ORACLE_PIN}"
            ));
        }
    }
    let steps = steps(workflow);
    let checkout = first_step(&steps, |step| {
        text(step.get("uses")).is_some_and(|uses| uses.starts_with("actions/checkout@"))
    })
    .ok_or_else(|| format!("{name} does not check out"))?;
    let pin = first_run_match(&steps, &["PDKS_REF", ORACLE_PIN])
        .ok_or_else(|| format!("{name} reads no PDKS_REF from {ORACLE_PIN}"))?;
    let export = first_run_match(&steps, &["PDKS_COMMIT=", ">> \"$GITHUB_ENV\""])
        .ok_or_else(|| format!("{name} does not hand the pdks commit to the job"))?;
    let cache = first_step(&steps, |step| {
        text(field(step, &["with", "path"])) == Some(PDK_CACHE_PATH)
    })
    .ok_or_else(|| format!("{name} caches no PDK install"))?;
    first_step(&steps, |step| {
        text(field(step, &["with", "key"])) == Some(PDK_CACHE_KEY)
    })
    .ok_or_else(|| format!("{name} does not key the PDK install on the pdks commit"))?;
    first_run_match(&steps, &["checkout \"$PDKS_COMMIT\""])
        .ok_or_else(|| format!("{name} does not check out the pdks commit"))?;
    if pin.step < checkout {
        return Err(format!(
            "{name} reads the pdks commit at {}, before its checkout at step {}: {ORACLE_PIN} is not there yet",
            pin.at(),
            checkout + 1
        ));
    }
    if export.step > cache {
        return Err(format!(
            "{name} hands the pdks commit to the job at {}, after the PDK install is cached at step {}",
            export.at(),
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

/// Recognizes the pinned executable relative to the repository or workspace.
fn pinned_oracle_path(path: &str) -> bool {
    let path = path
        .strip_prefix("${{")
        .and_then(|expr| expr.split_once("}}/"))
        .filter(|(expr, _)| {
            let mut terms = expr.split("||").map(str::trim_ascii);
            terms.next() == Some("github.workspace") && terms.all(|term| term == "'.'")
        })
        .map_or(path, |(_, rest)| rest.trim_start_matches('/'));
    // A trailing slash or dot would require the wrapper to be a directory.
    let relative = Path::new(path);
    path.ends_with("/ngspice")
        && relative.strip_prefix(".").unwrap_or(relative) == Path::new(ORACLE)
}

/// Report system ngspice installs and unpinned oracle selections.
fn check_no_system_ngspice(name: &str, workflow: &Yaml) -> Result<(), String> {
    let selections = jobs(workflow)
        .filter_map(|job| field(job, &["strategy", "matrix"]))
        .flat_map(entries)
        .filter(|(key, _)| key.data.as_str().is_some_and(|k| k.ends_with("NGSPICE")))
        .flat_map(|(_, value)| value.data.as_vec().map_or(from_ref(value), Vec::as_slice));
    for value in selections {
        let path = value.data.as_str().unwrap_or("<non-string>");
        if !pinned_oracle_path(path) {
            return Err(format!(
                "{name} selects {path} in its ngspice matrix, expected {ORACLE}"
            ));
        }
    }
    let defaults = once(workflow)
        .chain(jobs(workflow))
        .filter_map(|scope| field(scope, &["defaults", "run", "shell"]));
    let options = jobs(workflow).filter_map(|job| field(job, &["container", "options"]));
    let commands = steps(workflow)
        .into_iter()
        .flat_map(|step| step.get("run").into_iter().chain(step.get("shell")))
        .chain(defaults)
        .chain(options)
        .filter_map(|node| node.data.as_str())
        .flat_map(str::lines)
        .flat_map(|line| pipelines(line, true))
        .map(|pipeline| {
            pipeline
                .into_iter()
                .map(|(_, command)| (command.to_owned(), command.to_owned()))
                .collect::<Vec<_>>()
        });
    // An input can be a script its action runs, in a language no key names:
    // every line counts, under the name of the input that holds it.
    let nodes = jobs(workflow).flat_map(|job| once(job).chain(job_steps(job)));
    let inputs = nodes
        .filter_map(|node| node.get("with")?.data.as_mapping())
        .flatten()
        .flat_map(named_pipelines);
    for pipeline in commands.chain(inputs).chain(assignments(workflow)) {
        let texts: Vec<&str> = pipeline.iter().map(|(_, text)| text.as_str()).collect();
        // A pipe hands a command the output of the one before, so ngspice
        // named anywhere in a pipeline that runs apt reaches the install.
        let takes_from = if texts.iter().any(|text| runs_apt(text))
            && texts.iter().any(|text| text.contains("ngspice"))
        {
            format!("apt, not {ORACLE}: {}", texts.join(" | "))
        } else if let Some((named, _)) = pipeline.iter().find(|(named, line)| {
            (named.contains("NGSPICE=") || line.contains("NGSPICE:"))
                && !named.contains(ORACLE)
                && !pinned_oracle_path(line)
        }) {
            format!("a name that is not {ORACLE}: {named}")
        } else {
            continue;
        };
        return Err(format!("{name} takes its ngspice from {takes_from}"));
    }
    Ok(())
}

/// The step that keys the oracle cache `oracle.yml` fills, as its place among
/// `steps`, or the drift of the first step that keys an oracle cache of its
/// own, which shares no build with `shares_with`.
fn oracle_cache_step(name: &str, steps: &[&Yaml], shares_with: &str) -> Result<usize, String> {
    let key = first_step(steps, |step| {
        text(field(step, &["with", "key"])).is_some_and(|key| key.starts_with("oracle-"))
    })
    .ok_or_else(|| format!("{name} keys no oracle cache"))?;
    let pinned = text(field(steps[key], &["with", "key"])).unwrap_or_default();
    if pinned != ORACLE_CACHE_KEY {
        return Err(format!(
            "{name} keys the oracle cache `{pinned}`, so it shares no build with {shares_with}: `{ORACLE_CACHE_KEY}`"
        ));
    }
    Ok(key)
}

/// Checks that the netlist probe step receives the pinned wrapper after the
/// job restores the shared oracle cache and provides the oracle.
fn check_probe_job(workflow: &Yaml) -> Result<(), String> {
    let (name, command) = (NETLIST_WORKFLOW, NETLIST_PROBES);
    let (job, steps, run) = jobs(workflow)
        .find_map(|job| {
            let steps = job_steps(job);
            let run = first_run_match(&steps, &[command])?;
            Some((job, steps, run))
        })
        .ok_or_else(|| format!("{name} does not run `{command}`"))?;
    first_step(&steps, |step| {
        text(field(step, &["with", "path"])) == Some(ORACLE_CACHE_PATH)
    })
    .ok_or_else(|| format!("{name} does not restore the oracle cache"))?;
    let key = oracle_cache_step(name, &steps, "oracle.yml")?;
    let provide = first_run_match(&steps, &[ORACLE, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned oracle"))?;
    let oracle = [steps[run.step], job, workflow]
        .into_iter()
        .find_map(|scope| field(scope, &["env", "CAPSAICIN_NGSPICE"]));
    text(oracle)
        .filter(|path| pinned_oracle_path(path))
        .ok_or_else(|| format!("{name} does not hand the command the pinned oracle"))?;
    if provide > run {
        let (provide_at, run_at) = provide.locations(run);
        return Err(format!(
            "{name} provides the pinned oracle at {provide_at}, after the command runs at {run_at}"
        ));
    }
    if key > provide.step {
        return Err(format!(
            "{name} restores the oracle cache at step {}, after the pinned oracle is provided at {}",
            key + 1,
            provide.at()
        ));
    }
    Ok(())
}

/// Checks that the corpus workflow materializes and verifies the sources the
/// manifest pins, then compares the pinned BSIM4 decks under the PDK
/// variables resolved from them and required not to skip, or names the first
/// line that drifts.
fn check_pinned_bsim4_job(name: &str, workflow: &Yaml) -> Result<(), String> {
    let steps = steps(workflow);
    let fetch = first_run_match(&steps, &["capsaicin-corpus -- fetch"])
        .ok_or_else(|| format!("{name} does not materialize the pinned sources"))?;
    let verify = first_run_match(&steps, &["capsaicin-corpus -- verify"])
        .ok_or_else(|| format!("{name} does not verify the sources against their pins"))?;
    let env = first_run_match(&steps, &[CORPUS_ENV])
        .ok_or_else(|| format!("{name} does not resolve the PDK variables from the manifest"))?;
    let compare = first_run_match(&steps, &[BSIM4_ORACLE_TEST, REQUIRE_PDK]).ok_or_else(|| {
        format!("{name} does not run `{BSIM4_ORACLE_TEST}` with {REQUIRE_PDK} set")
    })?;
    let order = [
        (
            verify,
            fetch,
            "verifies the sources",
            "it materializes them",
        ),
        (
            compare,
            verify,
            "compares the pinned BSIM4 decks",
            "the sources are verified",
        ),
        (
            compare,
            env,
            "compares the pinned BSIM4 decks",
            "the PDK variables are resolved",
        ),
    ];
    for (late, early, did, before) in order {
        if late < early {
            let (at, before_at) = late.locations(early);
            return Err(format!(
                "{name} {did} at {at}, before {before} at {before_at}"
            ));
        }
    }
    Ok(())
}

/// Checks that every `paths:` filter of a pull request or of a push to main
/// names each path in `required`, or names the first path a filter lacks: a
/// change to it would not run `runs`. An unfiltered trigger runs on every
/// change, so it needs no entry.
fn check_paths(name: &str, workflow: &Yaml, required: &[&str], runs: &str) -> Result<(), String> {
    for trigger in ["pull_request", "push"] {
        let Some(filter) = field(workflow, &["on", trigger, "paths"]) else {
            continue;
        };
        let paths = string_list(Some(filter))
            .ok_or_else(|| format!("{name} needs a list of paths for {trigger}"))?;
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
/// comparison and on the shared oracle identification.
fn check_corpus_paths(name: &str, workflow: &Yaml) -> Result<(), String> {
    check_paths(
        name,
        workflow,
        &CORPUS_BSIM4_PATHS,
        "the pinned BSIM4 comparison",
    )?;
    check_paths(
        name,
        workflow,
        &DEVICE_ORACLE_IDENTIFICATION,
        "the CI-gate decks under the oracle",
    )
}

/// The device-oracle workflow, on the oracle identification the harness
/// shares.
fn check_device_oracle_paths(name: &str, workflow: &Yaml) -> Result<(), String> {
    let runs = "the reference tables from the pinned ngspice";
    check_paths(name, workflow, &DEVICE_ORACLE_IDENTIFICATION, runs)
}

#[test]
fn runs_on_pull_requests_and_on_pushes_to_main() {
    for path in ON_PULL_REQUESTS_AND_PUSHES_TO_MAIN {
        let Some(workflow) = repo_workflow(path) else {
            continue;
        };
        let on = workflow.get("on");
        let unfiltered = on.get("pull_request").map(|trigger| trigger.data.is_null());
        assert_eq!(
            unfiltered,
            Some(true),
            "{path}: no or filtered pull_request"
        );
        let main_only = string_list(on.get("push").get("branches")) == Some(vec!["main"]);
        assert!(main_only, "{path}: pushes not limited to main");
    }
}

#[test]
fn cancels_superseded_pull_request_runs_but_never_main() {
    for (path, expected) in CANCEL_IN_PROGRESS_BY_WORKFLOW {
        let Some(workflow) = repo_workflow(path) else {
            continue;
        };
        let concurrency = workflow.get("concurrency");
        assert!(
            text(concurrency.get("group")).is_some(),
            "{path}: no concurrency group"
        );
        let cancel = text(concurrency.get("cancel-in-progress"));
        assert_eq!(
            cancel,
            Some(expected),
            "{path}: cancel-in-progress must read `{expected}`"
        );
    }
}

#[test]
fn checks_formatting() {
    let Some(workflow) = repo_workflow(WORKFLOW) else {
        return;
    };
    let fmt = field(workflow, &["jobs", "fmt"]).expect("no fmt job");
    assert!(
        runs(fmt, FMT) && runs(fmt, INSTALL_TOOLCHAIN),
        "fmt lacks its check or toolchain"
    );
}

#[test]
fn lints_and_tests_on_both_architectures() {
    let Some(workflow) = repo_workflow(WORKFLOW) else {
        return;
    };
    for (job, command) in [("clippy", CLIPPY), ("test", TEST)] {
        let yaml = field(workflow, &["jobs", job]).unwrap_or_else(|| panic!("no {job} job"));
        assert!(runs(yaml, command), "{job} does not run `{command}`");
        let on_matrix = text(yaml.get("runs-on")) == Some(MATRIX_RUNNER);
        assert!(on_matrix, "{job} does not run on its matrix");
        assert!(
            runs(yaml, INSTALL_TOOLCHAIN),
            "{job} lacks the pinned toolchain"
        );
        let runners = string_list(field(yaml, &["strategy", "matrix", "os"]))
            .expect("matrix.os must be a sequence of runner image names");
        let arm = runners.iter().filter(|r| r.ends_with("-arm")).count();
        assert_eq!(
            (runners.len(), arm),
            (2, 1),
            "{job} needs one arm64, one x86-64: {runners:?}"
        );
    }
}

#[test]
fn toolchain_is_stable_with_rustfmt_and_clippy() {
    let Some(toolchain) = repo_file(TOOLCHAIN) else {
        return;
    };
    let lines: Vec<&str> = toolchain.lines().map(str::trim).collect();
    let (channel, components) = (
        "channel = \"stable\"",
        "components = [\"rustfmt\", \"clippy\"]",
    );
    let pinned = lines.contains(&channel) && lines.contains(&components);
    assert!(pinned, "not stable with rustfmt and clippy: {toolchain}");
}

#[test]
fn workflows_pin_the_runner_and_the_checkout_action() {
    let Some(workflows) = workflows() else {
        return;
    };
    assert!(!workflows.is_empty(), "no workflow under {WORKFLOWS}");
    for (name, workflow) in workflows {
        if let Err(drift) = check_pins(name, &workflow.source, &workflow.yaml) {
            panic!("{drift}");
        }
    }
}

fn fixture_pins(source: &str) -> Result<(), String> {
    check_pins("ci.yml", source, &fixture(source))
}

fn matrix_pins(os: &str) -> Result<(), String> {
    let matrix = format!("runs-on: {MATRIX_RUNNER}\n    strategy:\n      matrix:\n{os}");
    fixture_pins(&workflow_with_steps(&[CHECKOUT]).replace("runs-on: ubuntu-24.04", &matrix))
}

/// The drift of a workflow that puts `image` in its matrix.
fn matrix_drift(image: &str) -> String {
    format!("ci.yml puts {image} in its matrix, not a pinned runner image")
}

#[test]
fn a_matrix_passes_only_with_every_entry_a_pinned_image() {
    let (list, arm) = (
        "os:\n          - ubuntu-24.04\n          - ubuntu-24.04-arm",
        "ubuntu-24.04-arm",
    );
    for (os, expected) in [
        (list.to_string(), Ok(())),
        (
            "os: [ubuntu-latest, ubuntu-24.04-arm]".into(),
            Err(matrix_drift("ubuntu-latest")),
        ),
        (
            "os: [ubuntu-24.04, ubuntu-latest]".into(),
            Err(matrix_drift("ubuntu-latest")),
        ),
        (
            format!("os: [ubuntu-24.04, {arm}\u{a0}]"),
            Err(matrix_drift(&format!("{arm}\u{a0}"))),
        ),
        (
            format!("os: [ubuntu-24.04, {arm}, 42]"),
            Err("ci.yml has a non-string matrix OS entry".into()),
        ),
    ] {
        assert_eq!(matrix_pins(&format!("        {os}")), expected, "{os:?}");
    }
}

#[test]
fn a_key_named_as_a_pin_field_is_no_pin_outside_its_place() {
    // A workflow input, a job and an action input carry the pin fields' names.
    let on = "on:\n  workflow_dispatch:\n    inputs:\n      os: {type: string}\n      runs-on: {type: string}\n";
    let step = "      - uses: actions/github-script@v8\n        with: {uses: actions/checkout@v4, os: plan9}";
    let workflow =
        on.to_string() + &workflow_with_steps(&[CHECKOUT, step]).replace("oracle:", "os:");
    assert_eq!(fixture_pins(&workflow), Ok(()));
}

/// A full commit SHA, as the checkout action may be pinned by.
const CHECKOUT_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn checkout_drift(reference: &str) -> String {
    format!(
        "ci.yml checks out with actions/checkout@{reference}, not @{CHECKOUT_MAJOR} or a commit SHA with a `# {CHECKOUT_MAJOR}` comment"
    )
}

fn checkout_pins(reference: &str) -> Result<(), String> {
    let workflow = workflow_with_steps(&[&format!("      - uses: actions/checkout@{reference}")]);
    fixture_pins(&workflow)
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
fn incorrect_checkout_refs_and_commits_without_their_major_fail() {
    for reference in [
        "v4".into(),
        "main".into(),
        format!("{CHECKOUT_MAJOR}\u{a0}"),
        "3d3c42e5aac5ba805825d # v7".into(),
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
fn repeated_checkout_commits_need_their_own_major_comments() {
    let first = format!("      - uses: \"actions/checkout@{CHECKOUT_COMMIT}\" # v7");
    for (suffix, expected) in [
        (" # v7", Ok(())),
        (" # v6", Err(checkout_drift(CHECKOUT_COMMIT))),
        ("", Err(checkout_drift(CHECKOUT_COMMIT))),
    ] {
        let second =
            format!("      - uses: &checkout 'actions/checkout@{CHECKOUT_COMMIT}'{suffix}");
        let workflow = workflow_with_steps(&[&first, &second]);
        assert_eq!(fixture_pins(&workflow), expected);
    }
}

#[test]
fn a_trailing_nonbreaking_space_on_a_runner_label_fails() {
    for runner in [X86_64_IMAGE, MATRIX_RUNNER] {
        let workflow = workflow_with_steps(&[CHECKOUT])
            .replace("runs-on: ubuntu-24.04", &format!("runs-on: {runner}\u{a0}"));
        assert_eq!(
            fixture_pins(&workflow),
            Err(format!(
                "ci.yml runs on {runner}\u{a0}, not a pinned runner image"
            )),
            "{runner}"
        );
    }
}

#[test]
fn device_oracle_takes_its_pdks_commit_from_the_oracle_pin() {
    if let Some(workflow) = repo_workflow(DEVICE_ORACLE_WORKFLOW) {
        check_pdks_pin(DEVICE_ORACLE_WORKFLOW, workflow).unwrap_or_else(|drift| panic!("{drift}"));
    }
}

#[test]
fn device_oracle_runs_on_a_change_to_the_oracle_identification_it_shares() {
    if let Some(workflow) = repo_workflow(DEVICE_ORACLE_WORKFLOW) {
        check_device_oracle_paths(DEVICE_ORACLE_WORKFLOW, workflow)
            .unwrap_or_else(|drift| panic!("{drift}"));
    }
}

/// A workflow whose one job runs `steps`, each already indented for its
/// `steps:` block.
fn workflow_with_steps(steps: &[&str]) -> String {
    format!(
        "jobs:\n  oracle:\n    runs-on: ubuntu-24.04\n    steps:\n{}\n",
        steps.join("\n")
    )
}

/// A workflow whose one job runs `steps`, parsed.
fn workflow_from(steps: &[&str]) -> Yaml {
    fixture(&workflow_with_steps(steps))
}

/// A step whose command separators survive YAML folding onto one script line.
fn folded_run(commands: &[&str]) -> String {
    format!(
        "      - run: >-\n          {}\n",
        commands.join(" &&\n          ")
    )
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
fn pdks_pin_must_be_read_and_exported_between_checkout_and_cache() {
    let check = |steps: &[&str]| check_pdks_pin(DEVICE_ORACLE_WORKFLOW, &workflow_from(steps));
    assert_eq!(check(&[CHECKOUT, PIN_READ, PDK_INSTALL]), Ok(()));
    let hardcoded = format!("      - run: echo PDKS_COMMIT={CHECKOUT_COMMIT}");
    let split_read = PIN_READ.replace(
        "tools/oracle/ngspice.lock)",
        "other.lock) && cat tools/oracle/ngspice.lock",
    );
    let split_export = PIN_READ.replace(" >>", " && echo unrelated >>");
    for (steps, drift) in [
        ([CHECKOUT, &hardcoded, PDK_INSTALL], format!("writes the commit {CHECKOUT_COMMIT}: the pdks commit is read from {ORACLE_PIN}")),
        ([PIN_READ, CHECKOUT, PDK_INSTALL], format!("reads the pdks commit at step 1, line 1, before its checkout at step 2: {ORACLE_PIN} is not there yet")),
        ([CHECKOUT, PDK_INSTALL, PIN_READ], "hands the pdks commit to the job at step 4, line 2, after the PDK install is cached at step 2".into()),
        ([CHECKOUT, &split_read, PDK_INSTALL], format!("reads no PDKS_REF from {ORACLE_PIN}")),
        ([CHECKOUT, &split_export, PDK_INSTALL], "does not hand the pdks commit to the job".into()),
    ] {
        assert_eq!(check(&steps), Err(format!("{DEVICE_ORACLE_WORKFLOW} {drift}")));
    }
}

/// The oracle restored from the cache `oracle.yml` fills.
const CACHE_RESTORE: &str = concat!(
    "      - name: Restore the cached oracle\n",
    "        uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9\n",
    "        with:\n",
    "          path: ~/.cache/capsaicin/oracle\n",
    "          key: oracle-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('tools/oracle/ngspice.lock', 'tools/oracle/ngspice', 'tools/oracle/install-lock.sh') }}",
);

/// The pinned oracle, built on a cache miss and checked against the pin.
const PROVIDE_ORACLE: &str = "      - run: tools/oracle/ngspice --version";

/// The probe values re-derived under the pinned oracle.
const PROBE_VALUES: &str = concat!(
    "      - name: Re-derive the expected values and compare\n",
    "        run: cargo test -p capsaicin-netlist --test probes -- --ignored\n",
    "        env:\n",
    "          CAPSAICIN_NGSPICE: ${{ github.workspace }}/tools/oracle/ngspice\n",
);

#[test]
fn no_workflow_runs_an_ngspice_that_is_not_the_pinned_oracle() -> Result<(), String> {
    if let Some(workflows) = workflows() {
        for (name, workflow) in workflows {
            check_no_system_ngspice(name, &workflow.yaml)?;
        }
    }
    Ok(())
}

#[test]
fn netlist_probe_values_are_rederived_under_the_pinned_oracle() {
    if let Some(workflow) = repo_workflow(NETLIST_WORKFLOW) {
        check_probe_job(workflow).unwrap_or_else(|drift| panic!("{drift}"));
    }
}

#[test]
fn matrix_oracle_selections_must_all_name_the_wrapper() {
    for path in [ORACLE, "/usr/bin/ngspice", "tools/oracle/ngspice-old"] {
        for matrix in [
            format!("NGSPICE: [{ORACLE}, {path}]"),
            format!("include: [{{NGSPICE: {ORACLE}}}, {{NGSPICE: {path}}}]"),
            format!("config: [{{NGSPICE: {path}}}]"),
            format!("include: [{{config: {{tools: [{{NGSPICE: {path}}}]}}}}]"),
        ] {
            let source =
                format!("jobs:\n  corpus:\n    strategy:\n      matrix:\n        {matrix}");
            let result = check_no_system_ngspice(CORPUS_WORKFLOW, &fixture(&source));
            assert_eq!(result.is_ok(), path == ORACLE, "{matrix}: {result:?}");
        }
    }
}

fn assert_oracle_source(workflow: &Yaml, drift: Option<String>) {
    let actual = check_no_system_ngspice("fixture", workflow);
    let expected = drift.map(|why| format!("fixture takes its ngspice from {why}"));
    assert_eq!(actual.err(), expected);
}

#[test]
fn probe_paths_must_name_the_pinned_oracle() {
    let workspace = "${{ github.workspace }}/tools/oracle/ngspice";
    let drift = Err(format!(
        "{NETLIST_WORKFLOW} does not hand the command the pinned oracle"
    ));
    for (path, allowed) in [
        (workspace, true),
        ("${{ github.workspace || '.' }}/tools/oracle/ngspice", true),
        (
            "${{ github.workspace || '/tmp' }}/tools/oracle/ngspice",
            false,
        ),
        ("${{github.workspace}}/tools/oracle/ngspice", true),
        ("${{ github.workspace }}/./tools/oracle/ngspice", true),
        ("${{github.workspace}}/tools/./oracle/ngspice", true),
        (ORACLE, true),
        ("./tools/oracle/ngspice", true),
        ("tools/./oracle/ngspice", true),
        ("ngspice", false),
        ("/usr/bin/ngspice", false),
        ("${{github.workspace}}/tools/oracle/ngspice-old", false),
        ("${{github.workspace}}tools/oracle/ngspice", false),
        ("${{runner.temp}}/tools/oracle/ngspice", false),
        ("tools/oracle/ngspice/.", false),
        ("tools/../tools/oracle/ngspice", false),
    ] {
        let probe = PROBE_VALUES.replace(workspace, path);
        let workflow = workflow_from(&[CHECKOUT, CACHE_RESTORE, PROVIDE_ORACLE, &probe]);
        let expected = if allowed { Ok(()) } else { drift.clone() };
        assert_eq!(check_probe_job(&workflow), expected, "{path}");
        if allowed {
            assert_oracle_source(&workflow, None);
        } else if matches!(path, "ngspice" | "/usr/bin/ngspice") {
            let drift = format!("a name that is not {ORACLE}: CAPSAICIN_NGSPICE={path}");
            assert_oracle_source(&workflow, Some(drift));
        }
    }
}

#[test]
fn installation_and_oracle_assignments_are_checked_per_command() {
    let oracle = "tools/oracle/ngspice --version";
    const SYSTEM: &str = "CAPSAICIN_NGSPICE=/usr/bin/ngspice cargo test";
    const INSTALL: &str = "sudo apt-get install -y ngspice";
    let fallback =
        "CAPSAICIN_NGSPICE=${{ github.workspace || '.' }}/tools/oracle/ngspice cargo test";
    for (first, second) in [
        ("sudo apt-get install -y bison", oracle),
        (fallback, oracle),
        (oracle, SYSTEM),
        (oracle, INSTALL),
        ("sudo apt-get update", INSTALL),
    ] {
        for (style, join) in [
            ("|", ""),
            (">-", " &&"),
            (">-", " ||"),
            (">-", ";"),
            (">-", " &"),
        ] {
            let script = format!("{style}\n            {first}{join}\n            {second}");
            let run = format!("      - run: {script}");
            let env = format!("      - run: cargo test\n        env:\n          PREPARE: {script}");
            for (step, prefix) in [(run, ""), (env, "PREPARE=")] {
                let drift = match second {
                    INSTALL => Some(format!("apt, not {ORACLE}: {second}")),
                    SYSTEM => Some(format!("a name that is not {ORACLE}: {prefix}{second}")),
                    _ => None,
                };
                assert_oracle_source(&workflow_from(&[&step]), drift);
            }
        }
    }
}

/// The steps that hand a script to the shell: a `run` line, a `run` block
/// and an `env` value.
fn carrying_steps(script: &str) -> [String; 3] {
    [
        format!("      - run: {script}"),
        format!("      - run: |\n          {script}"),
        format!("      - run: cargo test\n        env:\n          PREPARE: {script}"),
    ]
}

#[test]
fn ngspice_piped_into_an_apt_install_is_an_installation() {
    for (script, reported) in [
        (
            "echo ngspice | xargs sudo apt-get install -y",
            "echo ngspice | xargs sudo apt-get install -y",
        ),
        (
            "echo ngspice | cat | xargs sudo apt-get install -y",
            "echo ngspice | cat | xargs sudo apt-get install -y",
        ),
        (
            "sudo apt-get install -y ngspice | tee install.log",
            "sudo apt-get install -y ngspice | tee install.log",
        ),
        (
            "echo ngspice | xargs sudo apt-get install -y > install.log",
            "echo ngspice | xargs sudo apt-get install -y > install.log",
        ),
        (
            "echo ngspice |& xargs apt install -y",
            "echo ngspice | xargs apt install -y",
        ),
    ] {
        for step in carrying_steps(script) {
            assert_oracle_source(
                &workflow_from(&[&step]),
                Some(format!("apt, not {ORACLE}: {reported}")),
            );
        }
    }
}

#[test]
fn list_operators_keep_an_apt_install_apart_from_the_oracle() {
    let oracle = "tools/oracle/ngspice --version";
    for join in [" && ", " || ", "; ", " & "] {
        for script in [
            format!("sudo apt-get install -y bison{join}{oracle}"),
            format!("{oracle}{join}sudo apt-get install -y bison"),
        ] {
            for step in carrying_steps(&script) {
                assert_oracle_source(&workflow_from(&[&step]), None);
            }
        }
    }
}

#[test]
fn script_environment_objects_must_name_the_pinned_oracle() {
    for (path, allowed) in [("/usr/bin/ngspice", false), (ORACLE, true)] {
        let env = format!("const env = {{ ...process.env, CAPSAICIN_NGSPICE: '{path}' }};");
        let run = format!("      - run: |\n          node -e \"{env}\"");
        let action = format!(
            "      - uses: actions/github-script@v8\n        with:\n          script: |\n            {env}"
        );
        for step in [run, action] {
            let result = check_no_system_ngspice(NETLIST_WORKFLOW, &workflow_from(&[&step]));
            assert_eq!(result.is_ok(), allowed, "{step}: {result:?}");
        }
    }
}

#[test]
fn custom_shells_and_container_options_must_use_the_pinned_oracle() {
    for path in ["ngspice", "/usr/bin/ngspice", ORACLE] {
        let shell = format!("env CAPSAICIN_NGSPICE={path} bash {{0}}");
        let defaults = format!("defaults: {{run: {{shell: '{shell}'}}}}");
        let workflow = workflow_with_steps(&[PROBE_VALUES]);
        let container =
            format!("container: {{image: ubuntu:24.04, options: --env CAPSAICIN_NGSPICE={path}}}");
        for source in [
            format!("{workflow}        shell: {shell}\n"),
            workflow.replace("    steps:", &format!("    {defaults}\n    steps:")),
            format!("{defaults}\n{workflow}"),
            workflow.replace("    steps:", &format!("    {container}\n    steps:")),
        ] {
            let result = check_no_system_ngspice(NETLIST_WORKFLOW, &fixture(&source));
            assert_eq!(result.is_ok(), path == ORACLE, "{source}: {result:?}");
        }
    }
}

#[test]
fn action_inputs_are_checked_by_name_and_as_scripts() {
    let script = "await exec.exec('sudo', ['apt-get', 'install', '-y', 'ngspice'])";
    let system = "CAPSAICIN_NGSPICE=/usr/bin/ngspice";
    let unpinned = format!("a name that is not {ORACLE}: {system}");
    let install = format!("apt, not {ORACLE}: {script}");
    for (input, drift) in [
        (format!("CAPSAICIN_NGSPICE: {ORACLE}"), None),
        (system.replace('=', ": "), Some(unpinned)),
        (format!("script: {script}"), Some(install)),
    ] {
        let job = format!("jobs:\n  j:\n    uses: ./probe.yml\n    with:\n      {input}");
        let step = format!("      - uses: ./probe\n        with:\n          {input}");
        for source in [job, workflow_with_steps(&[&step])] {
            assert_oracle_source(&fixture(&source), drift.clone());
        }
    }
}

#[test]
fn probe_requires_the_exact_oracle_variable_in_its_own_environment() {
    let renamed = PROBE_VALUES.replace("CAPSAICIN_NGSPICE:", "UNUSED_NGSPICE:");
    let other_step =
        "      - run: echo done\n        env: {CAPSAICIN_NGSPICE: tools/oracle/ngspice}";
    let workflow = workflow_from(&[
        CHECKOUT,
        CACHE_RESTORE,
        PROVIDE_ORACLE,
        &renamed,
        other_step,
    ]);
    assert_eq!(
        check_probe_job(&workflow),
        Err(format!(
            "{NETLIST_WORKFLOW} does not hand the command the pinned oracle"
        ))
    );
}

#[test]
fn probe_cache_and_step_order_drifts_fail() {
    const OWN_KEY: &str = "oracle-${{ runner.os }}-${{ runner.arch }}-netlist";
    let own = CACHE_RESTORE.replace(
        &format!("key: {ORACLE_CACHE_KEY}"),
        &format!("key: {OWN_KEY}"),
    );
    for (steps, drift) in [
        ([CHECKOUT, &own, PROVIDE_ORACLE, PROBE_VALUES], format!("keys the oracle cache `{OWN_KEY}`, so it shares no build with oracle.yml: `{ORACLE_CACHE_KEY}`")),
        ([CHECKOUT, PROVIDE_ORACLE, CACHE_RESTORE, PROBE_VALUES], "restores the oracle cache at step 3, after the pinned oracle is provided at step 2, line 1".to_string()),
        ([CHECKOUT, CACHE_RESTORE, PROBE_VALUES, PROVIDE_ORACLE], "provides the pinned oracle at step 4, line 1, after the command runs at step 3, line 1".to_string()),
    ] {
        assert_eq!(check_probe_job(&workflow_from(&steps)), Err(format!("{NETLIST_WORKFLOW} {drift}")));
    }
}

#[test]
fn folded_probe_commands_must_provide_the_oracle_first() {
    let check = |commands: &[&str]| {
        let mut step = folded_run(commands);
        step.push_str("        env: {CAPSAICIN_NGSPICE: tools/oracle/ngspice}\n");
        check_probe_job(&workflow_from(&[CHECKOUT, CACHE_RESTORE, &step]))
    };
    let provide = "tools/oracle/ngspice --version";
    assert_eq!(check(&[provide, NETLIST_PROBES]), Ok(()));
    let missing = check(&[
        "test -x tools/oracle/ngspice",
        "cargo --version",
        NETLIST_PROBES,
    ]);
    assert_eq!(
        missing,
        Err(format!(
            "{NETLIST_WORKFLOW} does not provide the pinned oracle"
        ))
    );
    let drift = check(&[NETLIST_PROBES, provide]).unwrap_err();
    assert!(drift.contains("after the command runs"), "{drift}");
}

const FETCH: &str = "cargo run -q -p capsaicin-corpus -- fetch";
const VERIFY: &str = "cargo run -q -p capsaicin-corpus -- verify";
const ENV: &str = "eval \"$(cargo run -q -p capsaicin-corpus -- env)\"";
const COMPARE: &str = "CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo test -p capsaicin --test bsim4_oracle";

#[test]
fn corpus_compares_the_pinned_bsim4_decks_under_the_verified_pdks() {
    if let Some(workflow) = repo_workflow(CORPUS_WORKFLOW) {
        for check in [check_pinned_bsim4_job, check_corpus_paths] {
            check(CORPUS_WORKFLOW, workflow).unwrap_or_else(|drift| panic!("{drift}"));
        }
    }
}

#[test]
fn corpus_comparison_requires_verified_sources_and_the_pdk_environment() {
    let check = |steps: &[&str]| check_pinned_bsim4_job(CORPUS_WORKFLOW, &workflow_from(steps));
    let literal = |a: &str, b: &str| format!("      - run: |\n          {a}\n          {b}");
    let sources = literal(FETCH, VERIFY);
    let compare = literal(ENV, COMPARE);
    assert_eq!(check(&[CHECKOUT, &sources, &compare]), Ok(()));
    let flag_missing = format!("does not run `{BSIM4_ORACLE_TEST}` with {REQUIRE_PDK} set");
    let misplaced = folded_run(&[
        ENV,
        "CAPSAICIN_BSIM4_REQUIRE_PDK=1 cargo run -p capsaicin-corpus -- validate",
        BSIM4_ORACLE_TEST,
    ]);
    for (first, second, drift) in [
        (&literal(FETCH, &format!("# {VERIFY}")), &compare, "does not verify the sources against their pins"),
        (&sources, &literal(ENV, BSIM4_ORACLE_TEST), &flag_missing),
        (&sources, &misplaced, &flag_missing),
        (&sources, &literal("", COMPARE), "does not resolve the PDK variables from the manifest"),
        (&compare, &sources, "compares the pinned BSIM4 decks at step 2, line 2, before the sources are verified at step 3, line 2"),
        (&literal(VERIFY, FETCH), &compare, "verifies the sources at step 2, line 1, before it materializes them at step 2, line 2"),
    ] {
        assert_eq!(check(&[CHECKOUT, first, second]), Err(format!("{CORPUS_WORKFLOW} {drift}")));
    }
}

#[test]
fn folded_corpus_commands_must_prepare_the_sources_before_comparison() {
    let check = |commands: &[&str]| {
        check_pinned_bsim4_job(CORPUS_WORKFLOW, &workflow_from(&[&folded_run(commands)]))
    };
    let commands = [FETCH, VERIFY, ENV, COMPARE];
    assert_eq!(check(&commands), Ok(()));
    for (first, second, expected) in [
        (0, 1, "before it materializes them"),
        (1, 3, "before the sources are verified"),
        (2, 3, "before the PDK variables are resolved"),
    ] {
        let mut reversed = commands;
        reversed.swap(first, second);
        let drift = check(&reversed).expect_err(expected);
        assert!(drift.contains(expected), "{drift}");
    }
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
fn corpus_filters_must_include_the_bsim4_and_shared_oracle_sources() {
    let mut paths = vec!["corpus/**", "capsaicin-corpus/**", "tools/oracle/**"];
    paths.extend(CORPUS_BSIM4_PATHS);
    paths.extend(DEVICE_ORACLE_IDENTIFICATION);
    let check = |pull: &[&str], push: Option<&[&str]>| {
        check_corpus_paths(CORPUS_WORKFLOW, &fixture(&workflow_filtered_by(pull, push)))
    };
    assert_eq!(check(&paths, None), Ok(()));
    assert_eq!(check(&paths, Some(&paths)), Ok(()));
    for (missing, comparison) in [
        ("capsaicin/src/bsim4/**", "the pinned BSIM4 comparison"),
        ("device-oracle/**", "the CI-gate decks under the oracle"),
    ] {
        let lacking: Vec<_> = paths.iter().copied().filter(|p| *p != missing).collect();
        for (trigger, pull, push) in [
            ("pull_request", &lacking, &paths),
            ("push", &paths, &lacking),
        ] {
            let drift = format!("{CORPUS_WORKFLOW} filters {trigger} without `{missing}`: a change to it would not run {comparison}");
            assert_eq!(check(pull, Some(push)), Err(drift));
        }
    }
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
    for (name, workflow) in workflows {
        assert!(
            gates_merge_queue(&workflow.yaml),
            "{name} declares no event, or runs on pull requests without a merge_group trigger"
        );
    }
}

fn gates_merge_queue(workflow: &Yaml) -> bool {
    // A workflow with no event declared never runs, so it gates nothing.
    let events: Vec<Option<&str>> = match workflow.get("on").map(|on| &on.data) {
        Some(YamlDataOwned::Mapping(events)) => events.keys().map(|k| k.data.as_str()).collect(),
        Some(YamlDataOwned::Sequence(events)) => events.iter().map(|k| k.data.as_str()).collect(),
        Some(scalar) => vec![scalar.as_str()],
        None => Vec::new(),
    };
    let has = |event: &str| events.contains(&Some(event));
    !events.iter().all(Option::is_none) && (!has("pull_request") || has("merge_group"))
}

#[test]
fn pull_request_triggers_require_merge_group_in_every_event_form() {
    for (events, valid) in [
        ("pull_request", false),
        ("[push, pull_request]", false),
        ("{pull_request: null}", false),
        ("push", true),
        ("[pull_request, merge_group]", true),
        ("{pull_request: null, merge_group: null}", true),
        ("", false),
        ("[]", false),
        ("{}", false),
    ] {
        let workflow = fixture(&format!("on: {events}"));
        assert_eq!(gates_merge_queue(&workflow), valid, "{events}");
    }
    assert!(!gates_merge_queue(&fixture("name: no events declared")));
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
const PSP_MATRIX: &str = "tools/oracle/psp-matrix";
const PSP_DEVICE_CHECK: &str = "tools/oracle/psp-device --check";

/// Checks that the job of `oracle.yml` that runs the PSP and BSIM-CMG decks
/// waits for the oracle job and shares its cached build, provides the pinned
/// oracle and then its models, and only then runs the deck tests, on the
/// x86-64 image alone; and that the PSP block, which the pinned toolchain
/// compiles, is generated and compared once the oracle has confirmed the
/// expected deck and matrix files, or names the first line that drifts.
fn check_models_job(name: &str, job: &Yaml) -> Result<(), String> {
    let steps = job_steps(job);
    let needs = job.get("needs");
    if text(needs) != Some("oracle") && string_list(needs).as_deref() != Some(&["oracle"]) {
        return Err(format!(
            "{name} does not wait for the oracle job, so it shares none of its build"
        ));
    }
    if text(job.get("runs-on")) != Some(X86_64_IMAGE) {
        return Err(format!(
            "{name} runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary"
        ));
    }
    let key = oracle_cache_step(name, &steps, "the oracle job")?;
    let provide = first_run_match(&steps, &[ORACLE, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned oracle"))?;
    let models = first_run_match(&steps, &[ORACLE_MODELS, "--version"])
        .ok_or_else(|| format!("{name} does not provide the pinned models"))?;
    let run = first_run_match(&steps, &[ORACLE_MODELS_TEST])
        .ok_or_else(|| format!("{name} does not run the deck tests"))?;
    let matrix = first_run_position(&steps, |command| (command == PSP_MATRIX).then_some(0))
        .ok_or_else(|| format!("{name} does not compare the PSP matrix with its expected file"))?;
    let toolchain = first_run_match(&steps, &[INSTALL_TOOLCHAIN]).ok_or_else(|| {
        format!("{name} does not install the toolchain that compiles the PSP block")
    })?;
    let block = first_run_match(&steps, &[PSP_DEVICE_CHECK])
        .ok_or_else(|| format!("{name} does not generate and compare the PSP block"))?;
    if key > provide.step {
        return Err(format!(
            "{name} restores the oracle cache at step {}, after the pinned oracle is provided at {}",
            key + 1,
            provide.at()
        ));
    }
    if provide > models {
        let (models_at, provide_at) = models.locations(provide);
        return Err(format!(
            "{name} provides the models at {models_at}, before the oracle is provided at {provide_at}"
        ));
    }
    if toolchain > block {
        let (block_at, toolchain_at) = block.locations(toolchain);
        return Err(format!(
            "{name} installs the toolchain at {toolchain_at}, after the PSP block is generated at {block_at}"
        ));
    }
    for (check, label, fixture) in [
        (run, "the deck tests", "the expected file"),
        (matrix, "the PSP matrix", "the expected matrix"),
    ] {
        if models > check {
            let (check_at, models_at) = check.locations(models);
            return Err(format!(
                "{name} runs {label} at {check_at}, before the models are provided at {models_at}"
            ));
        }
        if check > block {
            let (block_at, check_at) = block.locations(check);
            return Err(format!(
                "{name} compares the PSP block at {block_at}, before the oracle confirmed {fixture} at {check_at}"
            ));
        }
    }
    Ok(())
}

#[test]
fn psp_and_bsimcmg_decks_run_under_the_pinned_oracle_and_its_models() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let models = field(workflow, &["jobs", MODELS_JOB]).expect("no models job");
    if let Err(drift) = check_models_job(ORACLE_WORKFLOW, models) {
        panic!("{drift}");
    }
}

#[test]
fn compiled_capacitor_records_are_checked_with_the_pinned_oracle() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let steps = job_steps(field(workflow, &["jobs", MODELS_JOB]).expect("no models job"));
    let models = first_run_match(&steps, &[ORACLE_MODELS, "--version"]).expect("no pinned models");
    let directory = "capsaicin-verilog-a-devices/tests/gmin_decks";
    let regenerate = first_run_match(&steps, &[directory, "update_expected.sh"])
        .expect("no compiled capacitor record regeneration");
    let compare = first_run_match(&steps, &["git diff --exit-code", directory])
        .expect("no compiled capacitor record comparison");
    let abort = first_run_match(&steps, &[directory, "check_incomplete_run.sh"])
        .expect("no compiled capacitor abort check");
    assert!(models < regenerate && regenerate < compare && compare < abort);
}

#[test]
fn the_mom_blocks_are_compared_after_the_decks_are_confirmed() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let steps = job_steps(field(workflow, &["jobs", MODELS_JOB]).expect("no models job"));
    let run = first_run_match(&steps, &[ORACLE_MODELS_TEST]).expect("no deck tests");
    let toolchain = first_run_match(&steps, &[INSTALL_TOOLCHAIN]).expect("no toolchain");
    let blocks = first_run_match(&steps, &["tools/oracle/mom-device --check"])
        .expect("the MoM capacitor blocks are not compared with the oracle");
    assert!(run < blocks && toolchain < blocks);
}

#[test]
fn bsimcmg_block_is_compared_with_the_pinned_models() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let steps = job_steps(field(workflow, &["jobs", MODELS_JOB]).expect("no models job"));
    let models = first_run_match(&steps, &[ORACLE_MODELS, "--version"]).expect("no pinned models");
    let install = first_run_match(&steps, &[INSTALL_TOOLCHAIN]).expect("no Rust toolchain");
    let block = first_run_match(
        &steps,
        &["tools/oracle/bsimcmg-device --check", "--asap7", "--keep"],
    )
    .expect("no BSIM-CMG comparison on the pinned ASAP7 cards");
    let retained = first_run_match(&steps, &["python3", "tools/oracle/test_asap7_grid.py"])
        .expect("no checks on the retained ASAP7 grid");
    assert!(models < block && install < block && block < retained);
}

#[test]
fn sg13_blocks_run_in_the_models_job_with_its_toolchain() {
    let Some(workflow) = repo_workflow(ORACLE_WORKFLOW) else {
        return;
    };
    let job = field(workflow, &["jobs", MODELS_JOB]).expect("no models job");
    let steps = job_steps(job);
    let install = first_run_match(&steps, &[INSTALL_TOOLCHAIN]).expect("no Rust toolchain");
    for command in [
        "tools/oracle/sg13-passives",
        "tools/oracle/sg13-wrappers",
        "tools/oracle/sg13-hbt",
        "tools/oracle/sg13-mos",
        "tools/oracle/sg13-psp",
        "tools/oracle/sg13-nqs",
    ] {
        let compare = first_run_match(&steps, &[command]).expect("no SG13G2 comparison");
        assert!(
            install < compare,
            "install the toolchain before emitting the blocks"
        );
    }
    let controls = first_run_match(&steps, &["python3", "tools/oracle/test_sg13_nqs.py"])
        .expect("no SG13G2 NQS control tests");
    let nqs = first_run_match(&steps, &["tools/oracle/sg13-nqs"]).expect("no NQS comparison");
    assert!(controls < nqs);
}

const MODELS_HEADER: &str = "    needs: oracle\n    runs-on: ubuntu-24.04\n";
const PROVIDE_MODELS: &str = "      - run: tools/oracle/osdi --version";
const MODELS_DECKS: &str = "      - run: tools/oracle/test-osdi.sh";
const MATRIX_DECK: &str = "      - run: tools/oracle/psp-matrix";
const INSTALL_TOOL: &str = "      - run: rustup toolchain install";
const PSP_BLOCK: &str = "      - run: tools/oracle/psp-device --check";

fn deck_job_of(header: &str, steps: &[&str]) -> Result<(), String> {
    let job = fixture(&format!("{header}    steps:\n{}", steps.join("\n")));
    check_models_job(ORACLE_WORKFLOW, &job)
}

#[test]
fn model_decks_require_the_shared_oracle_build_on_x86_64() {
    let steps = [
        CHECKOUT,
        CACHE_RESTORE,
        PROVIDE_ORACLE,
        PROVIDE_MODELS,
        MODELS_DECKS,
        MATRIX_DECK,
        INSTALL_TOOL,
        PSP_BLOCK,
    ];
    assert_eq!(deck_job_of(MODELS_HEADER, &steps), Ok(()));
    let own_key = "oracle-${{ runner.os }}-${{ runner.arch }}-models";
    let own_cache = CACHE_RESTORE.replace(ORACLE_CACHE_KEY, own_key);
    let mut own_steps = steps;
    own_steps[1] = &own_cache;
    let mut reversed = steps;
    reversed.swap(3, 4);
    // The block generated before the toolchain is there, and before the
    // oracle confirmed the expected file it is held to.
    let mut uncompiled = steps;
    uncompiled.swap(6, 7);
    let mut premature = steps;
    premature[4..].rotate_left(1);
    let mut premature_matrix = steps;
    premature_matrix[5..].rotate_left(1);
    let no_block = &steps[..7];
    let no_toolchain = [&steps[..6], &steps[7..]].concat();
    let no_matrix = [&steps[..5], &steps[6..]].concat();
    let mut recording = steps;
    recording[5] = "      - run: tools/oracle/psp-matrix --record";
    for (header, steps, drift) in [
        ("    runs-on: ubuntu-24.04\n", &steps[..], "does not wait for the oracle job, so it shares none of its build".into()),
        ("    needs: oracle\n    runs-on: ubuntu-24.04-arm\n", &steps[..], "runs off the x86-64 image, and the model compiler publishes no Linux arm64 binary".into()),
        (MODELS_HEADER, &own_steps[..], format!("keys the oracle cache `{own_key}`, so it shares no build with the oracle job: `{ORACLE_CACHE_KEY}`")),
        (MODELS_HEADER, &reversed[..], "runs the deck tests at step 4, line 1, before the models are provided at step 5, line 1".into()),
        (MODELS_HEADER, &uncompiled[..], "installs the toolchain at step 8, line 1, after the PSP block is generated at step 7, line 1".into()),
        (MODELS_HEADER, &premature[..], "compares the PSP block at step 7, line 1, before the oracle confirmed the expected file at step 8, line 1".into()),
        (MODELS_HEADER, &premature_matrix[..], "compares the PSP block at step 7, line 1, before the oracle confirmed the expected matrix at step 8, line 1".into()),
        (MODELS_HEADER, no_block, "does not generate and compare the PSP block".into()),
        (MODELS_HEADER, &no_toolchain[..], "does not install the toolchain that compiles the PSP block".into()),
        (MODELS_HEADER, &no_matrix[..], "does not compare the PSP matrix with its expected file".into()),
        (MODELS_HEADER, &recording[..], "does not compare the PSP matrix with its expected file".into()),
    ] {
        assert_eq!(deck_job_of(header, steps), Err(format!("{ORACLE_WORKFLOW} {drift}")));
    }
}

#[test]
fn folded_deck_commands_must_provide_the_oracle_and_models_first() {
    let provide = "tools/oracle/ngspice --version";
    let models = "tools/oracle/osdi --version";
    let check = |commands: &[&str]| {
        deck_job_of(
            MODELS_HEADER,
            &[CHECKOUT, CACHE_RESTORE, &folded_run(commands)],
        )
    };
    assert_eq!(
        check(&[
            provide,
            models,
            ORACLE_MODELS_TEST,
            PSP_MATRIX,
            INSTALL_TOOLCHAIN,
            PSP_DEVICE_CHECK
        ]),
        Ok(())
    );
    for (wrapper, first, second, missing) in [
        (ORACLE, "cargo --version", models, "oracle"),
        (ORACLE_MODELS, provide, "cargo --version", "models"),
    ] {
        let exists = format!("test -x {wrapper}");
        assert_eq!(
            check(&[&exists, first, second, ORACLE_MODELS_TEST]),
            Err(format!(
                "{ORACLE_WORKFLOW} does not provide the pinned {missing}"
            ))
        );
    }
    for (commands, expected) in [
        (
            [
                models,
                provide,
                ORACLE_MODELS_TEST,
                PSP_MATRIX,
                INSTALL_TOOLCHAIN,
                PSP_DEVICE_CHECK,
            ],
            "before the oracle is provided",
        ),
        (
            [
                provide,
                ORACLE_MODELS_TEST,
                models,
                PSP_MATRIX,
                INSTALL_TOOLCHAIN,
                PSP_DEVICE_CHECK,
            ],
            "before the models are provided",
        ),
        (
            [
                provide,
                models,
                ORACLE_MODELS_TEST,
                PSP_MATRIX,
                PSP_DEVICE_CHECK,
                INSTALL_TOOLCHAIN,
            ],
            "installs the toolchain at step 3, line 1, column",
        ),
        (
            [
                provide,
                models,
                PSP_MATRIX,
                INSTALL_TOOLCHAIN,
                PSP_DEVICE_CHECK,
                ORACLE_MODELS_TEST,
            ],
            "before the oracle confirmed the expected file",
        ),
    ] {
        let drift = check(&commands).expect_err(expected);
        assert!(drift.contains(expected), "{drift}");
    }
}

/// The lines of every `run` script of some steps.
fn run_lines(steps: Vec<&Yaml>) -> impl Iterator<Item = &str> {
    let scripts = steps.into_iter().filter_map(|step| text(step.get("run")));
    scripts.flat_map(str::lines).map(str::trim)
}

#[test]
fn benchmarks_run_in_their_own_workflow_never_in_the_test_job() {
    let (Some(workflow), Some(bench)) = (repo_workflow(WORKFLOW), repo_workflow(BENCH_WORKFLOW))
    else {
        return;
    };
    let test = field(workflow, &["jobs", "test"]).expect("no test job");
    // The debug form holds every parsed string, at any depth.
    assert!(
        !format!("{test:?}").contains("cargo bench"),
        "the test job runs a benchmark"
    );
    let job = field(bench, &["jobs", "bench"]).expect("no bench job");
    assert!(
        runs(job, INSTALL_TOOLCHAIN),
        "bench does not use the pinned toolchain"
    );
    assert!(
        run_lines(job_steps(job)).any(|line| line.starts_with("cargo bench ")),
        "bench does not run `cargo bench`"
    );
    assert!(runs(job, REPLAY_TEST), "bench does not replay a record");
    let parsed = format!("{workflow:?}");
    assert!(
        !parsed.contains("--ignored") && !parsed.contains("--include-ignored"),
        "the test job runs ignored tests, which launch a bench target"
    );
}

#[test]
fn the_benchmark_workflow_runs_the_documented_command() {
    let (Some(bench), Some(doc)) = (repo_workflow(BENCH_WORKFLOW), repo_file(BENCHMARKS_DOC))
    else {
        return;
    };
    let documented: Vec<&str> = doc.lines().map(str::trim).collect();
    let commands: Vec<&str> = run_lines(steps(bench))
        .filter(|line| line.starts_with("cargo bench "))
        .collect();
    assert!(
        !commands.is_empty(),
        "no `cargo bench` step in {BENCH_WORKFLOW}"
    );
    for target in ["placeholder", "bsim4_block"] {
        assert!(
            commands
                .iter()
                .any(|cmd| cmd.contains(&format!("--bench {target} "))),
            "{BENCH_WORKFLOW} does not run the {target} benchmark"
        );
    }
    for command in commands {
        assert!(
            documented.contains(&command),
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
        for table in manifest.split("[[bench]]").skip(1) {
            let mut lines = table.lines().skip(1).map(str::trim);
            let tests = lines
                .by_ref()
                .take_while(|line| !line.starts_with('['))
                .any(|line| line == "test = true");
            assert!(
                !tests,
                "{member}/Cargo.toml runs a bench target under `cargo test`"
            );
        }
    }
}
