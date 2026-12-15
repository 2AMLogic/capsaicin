//! The JSON report: a measurement with the eight things every published
//! number carries (`docs/benchmarks.md`).

use serde::Serialize;

use crate::host::Host;
use crate::job::Job;
use crate::run::Outcome;

/// A finished measurement.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub tool: Tool,
    /// The day the measurement ran.
    pub date: String,
    pub circuit: Circuit,
    pub job: JobReport,
    pub hardware: Host,
    pub versions: Versions,
    pub command: CommandReport,
    /// What the clock covers, in words.
    pub timed_region: String,
    /// The arrangements that ran, in the order they ran.
    pub arrangements: Vec<ArrangementReport>,
    /// One run of the deck on its own, split into what it spends on reading
    /// the deck and its library and on the analysis.
    pub standalone: Option<Standalone>,
    /// Whether the two arrangements computed the same figures of merit.
    pub agreement: Option<Agreement>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

/// The circuit: the deck, its library, its analysis and what it measures.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Circuit {
    pub name: String,
    pub deck: String,
    pub deck_sha256: String,
    pub library: Option<Library>,
    /// The analysis cards of the deck.
    pub analyses: Vec<String>,
    /// The `.meas` cards: the figures of merit every variant reports.
    pub measures: Vec<String>,
    /// The unknowns ngspice counts for the deck, when a run reported them.
    pub equations: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Library {
    /// The library entry file the deck's `.lib` line names.
    pub path: String,
    pub sha256: String,
    /// The sections the job sweeps.
    pub sections: Vec<String>,
}

/// The sweep and how many variants it has.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JobReport {
    pub path: String,
    pub axes: Vec<String>,
    pub variants: usize,
    pub monte_carlo: Option<MonteCarlo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MonteCarlo {
    pub count: u32,
    pub seed: u64,
    pub variation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Versions {
    /// What the oracle's banner reports, `ngspice-47` for the pin.
    pub ngspice: String,
    pub ngspice_banner: Vec<String>,
    pub ngspice_sha256: String,
    /// The configure options of the pinned build, when the wrapper told them.
    pub configure: Option<String>,
    /// The pin the oracle was built from, when the wrapper told it.
    pub pin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CommandReport {
    pub argv: Vec<String>,
    pub cwd: String,
    /// The arguments every oracle process ran with.
    pub ngspice_argv: Vec<String>,
}

/// One arrangement, run `repeats` times.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ArrangementReport {
    /// `processes` or `loop`.
    pub name: String,
    pub description: String,
    /// How many threads ran the job: the process count for `processes`, one
    /// for `loop`; the pinned oracle is built without OpenMP.
    pub threads: usize,
    pub repeats: usize,
    pub wall_s: Stats,
    /// For `processes`, the wall time of one variant's own process, start to
    /// exit, over the variants of the last repetition.
    pub per_variant_s: Option<Stats>,
    pub variants_expected: usize,
    /// The variants that printed no figures of merit in the last repetition.
    pub variants_failed: Vec<usize>,
    /// Why the first failed variants failed.
    pub failures: Vec<String>,
    /// The figures of merit of the last repetition, by variant id.
    pub values: Vec<Values>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Values {
    pub id: usize,
    pub values: Vec<f64>,
}

/// The median with the minimum and maximum.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Stats {
    pub median: f64,
    pub min: f64,
    pub max: f64,
}

impl Stats {
    pub fn of(times: &[f64]) -> Stats {
        let mut sorted = times.to_vec();
        sorted.sort_by(|a, b| a.total_cmp(b));
        if sorted.is_empty() {
            return Stats::default();
        }
        let mid = sorted.len() / 2;
        Stats {
            median: if sorted.len().is_multiple_of(2) {
                (sorted[mid - 1] + sorted[mid]) / 2.0
            } else {
                sorted[mid]
            },
            min: sorted.first().copied().unwrap_or(0.0),
            max: sorted.last().copied().unwrap_or(0.0),
        }
    }
}

/// One run of the deck on its own, under the oracle's own accounting.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Standalone {
    /// From the spawn to the exit.
    pub wall_s: f64,
    /// ngspice's `Netlist loading time`: reading the deck and its library.
    pub netlist_loading_s: Option<f64>,
    /// ngspice's `Total analysis time`: everything from the first job to the
    /// last, including the operating point.
    pub analysis_s: Option<f64>,
    pub deck_lines: Option<u64>,
    pub equations: Option<u64>,
}

