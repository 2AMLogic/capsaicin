use std::ffi::OsString;
use std::io::{self, Write};

use capsaicin_profile::cli::{self, Parsed};
use capsaicin_profile::profile::{self, Profiled};

fn emit(profiled: &Profiled, options: &cli::Options) -> io::Result<i32> {
    if let Some(path) = &options.log {
        let mut file = std::fs::File::create(path)?;
        file.write_all(b"--- ngspice stdout ---\n")?;
        file.write_all(&profiled.stdout)?;
        file.write_all(b"\n--- ngspice stderr ---\n")?;
        file.write_all(&profiled.stderr)?;
        file.write_all(b"\n")?;
    }
    let json = if options.compact {
        serde_json::to_string(&profiled.report)?
    } else {
        serde_json::to_string_pretty(&profiled.report)?
    };
    match &options.output {
        Some(path) => std::fs::write(path, format!("{json}\n"))?,
        None => {
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "{json}")?;
        }
    }
    Ok(profile::exit_code(profiled))
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match cli::parse_args(&args) {
        Parsed::Help => println!("{}", cli::USAGE),
        Parsed::Usage(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
        Parsed::Options(options) => match profile::profile(&options) {
            Err(error) => {
                eprintln!("capsaicin-profile: {error}");
                std::process::exit(2);
            }
            Ok(profiled) => match emit(&profiled, &options) {
                Ok(code) => std::process::exit(code),
                Err(error) => {
                    eprintln!("capsaicin-profile: cannot write the report: {error}");
                    std::process::exit(2);
                }
            },
        },
        Parsed::Corpus(options) => {
            let argv: Vec<String> = std::env::args_os()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            match capsaicin_profile::corpus::run(&options, &argv) {
                Ok(outcome) => {
                    if outcome.failures == 0 {
                        std::process::exit(0);
                    } else {
                        eprintln!(
                            "capsaicin-profile: {} of {} runs failed",
                            outcome.failures,
                            outcome.decks * options.runs
                        );
                        std::process::exit(1);
                    }
                }
                Err(error) => {
                    eprintln!("capsaicin-profile: {error}");
                    std::process::exit(2);
                }
            }
        }
        Parsed::Summarize(options) => {
            if let Err(error) =
                capsaicin_profile::corpus::summarize(&options.dir, options.output.as_deref())
            {
                eprintln!("capsaicin-profile: {error}");
                std::process::exit(2);
            }
        }
    }
}
