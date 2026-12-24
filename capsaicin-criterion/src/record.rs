//! The record of a run: the eight fields `docs/benchmarks.md` requires of a
//! published number, printed before any.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};

use crate::format::gib;
use crate::host::{self, Hardware};
use crate::reference::{self, Reference};
use crate::time;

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

/// The command that reproduces the run, and the environment it needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// `NAME=value`, one per variable.
    pub environment: Vec<String>,
    /// The command line.
    pub line: String,
    /// Why the line may not rebuild what ran, when it is not the command
    /// cargo was given: cargo hands a bench binary nothing of its own
    /// arguments, so a process cargo did not start cannot say them.
    pub caveat: Option<String>,
}

/// The caveat of a command put together from the executable alone.
const NOT_CAPTURED: &str = "not reproducible from this record: the cargo command that built this run could not be read (this process was not started by `cargo bench`), so build options such as --features, --config or CARGO_* settings are not in it";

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

/// Reads the environment of a run of the bench target `bench` of the cargo
/// package `package`: the package of the crate that holds the target, which
/// its `main` names with `env!("CARGO_PKG_NAME")`.
pub fn probe(package: &str, bench: &str) -> Environment {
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
        command: run_command(package, bench),
        date: time::today(),
        hardware,
        commit,
        dirty,
    }
}

