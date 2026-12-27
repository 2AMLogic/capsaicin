//! Emits the Rust device of a Verilog-A module from the command line: the
//! source text of one module file, as [`capsaicin_verilog_a::emit`] writes
//! it, on standard output.
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- [-I DIR]... [-D NAME[=VALUE]]... [--module NAME] FILE
//! ```
//!
//! `FILE` is read through the whole front end: preprocessed, parsed, lowered
//! and split. With `--module` it names the module to emit when the file holds
//! several; without it the file must hold exactly one. The path of `FILE`, as
//! written, is what the header of the output records as its source, so run
//! the command from the repository root with a repository-relative path.
//! The output is Rust that rustfmt lays out; the generated devices of
//! `capsaicin-verilog-a-devices` are written through it:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- FILE \
//!   | rustfmt --edition 2021 > capsaicin-verilog-a-devices/src/generated/MODULE.rs
//! ```
//!
//! An error names the module, the construct and where it stands.

use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_verilog_a::{Config, Define, FsProvider, Lowerer, Parser, Preprocessor};

fn main() -> ExitCode {
    let mut config = Config::default();
    let mut options = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut module: Option<String> = None;
    let usage = || {
        eprintln!("usage: emit [-I DIR]... [-D NAME[=VALUE]]... [--module NAME] FILE");
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "-I" || argument == "-D" {
            let Some(value) = arguments.next() else {
                eprintln!("{argument} needs an operand");
                return ExitCode::from(2);
            };
            let joined = format!("{argument}{value}");
            configure(&mut config, &joined);
            options.push(joined);
        } else if argument.starts_with("-I") || argument.starts_with("-D") {
            configure(&mut config, &argument);
            options.push(argument);
        } else if argument == "--module" {
            let Some(value) = arguments.next() else {
                eprintln!("--module needs a name");
                return ExitCode::from(2);
            };
            module = Some(value);
        } else if argument.starts_with('-') && argument != "-" {
            usage();
            return ExitCode::from(2);
        } else {
            files.push(PathBuf::from(argument));
        }
    }
    let [file] = files.as_slice() else {
        usage();
        return ExitCode::from(2);
    };
    let source = file.to_string_lossy().into_owned();
    let stream = match Preprocessor::new(config, Box::new(FsProvider)).preprocess_file(file) {
        Ok(stream) => stream,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let tree = match Parser::default().parse(stream) {
        Ok(tree) => tree,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let mut models = match Lowerer::new().lower(&tree) {
        Ok(models) => models,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let selected = match &module {
        Some(name) => models.iter_mut().find(|model| &model.name == name),
        None => {
            if models.len() != 1 {
                eprintln!(
                    "{}: {} modules; name one with --module",
                    file.display(),
                    models.len()
                );
                return ExitCode::FAILURE;
            }
            models.first_mut()
        }
    };
    let Some(model) = selected else {
        eprintln!(
            "{}: no module named {}",
            file.display(),
            module.unwrap_or_default()
        );
        return ExitCode::FAILURE;
    };
    match capsaicin_verilog_a::emit::emit_with_options(model, &source, &options) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let site = error.site();
            let position = site
                .as_ref()
                .map(|site| {
                    let mut text = tree.position(site);
                    for note in tree.notes(site) {
                        text.push_str(&format!("\n  {note}"));
                    }
                    text
                })
                .unwrap_or_else(|| "an unknown position".to_owned());
            eprintln!("{error}, at {position}");
            ExitCode::FAILURE
        }
    }
}

fn configure(config: &mut Config, argument: &str) {
    if let Some(path) = argument.strip_prefix("-I") {
        config.include_paths.push(PathBuf::from(path));
    } else if let Some(define) = argument.strip_prefix("-D") {
        let (name, value) = define.split_once('=').unwrap_or((define, ""));
        config.defines.push(Define::with_value(name, value));
    }
}
