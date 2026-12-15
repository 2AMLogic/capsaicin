use std::ffi::OsString;
use std::path::PathBuf;

pub const DEFAULT_MIN_COVERAGE: f64 = 0.95;

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub deck: PathBuf,
    pub ngspice: Option<String>,
    pub cwd: Option<PathBuf>,
    pub no_spiceinit: bool,
    pub output: Option<PathBuf>,
    pub compact: bool,
    pub log: Option<PathBuf>,
    pub min_coverage: f64,
    pub expect_version: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Parsed {
    Options(Box<Options>),
    Help,
    Usage(String),
}

pub const USAGE: &str = "\
USAGE:
    capsaicin-profile [OPTIONS] <DECK>

Run one SPICE deck under the ngspice oracle with its accounting enabled and
print where the wall time went as JSON.

OPTIONS:
    --ngspice <PATH>        oracle executable (default: $NGSPICE, else ngspice on PATH)
    --cwd <DIR>             working directory for the run (default: the deck's directory)
    --no-spiceinit          do not load .spiceinit (passes -n to ngspice)
    --output <FILE>         write the JSON to FILE instead of stdout
    --compact               one line of JSON instead of pretty-printed
    --log <FILE>            write the ngspice output (stdout, then stderr) to FILE
    --min-coverage <F>      exit 4 when the named phases cover less than F of the wall
                            time, 0 <= F <= 1 (default 0.95; 0 disables the check)
    --expect-version <S>    exit 5 unless the oracle banner version contains S
    -h, --help              show this help

EXIT CODES:
    0  the deck ran, its accounting was read and coverage passed
    2  usage error, deck or oracle not found
    3  the oracle failed or printed no accounting block
    4  coverage below --min-coverage
    5  oracle version does not match --expect-version";

fn usage(message: impl std::fmt::Display) -> Parsed {
    Parsed::Usage(format!("capsaicin-profile: {message}\n\n{USAGE}"))
}

fn value_at(args: &[OsString], index: usize, flag: &str) -> Result<String, String> {
    args.get(index)
        .map(|v| v.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn parse(args: &[OsString]) -> Result<Parsed, String> {
    let mut options = Options {
        deck: PathBuf::new(),
        ngspice: None,
        cwd: None,
        no_spiceinit: false,
        output: None,
        compact: false,
        log: None,
        min_coverage: DEFAULT_MIN_COVERAGE,
        expect_version: None,
    };
    let mut decks = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].to_string_lossy().into_owned();
        match arg.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "--no-spiceinit" => options.no_spiceinit = true,
            "--compact" => options.compact = true,
            "--ngspice" => {
                options.ngspice = Some(value_at(args, i + 1, "--ngspice")?);
                i += 1;
            }
            "--cwd" => {
                options.cwd = Some(PathBuf::from(value_at(args, i + 1, "--cwd")?));
                i += 1;
            }
            "--output" => {
                options.output = Some(PathBuf::from(value_at(args, i + 1, "--output")?));
                i += 1;
            }
            "--log" => {
                options.log = Some(PathBuf::from(value_at(args, i + 1, "--log")?));
                i += 1;
            }
            "--min-coverage" => {
                let text = value_at(args, i + 1, "--min-coverage")?;
                let value = text
                    .parse::<f64>()
                    .ok()
                    .filter(|v| (0.0..=1.0).contains(v))
                    .ok_or_else(|| {
                        format!("--min-coverage needs a number between 0 and 1, got {text}")
                    })?;
                options.min_coverage = value;
                i += 1;
            }
            "--expect-version" => {
                options.expect_version = Some(value_at(args, i + 1, "--expect-version")?);
                i += 1;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {other}"))
            }
            _ => decks.push(PathBuf::from(&args[i])),
        }
        i += 1;
    }
    let deck = match decks.as_slice() {
        [deck] => deck.to_path_buf(),
        [] => return Err("no deck given".to_owned()),
        _ => return Err("only one deck may be given".to_owned()),
    };
    options.deck = deck;
    Ok(Parsed::Options(Box::new(options)))
}

pub fn parse_args(args: &[OsString]) -> Parsed {
    parse(args).unwrap_or_else(usage)
}