/// The figures of merit of the two arrangements, compared variant by variant.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Agreement {
    pub variants_compared: usize,
    pub max_abs_difference: f64,
    pub max_rel_difference: f64,
    pub agree: bool,
}

impl Report {
    /// The report with what is known before anything runs.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tool: Tool,
        circuit: Circuit,
        job_path: &str,
        job: &Job,
        host: Host,
        versions: Versions,
        command: CommandReport,
        notes: Vec<String>,
    ) -> Report {
        let axes = job
            .axes
            .iter()
            .map(|axis| match axis {
                crate::job::Axis::Lib { file, sections } => {
                    format!(".sweep lib={file}:{}", sections.join(","))
                }
                crate::job::Axis::Temp(values) => format!(".sweep temp={}", values.join(",")),
                crate::job::Axis::Param { name, values } => {
                    format!(".sweep param={name} {}", values.join(" "))
                }
                crate::job::Axis::MonteCarlo {
                    count,
                    seed,
                    variation,
                } => format!(".sweep monte_carlo count={count} seed={seed} variation={variation}"),
            })
            .collect();
        Report {
            tool,
            date: crate::host::date_utc(),
            circuit,
            job: JobReport {
                path: job_path.to_owned(),
                axes,
                variants: job.count(),
                monte_carlo: job.monte_carlo().map(|(count, seed, variation)| MonteCarlo {
                    count,
                    seed,
                    variation: variation.to_owned(),
                }),
            },
            hardware: host,
            versions,
            command,
            timed_region: "Process start to exit: start-up, reading the deck and its library, the analysis and its output are all inside. The derived decks are written before the clock starts.".to_owned(),
            arrangements: Vec::new(),
            standalone: None,
            agreement: None,
            notes,
        }
    }
}

impl ArrangementReport {
    /// The report of one arrangement from its outcome.
    pub fn from_outcome(
        name: &str,
        description: &str,
        threads: usize,
        outcome: &Outcome,
        expected: usize,
    ) -> ArrangementReport {
        let per_variant: Vec<f64> = outcome
            .variants
            .iter()
            .filter_map(|variant| variant.wall_s)
            .collect();
        let failures = outcome
            .variants
            .iter()
            .filter(|variant| variant.values.is_none())
            .take(3)
            .map(|variant| {
                format!(
                    "variant {} (exit {:?}):\n{}",
                    variant.id, variant.exit_code, variant.tail
                )
            })
            .collect();
        ArrangementReport {
            name: name.to_owned(),
            description: description.to_owned(),
            threads,
            repeats: outcome.wall_s.len(),
            wall_s: Stats::of(&outcome.wall_s),
            per_variant_s: (!per_variant.is_empty()).then(|| Stats::of(&per_variant)),
            variants_expected: expected,
            variants_failed: outcome.failed(),
            failures,
            values: outcome
                .variants
                .iter()
                .filter_map(|variant| {
                    variant.values.clone().map(|values| Values {
                        id: variant.id,
                        values,
                    })
                })
                .collect(),
        }
    }
}

