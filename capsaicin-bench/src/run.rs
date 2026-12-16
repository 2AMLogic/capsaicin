//! The two reference arrangements: one ngspice process per variant with every
//! core busy, and one process driving every variant in its control language.
//!
//! Both run the same derived decks and print one `VARIANT <id> <values>` line
//! per variant, so the runner can check that each variant produced a result
//! and that the two arrangements agree.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// How the arrangements invoke the oracle.
#[derive(Debug, Clone)]
pub struct Options {
    /// The oracle binary. The arrangements call it directly, without a
    /// wrapper, so that no wrapper start-up is charged to a variant.
    pub ngspice: PathBuf,
    /// The directory the processes run in: the deck's directory, so that the
    /// relative paths of a deck resolve as they do when it runs on its own.
    pub cwd: PathBuf,
    /// How many processes run at once in the process arrangement.
    pub workers: usize,
    /// How many times each arrangement is run.
    pub repeats: usize,
}

impl Options {
    pub fn ngspice_argv(deck: &Path) -> Vec<String> {
        vec![
            "-b".to_owned(),
            "-n".to_owned(),
            deck.to_string_lossy().into_owned(),
        ]
    }
}

/// What one variant printed, and what became of its process.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VariantOutcome {
    pub id: usize,
    /// The variant's figures of merit, or `None` when it printed none.
    pub values: Option<Vec<f64>>,
    /// The exit status of the process that ran it, when there was one.
    pub exit_code: Option<i32>,
    /// The process's wall time, start to exit, when there was one.
    pub wall_s: Option<f64>,
    /// The end of what the process wrote, for a variant that failed.
    pub tail: String,
}

/// The result of one arrangement, run `repeats` times.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// The wall time of each repetition, from the first spawn to the last exit.
    pub wall_s: Vec<f64>,
    /// The figures of merit of the last repetition, by variant id.
    pub variants: Vec<VariantOutcome>,
}

impl Outcome {
    /// The ids of the variants that printed no figures of merit.
    pub fn failed(&self) -> Vec<usize> {
        self.variants
            .iter()
            .filter(|variant| variant.values.is_none())
            .map(|variant| variant.id)
            .collect()
    }
}

/// One ngspice process per variant, `workers` at a time. The clock starts
/// before the first process is spawned and stops when the last one has exited.
pub fn run_processes(
    decks: &[(usize, PathBuf)],
    measures: usize,
    options: &Options,
) -> io::Result<Outcome> {
    let mut outcome = Outcome::default();
    for _ in 0..options.repeats {
        let started = Instant::now();
        let next = AtomicUsize::new(0);
        let runs: Vec<Vec<VariantOutcome>> = std::thread::scope(|scope| {
            let workers = options.workers.max(1).min(decks.len());
            let handles: Vec<_> = (0..workers)
                .map(|_| {
                    scope.spawn(|| {
                        let mut mine = Vec::new();
                        loop {
                            let index = next.fetch_add(1, Ordering::Relaxed);
                            let Some((id, deck)) = decks.get(index) else {
                                break;
                            };
                            mine.push(run_one(*id, deck, measures, options));
                        }
                        mine
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("a worker panicked"))
                .collect()
        });
        outcome.wall_s.push(started.elapsed().as_secs_f64());
        outcome.variants = runs.into_iter().flatten().collect();
        outcome.variants.sort_by_key(|variant| variant.id);
    }
    Ok(outcome)
}

fn run_one(id: usize, deck: &Path, measures: usize, options: &Options) -> VariantOutcome {
    let started = Instant::now();
    let mut variant = VariantOutcome {
        id,
        ..VariantOutcome::default()
    };
    match Command::new(&options.ngspice)
        .args(Options::ngspice_argv(deck))
        .current_dir(&options.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
    {
        Ok(output) => {
            variant.wall_s = Some(started.elapsed().as_secs_f64());
            variant.exit_code = output.status.code();
            let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            variant.values = parse_variant_line(&text, id, measures);
            if variant.values.is_none() {
                variant.tail = tail(&text);
            }
        }
        Err(error) => {
            variant.tail = format!("cannot start the oracle: {error}");
        }
    }
    variant
}

/// One process whose control block drives every variant. The clock starts at
/// the spawn and stops at the exit.
pub fn run_loop(
    driver: &Path,
    variants: usize,
    measures: usize,
    options: &Options,
) -> io::Result<Outcome> {
    let mut outcome = Outcome::default();
    for _ in 0..options.repeats {
        let started = Instant::now();
        let output = Command::new(&options.ngspice)
            .args(Options::ngspice_argv(driver))
            .current_dir(&options.cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        outcome.wall_s.push(started.elapsed().as_secs_f64());
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        let exit_code = output.status.code();
        outcome.variants = (0..variants)
            .map(|id| {
                let values = parse_variant_line(&text, id, measures);
                VariantOutcome {
                    id,
                    tail: if values.is_none() {
                        tail(&text)
                    } else {
                        String::new()
                    },
                    values,
                    exit_code,
                    wall_s: None,
                }
            })
            .collect();
    }
    Ok(outcome)
}

/// The `VARIANT <id> ...` line of one variant and its figures of merit.
pub fn parse_variant_line(text: &str, id: usize, measures: usize) -> Option<Vec<f64>> {
    let line = text.lines().find(|line| {
        let mut tokens = line.split_whitespace();
        tokens.next() == Some("VARIANT") && tokens.next() == Some(id.to_string().as_str())
    })?;
    let values: Vec<f64> = line
        .split_whitespace()
        .skip(2)
        .map(str::parse::<f64>)
        .collect::<Result<_, _>>()
        .ok()?;
    (values.len() == measures && values.iter().all(|value| value.is_finite())).then_some(values)
}

fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .rev()
        .take(10)
        .rev()
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variant_line_yields_its_finite_figures_of_merit() {
        let text = "VARIANT 0 1.5 2.5\nVARIANT 1 1e-3 4\nVARIANT 2 nan 1\nVARIANT 3 1\n";
        assert_eq!(parse_variant_line(text, 0, 2), Some(vec![1.5, 2.5]));
        assert_eq!(parse_variant_line(text, 1, 2), Some(vec![1e-3, 4.0]));
        assert_eq!(parse_variant_line(text, 2, 2), None);
        assert_eq!(parse_variant_line(text, 3, 2), None);
        assert_eq!(parse_variant_line(text, 4, 2), None);
    }

    #[test]
    fn the_oracle_is_called_in_batch_mode_without_a_spiceinit() {
        assert_eq!(
            Options::ngspice_argv(Path::new("/w/v0.cir")),
            vec!["-b", "-n", "/w/v0.cir"]
        );
    }
}
