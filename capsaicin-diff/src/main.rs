//! The `capsaicin-diff` command: compare two ngspice raw files against
//! tolerances, or list what a file holds.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use capsaicin_diff::compare::{self, CompareOptions, Tolerance, XScale};
use capsaicin_diff::raw::{self, Plot};

const USAGE: &str = "\
capsaicin-diff: compare two ngspice raw files against tolerances

usage: capsaicin-diff [options] <reference.raw> <actual.raw>
       capsaicin-diff --list <file.raw>

options:
  --atol <abs>                  absolute tolerance for every signal (default 1e-6)
  --rtol <rel>                  relative tolerance for every signal (default 1e-3)
  --tol <signal>=<atol>,<rtol>  tolerance for one signal (repeatable)
  --signals <a,b,...>           compare only these signals
  --x <name>                    independent variable (default: the first variable)
  --xscale lin|log              interpolate in the variable or in its logarithm
                                (default lin)
  --plot <n>                    plot to compare in a file holding several
  --quiet                       print only the failing signals
  --list                        print the plots and signals of a file
  -h, --help                    print this help

A signal passes when every aligned sample satisfies
|a - b| <= atol + rtol * |b|, with b from the reference.
Exit status: 0 all signals within tolerance, 1 a signal outside tolerance or
present in one file only, 2 an unreadable file or a usage error.";

const EXIT_FAIL: u8 = 1;
const EXIT_ERROR: u8 = 2;

enum Command {
    Compare {
        reference: PathBuf,
        actual: PathBuf,
        plot: Option<usize>,
        options: CompareOptions,
        quiet: bool,
    },
    List(PathBuf),
    Help,
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1).collect()) {
        Ok(Command::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::List(path)) => finish(list(&path)),
        Ok(Command::Compare {
            reference,
            actual,
            plot,
            options,
            quiet,
        }) => match run_compare(&reference, &actual, plot, &options, quiet) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(EXIT_FAIL),
            Err(message) => finish(Err(message)),
        },
        Err(message) => {
            eprintln!("capsaicin-diff: {message}\n\n{USAGE}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("capsaicin-diff: {message}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn parse(args: Vec<String>) -> Result<Command, String> {
    let mut files = Vec::new();
    let mut options = CompareOptions::default();
    let mut quiet = false;
    let mut list = false;
    let mut plot = None;
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        i += 1;
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(value) = &inline {
                return Ok(value.clone());
            }
            match args.get(i) {
                Some(value) => {
                    i += 1;
                    Ok(value.clone())
                }
                None => Err(format!("{flag} needs a value")),
            }
        };
        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "--list" => list = true,
            "--quiet" => quiet = true,
            "--atol" => options.default.atol = number(&value()?, flag)?,
            "--rtol" => options.default.rtol = number(&value()?, flag)?,
            "--tol" => options.per_signal.push(tolerance(&value()?)?),
            "--signals" => {
                let names: Vec<String> = value()?
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
                if names.is_empty() {
                    return Err("--signals needs at least one name".to_string());
                }
                options.signals = Some(names);
            }
            "--x" => {
                let name = value()?;
                if name.is_empty() {
                    return Err("--x needs a variable name".to_string());
                }
                options.x = Some(name);
            }
            "--xscale" => {
                options.xscale = match value()?.as_str() {
                    "lin" | "linear" => XScale::Linear,
                    "log" => XScale::Log,
                    other => return Err(format!("--xscale expects lin or log, got {other:?}")),
                };
            }
            "--plot" => {
                let value = value()?;
                plot = Some(value.parse().map_err(|_| {
                    format!("--plot expects a non-negative integer, got {value:?}")
                })?);
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            _ => files.push(PathBuf::from(arg)),
        }
    }
    if list {
        return match files.as_slice() {
            [path] => Ok(Command::List(path.clone())),
            [] => Err("--list needs one file".to_string()),
            _ => Err("--list takes one file".to_string()),
        };
    }
    match files.as_slice() {
        [reference, actual] => Ok(Command::Compare {
            reference: reference.clone(),
            actual: actual.clone(),
            plot,
            options,
            quiet,
        }),
        _ => Err("expected a reference and an actual raw file".to_string()),
    }
}

fn number(text: &str, flag: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("{flag} expects a finite number, got {text:?}"))
}

fn tolerance(text: &str) -> Result<(String, Tolerance), String> {
    let (name, values) = text
        .split_once('=')
        .ok_or_else(|| format!("--tol expects <signal>=<atol>,<rtol>, got {text:?}"))?;
    let (atol, rtol) = values
        .split_once(',')
        .ok_or_else(|| format!("--tol expects <signal>=<atol>,<rtol>, got {text:?}"))?;
    let atol = number(atol.trim(), "--tol atol")?;
    let rtol = number(rtol.trim(), "--tol rtol")?;
    if name.trim().is_empty() {
        return Err(format!("--tol needs a signal name, got {text:?}"));
    }
    Ok((name.trim().to_string(), Tolerance::new(atol, rtol)))
}

