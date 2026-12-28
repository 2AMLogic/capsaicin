//! Reads Verilog-A files through the whole front end from the command line
//! and reports what each stage makes of them: every diagnostic of the
//! preprocessor, the parser and the lowering, or what each module resolved
//! to. Nothing is evaluated.
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example resolve -- [-I DIR]... [-D NAME[=VALUE]]... [--module NAME] FILE
//! ```
//!
//! `FILE` is preprocessed, parsed and lowered in turn. A stage with a
//! diagnostic prints every diagnostic it collected, and the run fails there.
//! A run with none prints how many tokens and files the preprocessor read,
//! and for the module its nets, branches, parameters, aliases and
//! contributions: what the semantic resolution bound. With `--module` only
//! the named module is lowered; without it the file must hold exactly one.

use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_verilog_a::ast::Description;
use capsaicin_verilog_a::{Config, Define, FsProvider, Lowerer, Parser, Preprocessor};

fn main() -> ExitCode {
    let mut config = Config::default();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut module: Option<String> = None;
    let usage = || {
        eprintln!("usage: resolve [-I DIR]... [-D NAME[=VALUE]]... [--module NAME] FILE");
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "-I" || argument == "-D" {
            let Some(value) = arguments.next() else {
                eprintln!("{argument} needs an operand");
                return ExitCode::from(2);
            };
            configure(&mut config, &format!("{argument}{value}"));
        } else if argument.starts_with("-I") || argument.starts_with("-D") {
            configure(&mut config, &argument);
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
    let stream = match Preprocessor::new(config, Box::new(FsProvider)).preprocess_file(file) {
        Ok(stream) => stream,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let tokens = stream.tokens().len();
    let mut tree = match Parser::default().parse(stream) {
        Ok(tree) => tree,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let mut modules = tree
        .descriptions
        .iter()
        .filter_map(|description| match description {
            Description::Module(module) => Some(&module.name.text),
            _ => None,
        });
    let module_count = modules.clone().count();
    println!(
        "{}: {} tokens from {} files; {} modules",
        file.display(),
        tokens,
        tree.sources.files().len(),
        module_count
    );

    if let Some(name) = module {
        if !modules.any(|candidate| *candidate == name) {
            eprintln!("{}: no module named {}", file.display(), name);
            return ExitCode::FAILURE;
        }
        tree.descriptions.retain(|description| match description {
            Description::Module(module) => module.name.text == name,
            _ => true,
        });
    } else if module_count != 1 {
        eprintln!(
            "{}: {module_count} modules; name one with --module",
            file.display()
        );
        return ExitCode::FAILURE;
    }

    let models = match Lowerer::new().lower(&tree) {
        Ok(models) => models,
        Err(diagnostics) => {
            eprintln!("{diagnostics}");
            return ExitCode::FAILURE;
        }
    };
    let model = &models[0];
    println!(
        "module {} at {}: {} ports, {} nets, {} branches, {} parameters, {} aliases, {} contributions",
        model.name,
        tree.position(&model.site),
        model.ports.len(),
        model.nets.len(),
        model.branches.len(),
        model.parameters.len(),
        model.aliases.len(),
        model.contributions.len(),
    );
    ExitCode::SUCCESS
}

fn configure(config: &mut Config, argument: &str) {
    if let Some(path) = argument.strip_prefix("-I") {
        config.include_paths.push(PathBuf::from(path));
    } else if let Some(define) = argument.strip_prefix("-D") {
        let (name, value) = define.split_once('=').unwrap_or((define, ""));
        config.defines.push(Define::with_value(name, value));
    }
}
