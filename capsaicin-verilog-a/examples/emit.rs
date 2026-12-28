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
//! A model from a source pinned outside the repository, whose Rust is
//! never committed, names where it comes from:
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- [-I DIR]... [-D NAME[=VALUE]]... \
//!   --repository OWNER/NAME --revision SHA --command COMMAND [--notice FILE]... \
//!   [--module NAME] FILE
//! ```
//!
//! The three options go together. The header then names the repository, the
//! revision and the command that writes the file again, and carries the
//! notice each file the preprocessor read opens with, each notice once, in
//! place of the regeneration instruction of a committed device. Run it from
//! the root of the checkout with paths relative to that root, so that two
//! checkouts in different directories give the same text. A statement that
//! stands outside the files the preprocessor reads, in release notes for
//! example, is carried after those notices with `--notice`, which takes a
//! file holding the statement and nothing else.
//!
//! An error names the module, the construct and where it stands.

use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_verilog_a::emit::Provenance;
use capsaicin_verilog_a::source::SourceMap;
use capsaicin_verilog_a::{Config, Define, FsProvider, Lowerer, Parser, Preprocessor};

fn main() -> ExitCode {
    let mut config = Config::default();
    let mut options = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut module: Option<String> = None;
    let mut repository: Option<String> = None;
    let mut revision: Option<String> = None;
    let mut command: Option<String> = None;
    let mut statements: Vec<PathBuf> = Vec::new();
    let usage = || {
        eprintln!("usage: emit [-I DIR]... [-D NAME[=VALUE]]... [--module NAME] FILE");
        eprintln!("       emit [-I DIR]... [-D NAME[=VALUE]]... --repository OWNER/NAME --revision SHA --command COMMAND [--notice FILE]... [--module NAME] FILE");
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
        } else if argument == "--notice" {
            let Some(value) = arguments.next() else {
                eprintln!("--notice needs a file");
                return ExitCode::from(2);
            };
            statements.push(PathBuf::from(value));
        } else if ["--repository", "--revision", "--command"].contains(&argument.as_str()) {
            let Some(value) = arguments.next() else {
                eprintln!("{argument} needs a value");
                return ExitCode::from(2);
            };
            match argument.as_str() {
                "--repository" => repository = Some(value),
                "--revision" => revision = Some(value),
                _ => command = Some(value),
            }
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
    match [repository.as_ref(), revision.as_ref(), command.as_ref()] {
        [None, None, None] | [Some(_), Some(_), Some(_)] => {}
        _ => {
            eprintln!("--repository, --revision and --command go together");
            usage();
            return ExitCode::from(2);
        }
    }
    if !statements.is_empty() && repository.is_none() {
        eprintln!("--notice goes with --repository, --revision and --command");
        usage();
        return ExitCode::from(2);
    }
    let mut stated = Vec::new();
    for statement in &statements {
        match std::fs::read_to_string(statement) {
            Ok(text) => stated.extend(
                text.trim_start_matches('\u{feff}')
                    .lines()
                    .map(|line| line.trim_end().to_owned()),
            ),
            Err(error) => {
                eprintln!("{}: {error}", statement.display());
                return ExitCode::FAILURE;
            }
        }
    }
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
    let text = match (repository, revision, command) {
        (Some(repository), Some(revision), Some(command)) => {
            capsaicin_verilog_a::emit::emit_pinned(
                model,
                &source,
                &options,
                &Provenance {
                    repository,
                    revision,
                    command,
                    notices: [notices(&tree.sources), stated].concat(),
                },
            )
        }
        _ => capsaicin_verilog_a::emit::emit_with_options(model, &source, &options),
    };
    match text {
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

/// The notices of every file the preprocessor read, each once, in the order
/// it read them: the block of `//` lines a file opens with, after any blank
/// lines, its trailing blanks removed; a file that opens with anything else
/// adds none.
fn notices(sources: &SourceMap) -> Vec<String> {
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for file in sources.files() {
        let block: Vec<String> = file
            .text
            .strip_prefix('\u{feff}')
            .unwrap_or(&file.text)
            .lines()
            .skip_while(|line| line.trim().is_empty())
            .take_while(|line| line.starts_with("//"))
            .map(|line| line.trim_end().to_owned())
            .collect();
        if !block.is_empty() && !blocks.contains(&block) {
            blocks.push(block);
        }
    }
    blocks.into_iter().flatten().collect()
}
