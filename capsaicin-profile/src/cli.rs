use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

pub const DEFAULT_MIN_COVERAGE: f64 = 0.95;
pub const DEFAULT_RUNS: usize = 5;
pub const DEFAULT_CORPUS_OUTPUT: &str = "docs/profile/corpus";
pub const DEFAULT_SUMMARY_FILE: &str = "summary.json";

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
    /// Environment variables added to the oracle's environment.
    pub env: BTreeMap<String, String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            deck: PathBuf::new(),
            ngspice: None,
            cwd: None,
            no_spiceinit: false,
            output: None,
            compact: false,
            log: None,
            min_coverage: DEFAULT_MIN_COVERAGE,
            expect_version: None,
            env: BTreeMap::new(),
        }
    }
}

/// `capsaicin-profile corpus`: every deck of the manifest under the oracle.
#[derive(Debug, Clone, PartialEq)]
pub struct CorpusOptions {
    pub manifest: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub ngspice: Option<String>,
    pub only: Vec<String>,
    pub pdk: Option<String>,
    pub ci: bool,
    pub runs: usize,
    pub output: PathBuf,
    /// Remove the reports and summary an earlier run left in `output`.
    pub replace: bool,
}

/// `capsaicin-profile summarize`: the tables and `summary.json` of a
/// directory of corpus runs, re-derived from the committed reports.
#[derive(Debug, Clone, PartialEq)]
pub struct SummarizeOptions {
    pub dir: PathBuf,
    pub output: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
pub enum Parsed {
    Options(Box<Options>),
    Corpus(Box<CorpusOptions>),
    Summarize(Box<SummarizeOptions>),
    Help,
    Usage(String),
}

pub const USAGE: &str = "\
USAGE:
    capsaicin-profile [OPTIONS] <DECK>
    capsaicin-profile corpus [OPTIONS]
    capsaicin-profile summarize [OPTIONS] <DIR>

The first form runs one SPICE deck under the ngspice oracle with its
accounting enabled and prints where the wall time went as JSON.

