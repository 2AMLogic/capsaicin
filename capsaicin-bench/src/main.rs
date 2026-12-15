use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

use capsaicin_bench::bench::{self, Request};
use capsaicin_bench::cli::{self, Parsed};
use capsaicin_bench::deck;
use capsaicin_bench::job;

fn read(path: &Path, what: &str) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read the {what} {}: {error}", path.display()))
}

fn emit(
    report: &capsaicin_bench::report::Report,
    output: &Option<std::path::PathBuf>,
    compact: bool,
) -> io::Result<()> {
    let json = if compact {
        serde_json::to_string(report)?
    } else {
        serde_json::to_string_pretty(report)?
    };
    match output {
        Some(path) => std::fs::write(path, format!("{json}\n")),
        None => writeln!(io::stdout().lock(), "{json}"),
    }
}

fn run(options: &cli::Options) -> i32 {
    let oracle = match capsaicin_bench::oracle::resolve(options.ngspice.as_deref()) {
        Ok(oracle) => oracle,
        Err(error) => {
            eprintln!("capsaicin-bench: {error}");
            return 2;
        }
    };
    let request = Request {
        deck: options.deck.clone(),
        job: options.job.clone(),
        library: options.library.clone(),
        name: options.name.clone(),
        arrangements: options.arrangements,
        workers: options.workers,
        repeats: options.repeats,
        oracle,
        work_dir: options.work_dir.clone(),
        keep: options.keep,
    };
    match bench::run(&request) {
        Err(error) => {
            eprintln!("capsaicin-bench: {error}");
            2
        }
        Ok(measured) => {
            let code = bench::exit_code(&measured.report);
            for arrangement in &measured.report.arrangements {
                eprintln!(
                    "capsaicin-bench: {} {:?}: {} variants in {:.3} s (median of {}), {} failed",
                    request.deck.display(),
                    arrangement.name,
                    arrangement.variants_expected,
                    arrangement.wall_s.median,
                    arrangement.repeats,
                    arrangement.variants_failed.len()
                );
                for failure in &arrangement.failures {
                    eprintln!("{failure}");
                }
            }
            if let Some(standalone) = &measured.report.standalone {
                eprintln!(
                    "capsaicin-bench: the deck on its own: {:.3} s, of which reading {:?} s and analysis {:?} s",
                    standalone.wall_s, standalone.netlist_loading_s, standalone.analysis_s
                );
            }
            if options.keep || options.work_dir.is_some() {
                eprintln!(
                    "capsaicin-bench: the derived decks are in {}",
                    measured.work_dir.display()
                );
            }
            match emit(&measured.report, &options.output, options.compact) {
                Ok(()) => code,
                Err(error) => {
                    eprintln!("capsaicin-bench: cannot write the report: {error}");
                    2
                }
            }
        }
    }
}

fn variants(job_path: &Path) -> i32 {
    let text = match read(job_path, "job") {
        Ok(text) => text,
        Err(error) => return fail(error),
    };
    let job = match job::parse(&text) {
        Ok(job) => job,
        Err(error) => return fail(format!("{}: {error}", job_path.display())),
    };
    println!("id\tcorner\ttemp\tparams\tseed");
    for variant in job.variants() {
        let params: Vec<String> = variant
            .params
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        println!(
            "{}\t{}\t{}\t{}\t{}",
            variant.id,
            variant.corner.as_deref().unwrap_or("-"),
            variant.temp.as_deref().unwrap_or("-"),
            if params.is_empty() {
                "-".to_owned()
            } else {
                params.join(",")
            },
            variant
                .seed
                .map_or_else(|| "-".to_owned(), |seed| seed.to_string())
        );
    }
    0
}

fn derive(options: &cli::Options) -> i32 {
    let deck = match read(&options.deck, "deck") {
        Ok(text) => text,
        Err(error) => return fail(error),
    };
    let text = match read(&options.job, "job") {
        Ok(text) => text,
        Err(error) => return fail(error),
    };
    let job = match job::parse(&text) {
        Ok(job) => job,
        Err(error) => return fail(format!("{}: {error}", options.job.display())),
    };
    let hooks = match deck::hooks(&deck, &job) {
        Ok(hooks) => hooks,
        Err(error) => return fail(format!("{}: {error}", options.deck.display())),
    };
    let variants = job.variants();
    let Some(variant) = variants.get(options.variant) else {
        return fail(format!(
            "{}: no variant {} (the job has {})",
            options.job.display(),
            options.variant,
            job.count()
        ));
    };
    let deck_dir = options.deck.parent().unwrap_or(Path::new("."));
    let body = deck::body(&deck, &hooks, variant, deck_dir);
    print!("{}", deck::process_deck(&body, &hooks, variant));
    0
}

fn fail(error: String) -> i32 {
    eprintln!("capsaicin-bench: {error}");
    2
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let code = match cli::parse(&args) {
        Parsed::Help => {
            println!("{}", cli::USAGE);
            0
        }
        Parsed::Usage(message) => {
            eprintln!("{message}");
            2
        }
        Parsed::Workers => {
            println!("{}", cli::default_workers());
            0
        }
        Parsed::Variants(job) => variants(&job),
        Parsed::Derive(options) => derive(&options),
        Parsed::Run(options) => run(&options),
    };
    std::process::exit(code);
}
