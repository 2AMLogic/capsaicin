//! Emits the Rust device of a Verilog-A module from the command line: the
//! source text of one module file, as [`capsaicin_verilog_a::emit`] writes
//! it, on standard output.
//!
//! ```text
//! cargo run -p capsaicin-verilog-a --example emit -- [-I DIR]... [-D NAME[=VALUE]]... [--require-integer NAME=VALUE]... [--module NAME] FILE
//! ```
//!
//! `FILE` is read through the whole front end: preprocessed, parsed, lowered
//! and split. With `--module` it names the module to emit when the file holds
//! several; without it the file must hold exactly one. The path of `FILE`, as
//! written, is what the header of the output records as its source, so run
//! the command from the repository root with a repository-relative path.
//! Use `--initial-simparam NAME=VALUE` for each known analysis-start value
//! needed by `$simparam` in an `@(initial_step)` body.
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
//!   [--require-integer NAME=VALUE]... [--module NAME] FILE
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
//! For a topology selected by preprocessing, `--require-integer NAME=VALUE`
//! narrows a public integer parameter to one value. Both instance binding
//! and block construction enforce the restriction alongside the source ranges.
//!
//! An error names the module, the construct and where it stands.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use capsaicin_verilog_a::ast::{ParameterKeyword, RangeKeyword};
use capsaicin_verilog_a::emit::Provenance;
use capsaicin_verilog_a::graph::Simparam;
use capsaicin_verilog_a::lower::{Bound, Interval, RangeBound};
use capsaicin_verilog_a::source::SourceMap;
use capsaicin_verilog_a::{
    Config, Define, FsProvider, Lowerer, Model, Parser, Preprocessor, Range, Type,
};