    corpus      run every deck of corpus/manifest.toml (verified decks by
                default) several times, write one file of reports per deck
                and a summary.json, under --output
    summarize   read a directory the corpus command wrote, print the tables
                of docs/profile.md and write summary.json again from the
                reports

OPTIONS (one deck):
    --ngspice <PATH>        oracle executable (default: $CAPSAICIN_NGSPICE, then
                            $NGSPICE, else ngspice on PATH)
    --cwd <DIR>             working directory for the run (default: the deck's directory)
    --no-spiceinit          do not load .spiceinit (passes -n to ngspice)
    --output <FILE>         write the JSON to FILE instead of stdout
    --compact               one line of JSON instead of pretty-printed
    --log <FILE>            write the ngspice output (stdout, then stderr) to FILE
    --min-coverage <F>      exit 4 when the named phases cover less than F of the wall
                            time, 0 <= F <= 1 (default 0.95; 0 disables the check)
    --expect-version <S>    exit 5 unless the oracle banner version contains S

OPTIONS (corpus):
    --manifest <PATH>       corpus/manifest.toml, found upwards from here by default
    --home <DIR>            corpus home: $CAPSAICIN_CORPUS_HOME, else
                            $XDG_CACHE_HOME/capsaicin/corpus
    --ngspice <PATH>        oracle (default: $CAPSAICIN_NGSPICE, then $NGSPICE, else
                            the pinned tools/oracle/ngspice, else ngspice on PATH)
    --only <ID>             this deck only (repeatable)
    --pdk <ID>              decks of this PDK only
    --ci                    only the decks in the CI gate
    --runs <N>              runs per deck (default 5)
    --output <DIR>          where the reports go (default docs/profile/corpus); refused
                            when it already holds reports or a summary
    --replace               remove the reports and summary an earlier run left in
                            --output, once the selection is valid, then run

OPTIONS (summarize):
    --output <FILE>         where summary.json goes (default <DIR>/summary.json)

EXIT CODES:
    0  the deck ran, its accounting was read and coverage passed; every
       deck of the corpus ran with an accounting block; summarize wrote
    1  corpus: a deck failed, printed no accounting or exited non-zero
    2  usage error, deck or oracle not found, manifest or corpus home invalid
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

fn parse_option(
    options: &mut Options,
    decks: &mut Vec<PathBuf>,
    args: &[OsString],
    i: &mut usize,
) -> Result<(), String> {
    let arg = args[*i].to_string_lossy().into_owned();
    match arg.as_str() {
        "--no-spiceinit" => options.no_spiceinit = true,
        "--compact" => options.compact = true,
        "--ngspice" => {
            options.ngspice = Some(value_at(args, *i + 1, "--ngspice")?);
            *i += 1;
        }
        "--cwd" => {
            options.cwd = Some(PathBuf::from(value_at(args, *i + 1, "--cwd")?));
            *i += 1;
        }
        "--output" => {
            options.output = Some(PathBuf::from(value_at(args, *i + 1, "--output")?));
            *i += 1;
        }
        "--log" => {
            options.log = Some(PathBuf::from(value_at(args, *i + 1, "--log")?));
            *i += 1;
        }
        "--min-coverage" => {
            let text = value_at(args, *i + 1, "--min-coverage")?;
            let value = text
                .parse::<f64>()
                .ok()
                .filter(|v| (0.0..=1.0).contains(v))
                .ok_or_else(|| {
                    format!("--min-coverage needs a number between 0 and 1, got {text}")
                })?;
            options.min_coverage = value;
            *i += 1;
        }
        "--expect-version" => {
            options.expect_version = Some(value_at(args, *i + 1, "--expect-version")?);
            *i += 1;
        }
        other if other.starts_with('-') && other != "-" => {
            return Err(format!("unknown option {other}"))
        }
        _ => decks.push(PathBuf::from(&args[*i])),
    }
    Ok(())
}

fn parse(args: &[OsString]) -> Result<Parsed, String> {
    let mut options = Options::default();
    let mut decks = Vec::new();
    let mut i = 0;
    while i < args.len() {
        parse_option(&mut options, &mut decks, args, &mut i)?;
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

fn parse_corpus(args: &[OsString]) -> Result<Parsed, String> {
    let mut options = CorpusOptions {
        manifest: None,
        home: None,
        ngspice: None,
        only: Vec::new(),
        pdk: None,
        ci: false,
        runs: DEFAULT_RUNS,
        output: PathBuf::from(DEFAULT_CORPUS_OUTPUT),
        replace: false,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].to_string_lossy().into_owned();
        match arg.as_str() {
            "--manifest" => {
                options.manifest = Some(PathBuf::from(value_at(args, i + 1, "--manifest")?));
                i += 1;
            }
            "--home" => {
                options.home = Some(PathBuf::from(value_at(args, i + 1, "--home")?));
                i += 1;
            }
            "--ngspice" => {
                options.ngspice = Some(value_at(args, i + 1, "--ngspice")?);
                i += 1;
            }
            "--only" => {
                options.only.push(value_at(args, i + 1, "--only")?);
                i += 1;
            }
            "--pdk" => {
                options.pdk = Some(value_at(args, i + 1, "--pdk")?);
                i += 1;
            }
            "--ci" => options.ci = true,
            "--replace" => options.replace = true,
            "--runs" => {
                let text = value_at(args, i + 1, "--runs")?;
                options.runs = text
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n >= 1)
                    .ok_or_else(|| {
                        format!("--runs needs a whole number of at least 1, got {text}")
                    })?;
                i += 1;
            }
            "--output" => {
                options.output = PathBuf::from(value_at(args, i + 1, "--output")?);
                i += 1;
            }
            other => return Err(format!("unexpected argument {other}")),
        }
        i += 1;
    }
    Ok(Parsed::Corpus(Box::new(options)))
}

fn parse_summarize(args: &[OsString]) -> Result<Parsed, String> {
    let mut options = SummarizeOptions {
        dir: PathBuf::new(),
        output: None,
    };
    let mut dirs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].to_string_lossy().into_owned();
        match arg.as_str() {
            "--output" => {
                options.output = Some(PathBuf::from(value_at(args, i + 1, "--output")?));
                i += 1;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {other}"))
            }
            _ => dirs.push(PathBuf::from(&args[i])),
        }
        i += 1;
    }
    options.dir = match dirs.as_slice() {
        [dir] => dir.to_path_buf(),
        [] => return Err("no directory given".to_owned()),
        _ => return Err("only one directory may be given".to_owned()),
    };
    Ok(Parsed::Summarize(Box::new(options)))
}

pub fn parse_args(args: &[OsString]) -> Parsed {
    parse_args_result(args).unwrap_or_else(usage)
}

fn parse_args_result(args: &[OsString]) -> Result<Parsed, String> {
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        return Ok(Parsed::Help);
    }
    match args
        .first()
        .map(|a| a.to_string_lossy().into_owned())
        .as_deref()
    {
        Some("corpus") => parse_corpus(&args[1..]),
        Some("summarize") => parse_summarize(&args[1..]),
        _ => parse(args),
    }
}