/// The selected plot of a file. A file holding several plots needs
/// `--plot`, so that no analysis is compared or ignored by accident.
fn load(path: &Path, plot: Option<usize>) -> Result<Plot, String> {
    let plots = raw::read_file_all(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match (plot, plots.len()) {
        (Some(n), _) => plots
            .into_iter()
            .nth(n)
            .ok_or_else(|| format!("{}: no plot {n}", path.display())),
        (None, 1) => Ok(plots.into_iter().next().expect("one plot")),
        (None, count) => Err(format!(
            "{}: holds {count} plots; choose one with --plot <n> for n below {count}",
            path.display()
        )),
    }
}

fn run_compare(
    reference: &Path,
    actual: &Path,
    plot: Option<usize>,
    options: &CompareOptions,
    quiet: bool,
) -> Result<bool, String> {
    let reference_plot = load(reference, plot)?;
    let actual_plot = load(actual, plot)?;
    let result = compare::compare(&reference_plot, &actual_plot, options)
        .map_err(|e| format!("{}: {e}", reference.display()))?;
    let report = Report {
        reference,
        actual,
        reference_plot: &reference_plot,
        actual_plot: &actual_plot,
        result: &result,
        xscale: options.xscale,
    };
    report.print(quiet);
    Ok(result.passed())
}

fn sci(value: f64) -> String {
    if value.is_nan() {
        "NaN".to_string()
    } else if value.is_infinite() {
        if value > 0.0 {
            "inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        format!("{value:.3e}")
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        one.to_string()
    } else {
        many.to_string()
    }
}

struct Report<'a> {
    reference: &'a Path,
    actual: &'a Path,
    reference_plot: &'a Plot,
    actual_plot: &'a Plot,
    result: &'a compare::Comparison,
    xscale: XScale,
}

impl Report<'_> {
    fn print(&self, quiet: bool) {
        let result = self.result;
        if !quiet {
            println!(
                "reference: {} ({}, {} points)",
                self.reference.display(),
                self.reference_plot
                    .plot_name
                    .as_deref()
                    .unwrap_or("unnamed plot"),
                self.reference_plot.n_points
            );
            println!(
                "actual:    {} ({}, {} points)",
                self.actual.display(),
                self.actual_plot
                    .plot_name
                    .as_deref()
                    .unwrap_or("unnamed plot"),
                self.actual_plot.n_points
            );
            let axis = match self.xscale {
                XScale::Linear => "linear",
                XScale::Log => "log",
            };
            println!(
                "x = {} ({axis} axis), overlap {} .. {}, {} {}",
                result.x_name,
                sci(result.range.0),
                sci(result.range.1),
                result.n_samples,
                plural(result.n_samples, "sample", "samples")
            );
            println!(
                "{:<16} {:>11} {:>11} {:>10} {:>10}  verdict",
                "signal", "max_abs", "max_rel", "atol", "rtol"
            );
        }
        for signal in &result.signals {
            let verdict = match &signal.worst {
                None => "ok".to_string(),
                Some(worst) => format!(
                    "FAIL at {}={} (limit {})",
                    result.x_name,
                    sci(worst.x),
                    sci(worst.limit)
                ),
            };
            self.row(
                quiet,
                signal.worst.is_some(),
                &signal.name,
                format!(
                    "{:>11} {:>11} {:>10} {:>10}  {verdict}",
                    sci(signal.max_abs),
                    sci(signal.max_rel),
                    sci(signal.tol.atol),
                    sci(signal.tol.rtol)
                ),
            );
        }
        for name in &result.only_in_reference {
            self.row(
                quiet,
                true,
                name,
                "FAIL: present only in the reference".to_string(),
            );
        }
        for name in &result.only_in_actual {
            self.row(
                quiet,
                true,
                name,
                "FAIL: present only in the actual run".to_string(),
            );
        }
        if result.passed() {
            println!("PASS");
        } else {
            let total =
                result.signals.len() + result.only_in_reference.len() + result.only_in_actual.len();
            let failed = total - result.signals.iter().filter(|s| s.passed()).count();
            println!(
                "FAIL: {failed} of {total} {} outside tolerance",
                plural(total, "signal", "signals")
            );
        }
    }

    fn row(&self, quiet: bool, failed: bool, name: &str, line: String) {
        if !quiet || failed {
            println!("{name:<16} {line}");
        }
    }
}

fn list(path: &Path) -> Result<(), String> {
    let plots = raw::read_file_all(path).map_err(|e| format!("{}: {e}", path.display()))?;
    println!(
        "{}: {} {}",
        path.display(),
        plots.len(),
        plural(plots.len(), "plot", "plots")
    );
    for (index, plot) in plots.iter().enumerate() {
        println!(
            "plot {index}: {} ({}), {} {}, {} points",
            plot.plot_name.as_deref().unwrap_or("unnamed plot"),
            if plot.is_complex() { "complex" } else { "real" },
            plot.variables.len(),
            plural(plot.variables.len(), "variable", "variables"),
            plot.n_points
        );
        if !plot.title.is_empty() {
            println!("  title:   {}", plot.title);
        }
        if let Some(command) = &plot.command {
            println!("  command: {command}");
        }
        for (index, variable) in plot.variables.iter().enumerate() {
            let extra = variable.extra.join(" ");
            let extra = if extra.is_empty() {
                String::new()
            } else {
                format!("  {extra}")
            };
            println!(
                "  {index:>3}  {:<16} {}{extra}",
                variable.name, variable.kind
            );
        }
    }
    Ok(())
}