/// Compare the figures of merit two arrangements computed, variant by variant.
/// A relative difference of `1e-9` is the tolerance.
pub fn agreement(a: &Outcome, b: &Outcome) -> Agreement {
    let mut result = Agreement {
        variants_compared: 0,
        max_abs_difference: 0.0,
        max_rel_difference: 0.0,
        agree: true,
    };
    for left in &a.variants {
        let Some(right) = b.variants.iter().find(|right| right.id == left.id) else {
            continue;
        };
        let (Some(x), Some(y)) = (&left.values, &right.values) else {
            continue;
        };
        result.variants_compared += 1;
        for (x, y) in x.iter().zip(y) {
            let abs = (x - y).abs();
            let scale = x.abs().max(y.abs()).max(1e-300);
            let rel = abs / scale;
            result.max_abs_difference = result.max_abs_difference.max(abs);
            result.max_rel_difference = result.max_rel_difference.max(rel);
            if rel > 1e-9 {
                result.agree = false;
            }
        }
    }
    result
}

/// The accounting lines of one standalone run, as ngspice prints them with
/// `-D acct`.
pub fn standalone(output: &str, wall_s: f64) -> Standalone {
    let number = |label: &str| {
        output.lines().find_map(|line| {
            line.trim()
                .strip_prefix(label)
                .and_then(|rest| rest.trim().parse::<f64>().ok())
        })
    };
    let integer = |label: &str| {
        output.lines().find_map(|line| {
            line.trim()
                .strip_prefix(label)
                .and_then(|rest| rest.trim().parse::<u64>().ok())
        })
    };
    Standalone {
        wall_s,
        netlist_loading_s: number("Netlist loading time ="),
        analysis_s: number("Total analysis time (seconds) ="),
        deck_lines: integer("Number of lines in the deck ="),
        equations: integer("Circuit Equations ="),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_the_median_with_the_extremes() {
        let stats = Stats::of(&[3.0, 1.0, 2.0]);
        assert_eq!(
            stats,
            Stats {
                median: 2.0,
                min: 1.0,
                max: 3.0
            }
        );
        let stats = Stats::of(&[4.0, 1.0, 3.0, 2.0]);
        assert_eq!(
            stats,
            Stats {
                median: 2.5,
                min: 1.0,
                max: 4.0
            }
        );
        assert_eq!(Stats::of(&[]), Stats::default());
    }

    #[test]
    fn agreement_compares_each_variant_once() {
        let outcome = |values: Vec<Option<f64>>| Outcome {
            wall_s: vec![],
            variants: values
                .into_iter()
                .enumerate()
                .map(|(id, value)| crate::run::VariantOutcome {
                    id,
                    values: value.map(|v| vec![v]),
                    ..crate::run::VariantOutcome::default()
                })
                .collect(),
        };
        let same = agreement(
            &outcome(vec![Some(1.0), Some(2.0)]),
            &outcome(vec![Some(1.0), Some(2.0)]),
        );
        assert_eq!(
            same,
            Agreement {
                variants_compared: 2,
                max_abs_difference: 0.0,
                max_rel_difference: 0.0,
                agree: true,
            }
        );
        let apart = agreement(
            &outcome(vec![Some(1.0), Some(2.0), None]),
            &outcome(vec![Some(1.0), Some(2.5)]),
        );
        assert_eq!(apart.variants_compared, 2);
        assert_eq!(apart.max_rel_difference, 0.2);
        assert!(!apart.agree);
    }

    #[test]
    fn the_standalone_split_is_read_from_the_accounting_block() {
        let output = "Number of lines in the deck = 18138\nNetlist loading time = 10.1293\n\
                      Circuit Equations = 12\nTotal analysis time (seconds) = 5.05749E-03\n";
        let split = standalone(output, 10.5);
        assert_eq!(split.wall_s, 10.5);
        assert_eq!(split.netlist_loading_s, Some(10.1293));
        assert_eq!(split.analysis_s, Some(5.05749e-3));
        assert_eq!(split.deck_lines, Some(18138));
        assert_eq!(split.equations, Some(12));
        let empty = standalone("nothing", 0.1);
        assert_eq!(empty.netlist_loading_s, None);
        assert_eq!(empty.equations, None);
    }
}
