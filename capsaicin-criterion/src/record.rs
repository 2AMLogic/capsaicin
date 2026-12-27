//! The record of a run: the eight fields `docs/benchmarks.md` requires of a
//! published number, printed before any.

use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};

use crate::format::gib;
use crate::host::{self, Hardware};
use crate::reference::{self, Reference};
use capsaicin_device_oracle::date;

/// The target features that, enabled, are named in the record.
const BEYOND_BASELINE: [&str; 6] = ["avx", "avx2", "fma", "avx512f", "sve", "sve2"];

/// The column a record's values start in, and its continuation lines keep.
const VALUE_COLUMN: usize = 15;

/// What one benchmark measures, in the terms of the protocol: the three
/// fields only its author can state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subject<'a> {
    /// The circuit: the deck by its manifest entry or its path, its device
    /// and node counts, the analysis and its settings; or what stands in for
    /// one, and why.
    pub circuit: &'a str,
    /// Where the clock starts and stops, and whether start-up, parsing and
    /// output are inside the timed region.
    pub timed: &'a str,
    /// How many threads each side ran with, and how that was fixed.
    pub threads: &'a str,
}

/// The invocation that built and started the run, captured from the cargo
/// process itself and never rebuilt from what the bench binary can see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// What `cargo bench` was given.
    Captured {
        /// `NAME=value`, one per variable of cargo's environment that changes
        /// the build.
        environment: Vec<String>,
        /// The command line, as a POSIX shell takes it.
        line: String,
    },
    /// The invocation could not be captured.
    Unreproducible {
        /// Why not.
        why: String,
    },
}

/// The variables, besides the `CARGO_*` families of [`changes_the_build`],
/// that change what cargo builds. `RUSTUP_TOOLCHAIN` is how a `+toolchain`
/// argument, which rustup consumes, reaches cargo.
const BUILD_VARIABLES: [&str; 8] = [
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_INCREMENTAL",
    "RUSTC",
    "RUSTC_BOOTSTRAP",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTC_WRAPPER",
    "RUSTFLAGS",
    "RUSTUP_TOOLCHAIN",
];

/// Everything the host and the checkout say about a run; [`probe`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    pub hardware: Hardware,
    /// The CPUs this process may use, where a cgroup limits them below the
    /// machine's.
    pub available_cpus: Option<u64>,
    /// The architecture and the operating system, as `x86_64 linux`.
    pub platform: String,
    /// The commit of the checkout.
    pub commit: Option<String>,
    /// Whether the checkout has uncommitted changes.
    pub dirty: Option<bool>,
    /// What `rustc --version` prints.
    pub rustc: Option<String>,
    /// The target features enabled beyond the target's baseline.
    pub target_features: Vec<String>,
    pub reference: Reference,
    pub command: Command,
    /// The day of the run, as `YYYY-MM-DD`.
    pub date: String,
}

/// Reads the environment of this run.
pub fn probe() -> Environment {
    let hardware = host::hardware();
    let root = repository_root();
    let (commit, dirty) = root.as_deref().map_or((None, None), git);
    let reference = root.as_deref().map_or_else(
        || Reference::Unresolved {
            why: "this tree is not a checkout of the repository".to_owned(),
        },
        reference::pinned,
    );
    Environment {
        platform: platform(),
        available_cpus: std::thread::available_parallelism()
            .ok()
            .and_then(|n| u64::try_from(n.get()).ok()),
        rustc: rustc_version(),
        target_features: target_features(),
        reference,
        command: invocation(),
        date: date::today(),
        hardware,
        commit,
        dirty,
    }
}

