//! The command line.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::bench::Arrangements;

pub const USAGE: &str = "\
USAGE:
    capsaicin-bench run [OPTIONS] --deck <DECK> --job <JOB>
    capsaicin-bench variants --job <JOB>
    capsaicin-bench derive [OPTIONS] --deck <DECK> --job <JOB> [--variant <ID>]
    capsaicin-bench workers

Run the sweep benchmark's reference side: the variants a job defines over a
deck, under the pinned ngspice oracle, in one or both reference arrangements,
and print the timings as JSON with their conditions.

OPTIONS (run):
    --deck <DECK>            the benchmark deck: a valid ngspice deck with a
                             .lib, a .temp and a .param line per swept axis,
                             and .meas cards for what each variant reports
    --job <JOB>              the sweep job file (.sweep lines)
    --library <PATH>         the swept library, in place of the path on the
                             deck's .lib line (default: the deck's own path,
                             relative to the deck)
    --arrangement <NAME>     processes, loop or both (default both)
    --workers <N>            processes at once for 'processes' (default: the
                             physical cores; `capsaicin-bench workers` prints it)
    --repeats <N>            runs per arrangement; the median is reported (default 3)
    --ngspice <PATH>         the oracle (default: $CAPSAICIN_NGSPICE, then $NGSPICE, else
                             the repository's tools/oracle/ngspice, else ngspice on PATH)
    --name <NAME>            the circuit's name in the report (default: the deck's)
    --output <FILE>          write the JSON to FILE instead of stdout
    --compact                one line of JSON instead of pretty-printed
    --work-dir <DIR>         where the derived decks go (default: a temporary
                             directory, removed afterwards); a given directory is kept
    --keep                   keep the derived decks and print where they are

OPTIONS (derive):
    --deck, --job            as above
    --variant <ID>           the variant whose deck to print (default 0)

EXIT CODES (run):
    0  every variant produced its figures of merit in every arrangement, and
       the arrangements agree
    2  usage error, or a deck, job or oracle that cannot be read
    3  a variant produced no figures of merit
    4  the arrangements disagree on a variant";

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub deck: PathBuf,
    pub job: PathBuf,
    pub library: Option<PathBuf>,
    pub variant: usize,
    pub name: Option<String>,
    pub arrangements: Arrangements,
    pub workers: usize,
    pub repeats: usize,
    pub ngspice: Option<String>,
    pub output: Option<PathBuf>,
    pub compact: bool,
    pub work_dir: Option<PathBuf>,
    pub keep: bool,
}

#[derive(Debug, PartialEq)]
pub enum Parsed {
    Run(Box<Options>),
    Variants(PathBuf),
    Derive(Box<Options>),
    Workers,
    Help,
    Usage(String),
}

pub fn usage(message: impl std::fmt::Display) -> Parsed {
    Parsed::Usage(format!("capsaicin-bench: {message}\n\n{USAGE}"))
}

fn value(args: &[OsString], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .map(|value| value.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn number(
    args: &[OsString],
    index: &mut usize,
    flag: &str,
    at_least: usize,
) -> Result<usize, String> {
    let text = value(args, index, flag)?;
    let number: usize = text
        .parse()
        .map_err(|_| format!("{flag} needs a number, not {text}"))?;
    if number < at_least {
        return Err(format!("{flag} must be at least {at_least}"));
    }
    Ok(number)
}

fn path(args: &[OsString], index: &mut usize, flag: &str) -> Result<PathBuf, String> {
    value(args, index, flag).map(PathBuf::from)
}

pub fn parse(args: &[OsString]) -> Parsed {
    match parse_inner(args) {
        Ok(parsed) => parsed,
        Err(message) => Parsed::Usage(message),
    }
}

fn parse_inner(args: &[OsString]) -> Result<Parsed, String> {
    let Some(command) = args.first().map(|arg| arg.to_string_lossy().into_owned()) else {
        return Err(format!("missing a command\n\n{USAGE}"));
    };
    match command.as_str() {
        "run" => {
            let options = parse_options(&args[1..], &["deck", "job"])?;
            Ok(Parsed::Run(Box::new(options)))
        }
        "variants" => {
            let options = parse_options(&args[1..], &["job"])?;
            Ok(Parsed::Variants(options.job))
        }
        "derive" => {
            let options = parse_options(&args[1..], &["deck", "job"])?;
            Ok(Parsed::Derive(Box::new(options)))
        }
        "workers" => Ok(Parsed::Workers),
        "-h" | "--help" | "help" => Ok(Parsed::Help),
        other => Err(format!("unknown command '{other}'\n\n{USAGE}")),
    }
}

/// The flags `run`, `variants` and `derive` share; `required` names the
/// flags the command cannot do without.
fn parse_options(args: &[OsString], required: &[&str]) -> Result<Options, String> {
    let mut options = Options {
        deck: PathBuf::new(),
        job: PathBuf::new(),
        library: None,
        variant: 0,
        name: None,
        arrangements: Arrangements::Both,
        workers: 0,
        repeats: 3,
        ngspice: None,
        output: None,
        compact: false,
        work_dir: None,
        keep: false,
    };
    let mut index = 0;
    let mut seen: Vec<String> = Vec::new();
    while index < args.len() {
        let arg = args[index].to_string_lossy().into_owned();
        seen.push(arg.trim_start_matches("--").to_owned());
        match arg.as_str() {
            "--deck" => options.deck = path(args, &mut index, &arg)?,
            "--job" => options.job = path(args, &mut index, &arg)?,
            "--library" => options.library = Some(path(args, &mut index, &arg)?),
            "--variant" => options.variant = number(args, &mut index, &arg, 0)?,
            "--name" => options.name = Some(value(args, &mut index, &arg)?),
            "--arrangement" => {
                options.arrangements = match value(args, &mut index, &arg)?.as_str() {
                    "processes" => Arrangements::Processes,
                    "loop" => Arrangements::Loop,
                    "both" => Arrangements::Both,
                    other => {
                        return Err(format!(
                            "--arrangement is processes, loop or both, not {other}"
                        ))
                    }
                };
            }
            "--workers" => options.workers = number(args, &mut index, &arg, 1)?,
            "--repeats" => options.repeats = number(args, &mut index, &arg, 1)?,
            "--ngspice" => options.ngspice = Some(value(args, &mut index, &arg)?),
            "--output" => options.output = Some(path(args, &mut index, &arg)?),
            "--work-dir" => options.work_dir = Some(path(args, &mut index, &arg)?),
            "--compact" => options.compact = true,
            "--keep" => options.keep = true,
            other => return Err(format!("unknown option '{other}'")),
        }
        index += 1;
    }
    for flag in required {
        if !seen.iter().any(|seen| seen == flag) {
            return Err(format!("--{flag} is required"));
        }
    }
    if options.workers == 0 {
        options.workers = default_workers();
    }
    Ok(options)
}

/// The default number of processes: one per physical core, since a SPICE
/// process is CPU-bound floating-point work and a second process on a
/// hyperthread of the same core gains little.
pub fn default_workers() -> usize {
    crate::host::physical_cores()
        .or_else(capsaicin_profile::procfs::logical_cpus)
        .unwrap_or(1) as usize
}
