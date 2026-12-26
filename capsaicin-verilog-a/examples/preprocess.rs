//! Preprocesses Verilog-A files from the command line and reports what the
//! preprocessor makes of them: every diagnostic, or how many tokens and
//! files a run produced. Nothing is parsed.
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example preprocess -- [-I DIR]... [-D NAME[=VALUE]]... FILE...
//! ```
//!
//! Each `FILE` is one run: a macro defined in one file is not seen by the
//! next.

use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_verilog_a::{Config, Define, FsProvider, Preprocessor};

fn main() -> ExitCode {
    let mut config = Config::default();
    let mut files: Vec<PathBuf> = Vec::new();
    let usage = |option: &str| {
        eprintln!("unknown option {option}; expected -I DIR, -D NAME[=VALUE] or a file");
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(mut argument) = arguments.next() {
        if argument == "-I" || argument == "-D" {
            let Some(value) = arguments.next() else {
                eprintln!("{argument} needs an operand");
                return ExitCode::from(2);
            };
            argument.push_str(&value);
        }
        if let Some(path) = argument.strip_prefix("-I") {
            config.include_paths.push(PathBuf::from(path));
        } else if let Some(define) = argument.strip_prefix("-D") {
            let (name, value) = define.split_once('=').unwrap_or((define, ""));
            config.defines.push(Define::with_value(name, value));
        } else if argument.starts_with('-') && argument != "-" {
            usage(&argument);
            return ExitCode::from(2);
        } else {
            files.push(PathBuf::from(argument));
        }
    }
    if files.is_empty() {
        eprintln!("usage: preprocess [-I DIR]... [-D NAME[=VALUE]]... FILE...");
        return ExitCode::from(2);
    }
    let mut preprocessor = Preprocessor::new(config, Box::new(FsProvider));
    let mut failed = false;
    for file in files {
        match preprocessor.preprocess_file(&file) {
            Ok(stream) => println!(
                "{}: {} tokens from {} files",
                file.display(),
                stream.tokens().len(),
                stream.sources().files().len()
            ),
            Err(diagnostics) => {
                failed = true;
                eprintln!("{diagnostics}");
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