/// The record: one line per field, in the order of the protocol.
pub fn record(subject: &Subject, environment: &Environment) -> String {
    let mut text = String::from("capsaicin benchmark record (docs/benchmarks.md)\n");
    field(&mut text, "circuit:", subject.circuit);
    field(&mut text, "hardware:", &hardware(environment));
    field(&mut text, "threads:", subject.threads);
    let mut commit = environment
        .commit
        .clone()
        .unwrap_or_else(|| "unknown commit".to_owned());
    if environment.dirty == Some(true) {
        commit.push_str(" (with uncommitted changes)");
    }
    field(&mut text, "capsaicin:", &commit);
    let features = if environment.target_features.is_empty() {
        "none beyond the baseline".to_owned()
    } else {
        environment.target_features.join(", ")
    };
    field(
        &mut text,
        "rustc:",
        &format!(
            "{}; target features: {features}",
            environment
                .rustc
                .clone()
                .unwrap_or_else(|| "unknown version".to_owned())
        ),
    );
    let reference = match &environment.reference {
        Reference::Pinned {
            version,
            configure,
            pin,
        } => format!("ngspice {version}; configure {configure}; pin {pin}"),
        Reference::Unresolved { why } => {
            format!("unresolved: {why}; a number from this run is not published")
        }
    };
    field(&mut text, "reference:", &reference);
    let command = match &environment.command {
        Command::Captured { environment, line } => environment
            .iter()
            .chain([line])
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" "),
        Command::Unreproducible { why } => {
            format!("unreproducible: {why}; a number from this run is not published")
        }
    };
    field(&mut text, "command:", &command);
    field(&mut text, "timed:", subject.timed);
    field(
        &mut text,
        "repetitions:",
        "criterion samples each benchmark; the count, warm-up and measurement time are set by the command, and the table after the run gives the median, minimum and maximum per-iteration time over them",
    );
    field(&mut text, "date:", &environment.date);
    text
}

/// The hardware on one line: the CPU, the CPUs, the memory and the platform.
fn hardware(environment: &Environment) -> String {
    let host = &environment.hardware;
    let mut parts = vec![host.cpu.clone().unwrap_or_else(|| "unknown CPU".to_owned())];
    if let Some(cpus) = host.cpus {
        let mut count = format!("{cpus} logical CPUs");
        if let Some(available) = environment
            .available_cpus
            .filter(|available| *available < cpus)
        {
            count.push_str(&format!(" ({available} available to this process)"));
        }
        parts.push(count);
    }
    if let Some(kib) = host.memory_kib {
        parts.push(format!("{} memory", gib(kib)));
    }
    parts.push(match &host.kernel {
        Some(kernel) => format!("{} {kernel}", environment.platform),
        None => environment.platform.clone(),
    });
    parts.join("; ")
}

/// Appends `  key value` to `text`, each further line of `value` indented
/// under the first.
fn field(text: &mut String, key: &str, value: &str) {
    let value = value.trim();
    let pad = " ".repeat(VALUE_COLUMN);
    let indented = value.replace('\n', &format!("\n{pad}"));
    text.push_str(&format!("  {key:<12} {indented}\n"));
}

fn platform() -> String {
    format!("{} {}", std::env::consts::ARCH, std::env::consts::OS)
}

/// The root of the checkout the bench binary was built in, when it carries
/// the oracle's pin.
fn repository_root() -> Option<PathBuf> {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    let root = manifest.parent()?.to_path_buf();
    root.join("tools/oracle/ngspice.lock")
        .is_file()
        .then_some(root)
}

/// The commit the checkout is at, and whether it has uncommitted changes.
fn git(root: &Path) -> (Option<String>, Option<bool>) {
    let commit = git_output(root, ["rev-parse", "--short", "HEAD"]);
    let dirty = git_output(root, ["status", "--porcelain", "--"]).map(|status| !status.is_empty());
    (commit, dirty)
}

/// The trimmed standard output of `git` run with `args` in `root`, when it
/// exits successfully.
fn git_output(root: &Path, args: impl IntoIterator<Item = &'static str>) -> Option<String> {
    let mut process = Process::new("git");
    process.args(args).current_dir(root);
    output(&mut process)
}

fn rustc_version() -> Option<String> {
    output(Process::new("rustc").arg("--version"))
}

fn target_features() -> Vec<String> {
    BEYOND_BASELINE
        .iter()
        .copied()
        .filter(|feature| enabled(feature))
        .map(str::to_owned)
        .collect()
}

fn enabled(feature: &str) -> bool {
    match feature {
        "avx" => cfg!(target_feature = "avx"),
        "avx2" => cfg!(target_feature = "avx2"),
        "fma" => cfg!(target_feature = "fma"),
        "avx512f" => cfg!(target_feature = "avx512f"),
        "sve" => cfg!(target_feature = "sve"),
        "sve2" => cfg!(target_feature = "sve2"),
        _ => false,
    }
}