fn main() -> ExitCode {
    let mut config = Config::default();
    let mut options = Vec::new();
    let mut initial_simparams: Vec<Simparam> = Vec::new();
    let mut required = BTreeMap::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut module: Option<String> = None;
    let mut repository: Option<String> = None;
    let mut revision: Option<String> = None;
    let mut command: Option<String> = None;
    let mut statements: Vec<PathBuf> = Vec::new();
    let usage = || {
        eprintln!("usage: emit [-I DIR]... [-D NAME[=VALUE]]... [--initial-simparam NAME=VALUE]... [--require-integer NAME=VALUE]... [--module NAME] FILE");
        eprintln!("       add --repository OWNER/NAME --revision SHA --command COMMAND [--notice FILE]... for a pinned model");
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
        } else if argument == "--initial-simparam" {
            let Some(value) = arguments.next() else {
                eprintln!("--initial-simparam needs NAME=VALUE");
                return ExitCode::from(2);
            };
            let Some((name, number)) = value
                .split_once('=')
                .filter(|(name, _)| !name.is_empty())
                .and_then(|(name, number)| Some((name, number.parse::<f64>().ok()?)))
                .filter(|(_, number)| number.is_finite())
            else {
                eprintln!("--initial-simparam needs NAME=VALUE with a finite number");
                return ExitCode::from(2);
            };
            if initial_simparams
                .iter()
                .any(|parameter| parameter.name == name)
            {
                eprintln!("--initial-simparam repeats '{name}'");
                return ExitCode::from(2);
            }
            initial_simparams.push(Simparam {
                name: name.to_owned(),
                value: number,
            });
            options.push(argument);
            options.push(value);
        } else if argument == "--require-integer" {
            let Some(assignment) = arguments.next() else {
                eprintln!("--require-integer needs NAME=VALUE");
                return ExitCode::from(2);
            };
            let Some((name, value)) = assignment
                .split_once('=')
                .and_then(|(name, value)| value.parse::<i32>().ok().map(|value| (name, value)))
            else {
                eprintln!("expected NAME=INTEGER, got '{assignment}'");
                return ExitCode::from(2);
            };
            if required.insert(name.to_owned(), value).is_some() {
                eprintln!("duplicate --require-integer for '{name}'");
                return ExitCode::from(2);
            }
            options.extend([argument, assignment]);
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
    let mut models = match Lowerer::new().lower_with_initial_simparams(&tree, &initial_simparams) {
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
    for (name, value) in required {
        if let Err(error) = require_integer(model, &name, value) {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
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

/// Exclude the two open intervals either side of the required value. This
/// intersects the selector with the source ranges (additional `from` ranges
/// would form a union). All generated constructors use the same range checks.
fn require_integer(model: &mut Model, name: &str, value: i32) -> Result<(), String> {
    let index = model
        .parameter(name)
        .ok_or_else(|| format!("{}: unknown selector '{name}'", model.name))?;
    let parameter = &mut model.parameters[index];
    if parameter.ty != Type::Integer || parameter.keyword != ParameterKeyword::Parameter {
        return Err(format!(
            "{}: '{name}' must be an overridable integer parameter",
            model.name
        ));
    }
    let bound = Bound::Value(model.graph.integer(value, parameter.site.clone()));
    for (low, high) in [(Bound::NegInf, bound.clone()), (bound, Bound::Inf)] {
        parameter.ranges.push(Range {
            keyword: RangeKeyword::Exclude,
            bound: RangeBound::Interval(Interval {
                low,
                high,
                low_included: false,
                high_included: false,
            }),
            site: parameter.site.clone(),
        });
    }
    Ok(())
}

fn configure(config: &mut Config, argument: &str) {
    if let Some(path) = argument.strip_prefix("-I") {
        config.include_paths.push(PathBuf::from(path));
    } else if let Some(define) = argument.strip_prefix("-D") {
        let (name, value) = define.split_once('=').unwrap_or((define, ""));
        config.defines.push(Define::with_value(name, value));
    }
}

/// All comment text preceding the first directive or token. A licence may
/// follow a version line in a separate block comment.
fn leading_notice(text: &str) -> &str {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    let mut rest = text;
    loop {
        if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |(_, tail)| tail);
        } else if let Some(body) = rest.strip_prefix("/*") {
            rest = body.split_once("*/").map_or("", |(_, tail)| tail);
        } else {
            return text[..text.len() - rest.len()].trim_end();
        }
        rest = rest.trim_start();
    }
}

/// The opening notices, once each, in the order the preprocessor read them.
fn notices(sources: &SourceMap) -> Vec<String> {
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for file in sources.files() {
        let block: Vec<String> = leading_notice(&file.text)
            .lines()
            .map(|line| line.trim_end().to_owned())
            .collect();
        if !block.is_empty() && !blocks.contains(&block) {
            blocks.push(block);
        }
    }
    blocks.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_required_integer_intersects_the_declared_ranges() {
        use capsaicin_verilog_a::{MemProvider, Value};

        let source = "module m(); parameter integer mode = 1 from [0:3] exclude 2; endmodule";
        let stream = Preprocessor::new(Config::default(), Box::new(MemProvider::new()))
            .preprocess_str("m.va", source)
            .unwrap();
        let tree = Parser::default().parse(stream).unwrap();
        let original = Lowerer::new().lower(&tree).unwrap().remove(0);

        // An allowed value, a declared exclusion, and a value outside `from`.
        for required in [1, 2, 4] {
            let mut model = original.clone();
            require_integer(&mut model, "mode", required).unwrap();
            for value in -1..=4 {
                let overrides = [Some(Value::Integer(value))];
                assert_eq!(
                    model.parameter_values(300.15, &overrides).is_ok(),
                    value == required && (0..=3).contains(&value) && value != 2,
                    "required {required}, card requested {value}"
                );
            }
        }
    }

    #[test]
    fn pinned_header_carries_each_leading_notice_including_block_comments() {
        let mut sources = SourceMap::new();
        let fixture = "\u{feff}// Model 1\r\n\n/* Attribution\n   and conditions. */\n\n/* Credit */ module m(); endmodule";
        sources.add("device.va", fixture.into());
        sources.add("include.va", fixture.into());
        sources.add("bare.va", "module untouched(); endmodule".into());
        assert_eq!(
            notices(&sources),
            [
                "// Model 1",
                "",
                "/* Attribution",
                "   and conditions. */",
                "",
                "/* Credit */"
            ]
        );
    }
}