/// The command of this run: the one cargo was given, read from the parent
/// process, so `--features`, `--config` and the like replay; or, where the
/// parent is not `cargo bench`, the command rebuilt from the executable, with
/// a caveat that it may not be the one that ran.
fn run_command(package: &str, bench: &str) -> Command {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parent_cargo_args() {
        Some(cargo) => captured_command(&cargo, run_environment(std::env::vars_os()), &args),
        None => {
            let mut command = command(
                package,
                bench,
                std::env::current_exe()
                    .ok()
                    .as_deref()
                    .and_then(profile)
                    .as_deref(),
                std::env::var_os("RUSTFLAGS").as_deref(),
                &args,
            );
            command.caveat = Some(NOT_CAPTURED.to_owned());
            command
        }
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
    let mut command = environment.command.environment.join(" ");
    if !command.is_empty() {
        command.push(' ');
    }
    command.push_str(&environment.command.line);
    if let Some(caveat) = &environment.command.caveat {
        command.push('\n');
        command.push_str(caveat);
    }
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

/// The cargo profile `--profile` must name to rebuild the executable `exe`,
/// or `None` when it is the profile `cargo bench` uses unasked. Cargo keeps a
/// target's executable in `<target>/[<triple>/]<profile directory>/deps/` or,
/// under the build-directory layout of newer cargo, in
/// `<profile directory>/build/<package>/<hash>/out/`. The directory is `debug`
/// for `dev`, `release` for `release` and `bench`, and the profile's own name
/// for any other. `release` is read as `bench` because the two share a
/// directory; a `--profile release` run replays under `bench`, which differs
/// only where a manifest sets `[profile.bench]` apart.
pub fn profile(exe: &Path) -> Option<String> {
    let layout = exe
        .ancestors()
        .skip(1)
        .find(|dir| dir.ends_with("deps") || dir.ends_with("build"))?;
    let directory = layout.parent()?.file_name()?.to_str()?;
    match directory {
        "release" => None,
        "debug" => Some("dev".to_owned()),
        other => Some(other.to_owned()),
    }
}

/// The command that reruns the bench target `bench` of `package` as this
/// process ran, from the executable alone (what [`captured_command`] reads from
/// cargo itself is not here: `--features`, `--config`), under `profile` where it is not the default `bench` profile:
/// the arguments criterion received follow a `--`, and the environment a
/// number depends on comes first. Every value is quoted for a POSIX shell, so
/// the line replays as it prints.
pub fn command(
    package: &str,
    bench: &str,
    profile: Option<&str>,
    rustflags: Option<&OsStr>,
    args: &[String],
) -> Command {
    let mut environment = Vec::new();
    if let Some(flags) = rustflags {
        environment.push(format!("RUSTFLAGS={}", quoted(&flags.to_string_lossy())));
    }
    let mut line = String::from("cargo bench");
    if let Some(profile) = profile {
        line.push_str(&format!(" --profile {}", quoted(profile)));
    }
    line.push_str(&format!(
        " -p {} --bench {}",
        quoted(package),
        quoted(bench)
    ));
    let mut args = args.iter().filter(|arg| *arg != "--bench").peekable();
    if args.peek().is_some() {
        line.push_str(" --");
        for arg in args {
            line.push(' ');
            line.push_str(&quoted(arg));
        }
    }
    Command {
        environment,
        line,
        caveat: None,
    }
}

/// The environment variables that change what cargo builds, as `NAME=value`
/// words for a POSIX shell, in name order: `RUSTFLAGS`, and the
/// `CARGO_PROFILE_*` and `CARGO_BUILD_*` settings.
pub fn run_environment(
    vars: impl IntoIterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> Vec<String> {
    let mut found: Vec<(String, String)> = vars
        .into_iter()
        .filter_map(|(name, value)| {
            Some((
                name.into_string().ok()?,
                value.to_string_lossy().into_owned(),
            ))
        })
        .filter(|(name, _)| {
            name == "RUSTFLAGS"
                || name.starts_with("CARGO_PROFILE_")
                || name.starts_with("CARGO_BUILD_")
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|(name, value)| format!("{name}={}", quoted(&value)))
        .collect()
}

/// The command that reruns a run whose cargo arguments are `cargo` (the
/// words of `cargo bench ...` before any `--`, as [`cargo_bench_args`] reads
/// them): those arguments as given, then the arguments criterion received
/// after a `--`. Every value is quoted for a POSIX shell.
pub fn captured_command(cargo: &[String], environment: Vec<String>, args: &[String]) -> Command {
    let mut line = String::from("cargo");
    for word in cargo {
        line.push(' ');
        line.push_str(&quoted(word));
    }
    let mut args = args.iter().filter(|arg| *arg != "--bench").peekable();
    if args.peek().is_some() {
        line.push_str(" --");
        for arg in args {
            line.push(' ');
            line.push_str(&quoted(arg));
        }
    }
    Command {
        environment,
        line,
        caveat: None,
    }
}

/// The words cargo was given, from the argument vector `argv` of a process,
/// when it is `cargo bench`: everything between the program and the first
/// `--`. `None` for any other process, and for a `cargo` whose subcommand is
/// not `bench`.
pub fn cargo_bench_args(argv: &[String]) -> Option<Vec<String>> {
    let (program, rest) = argv.split_first()?;
    if Path::new(program).file_stem()?.to_str()? != "cargo" {
        return None;
    }
    let words: Vec<String> = rest
        .iter()
        .take_while(|word| *word != "--")
        .cloned()
        .collect();
    let mut words_iter = words.iter();
    let subcommand = loop {
        let word = words_iter.next()?;
        match word.as_str() {
            "--config" | "-Z" | "-C" => {
                words_iter.next();
            }
            w if w.starts_with('-') || w.starts_with('+') => {}
            w => break w,
        }
    };
    (subcommand == "bench").then_some(words)
}

/// The arguments of the process that started this one, when it is
/// `cargo bench` and the host lets a process read its parent's (Linux).
fn parent_cargo_args() -> Option<Vec<String>> {
    #[cfg(target_os = "linux")]
    {
        let parent = std::os::unix::process::parent_id();
        let raw = std::fs::read(format!("/proc/{parent}/cmdline")).ok()?;
        let raw = raw.strip_suffix(&[0]).unwrap_or(&raw);
        let argv: Vec<String> = raw
            .split(|byte| *byte == 0)
            .map(|word| String::from_utf8_lossy(word).into_owned())
            .collect();
        cargo_bench_args(&argv)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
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