/// The command of a run started by the process with the argument vector
/// `argv` and the environment `vars`, each word as the operating system holds
/// it. It is captured when that process is `cargo bench`: every word after the
/// program, on both sides of any `--`, and the variables that change the
/// build. Anything else, or a word that cannot be printed as it is, is
/// [`Command::Unreproducible`].
pub fn captured(argv: &[Vec<u8>], vars: &[(Vec<u8>, Vec<u8>)]) -> Command {
    match capture(argv, vars) {
        Ok((environment, line)) => Command::Captured { environment, line },
        Err(why) => Command::Unreproducible { why },
    }
}

fn capture(argv: &[Vec<u8>], vars: &[(Vec<u8>, Vec<u8>)]) -> Result<(Vec<String>, String), String> {
    let not_cargo = || "this process was not started by `cargo bench`".to_owned();
    let (program, rest) = argv.split_first().ok_or_else(not_cargo)?;
    let program = String::from_utf8_lossy(program);
    if Path::new(program.as_ref())
        .file_stem()
        .is_none_or(|stem| stem != "cargo")
        || !is_bench(rest)
    {
        return Err(not_cargo());
    }
    let mut line = String::from("cargo");
    for word in rest {
        let word = printable(word).ok_or_else(|| {
            "an argument of cargo holds bytes a line of text cannot carry".to_owned()
        })?;
        line.push(' ');
        line.push_str(&quoted(word));
    }
    let mut found = Vec::new();
    for (name, value) in vars {
        let name = String::from_utf8_lossy(name);
        if !changes_the_build(&name) {
            continue;
        }
        let plain_name = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let value = printable(value).filter(|_| plain_name).ok_or_else(|| {
            format!("the variable {name:?} of cargo cannot be written on a command line")
        })?;
        found.push(format!("{name}={}", quoted(value)));
    }
    found.sort();
    Ok((found, line))
}

/// Whether the subcommand among cargo's arguments is `bench`.
fn is_bench(args: &[Vec<u8>]) -> bool {
    let mut words = args.iter().map(Vec::as_slice);
    while let Some(word) = words.next() {
        match word {
            b"--config" | b"--color" | b"-Z" | b"-C" => {
                words.next();
            }
            w if w.starts_with(b"-") || w.starts_with(b"+") => {}
            w => return w == b"bench",
        }
    }
    false
}

/// Whether the environment variable `name` changes what cargo builds.
fn changes_the_build(name: &str) -> bool {
    BUILD_VARIABLES.contains(&name)
        || ["CARGO_BUILD_", "CARGO_PROFILE_", "CARGO_UNSTABLE_"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        // The target directory moves the build without changing it.
        || (name.starts_with("CARGO_TARGET_") && name != "CARGO_TARGET_DIR")
}

/// `word` as text, when it is UTF-8 with no control character.
fn printable(word: &[u8]) -> Option<&str> {
    std::str::from_utf8(word)
        .ok()
        .filter(|word| !word.chars().any(char::is_control))
}

/// The command of this run, captured from the parent process: its argument
/// vector and the environment it was started with, which holds none of what
/// cargo sets for its own children. Only Linux lets a process read these.
fn invocation() -> Command {
    #[cfg(target_os = "linux")]
    {
        let parent = std::os::unix::process::parent_id();
        let read = |file: &str| -> Option<Vec<Vec<u8>>> {
            let raw = std::fs::read(format!("/proc/{parent}/{file}")).ok()?;
            let raw = raw.strip_suffix(&[0]).unwrap_or(&raw);
            Some(raw.split(|byte| *byte == 0).map(<[u8]>::to_vec).collect())
        };
        let (Some(argv), Some(environ)) = (read("cmdline"), read("environ")) else {
            return Command::Unreproducible {
                why: "the parent process could not be read".to_owned(),
            };
        };
        let vars: Vec<(Vec<u8>, Vec<u8>)> = environ
            .iter()
            .filter_map(|entry| {
                let at = entry.iter().position(|byte| *byte == b'=')?;
                Some((entry[..at].to_vec(), entry[at + 1..].to_vec()))
            })
            .collect();
        captured(&argv, &vars)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Command::Unreproducible {
            why: "this host does not let a process read the command that started it".to_owned(),
        }
    }
}

/// `value` as one word of a POSIX shell: bare when it holds only characters
/// the shell leaves alone, otherwise in single quotes.
fn quoted(value: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !value.is_empty() && value.chars().all(plain) {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

/// The trimmed standard output of a process that exited successfully.
fn output(process: &mut Process) -> Option<String> {
    let output = process
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    (output.status.success()).then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
