//! The summary of a directory of corpus runs, and the tables of
//! `docs/profile.md`. Everything here is a function of the committed files
//! alone, so the tables can be derived again without the oracle.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::corpus::{DeckRuns, ManifestRef, DECK_KIND};
use crate::report::{IntervalReport, PhasesReport, Report, RunReport, Tool};
use crate::runner::median;

pub const SUMMARY_SCHEMA_VERSION: u32 = 1;
pub const SUMMARY_KIND: &str = "capsaicin-profile-corpus-summary";

/// Below this wall time a run's coverage says nothing (process start-up
/// dominates) and its CPU utilization is not judged.
pub const MIN_JUDGED_WALL_S: f64 = 0.05;
/// Below this CPU utilization over its wall time a run counts as loaded.
pub const LOADED_CPU_UTILIZATION: f64 = 0.9;
/// Transient intervals shorter than this do not enter the CPU cross-check.
pub const MIN_JUDGED_INTERVAL_S: f64 = 0.1;
/// Plain batch runs longer than this do not enter the start-up cross-check.
pub const MAX_PLAIN_RUN_S: f64 = 1.0;

/// The phases in table order. `output` is absent for a deck without a
/// transient marker, whose post-analysis time is in `other`.
pub const TABLE_PHASES: [&str; 10] = [
    "parse",
    "setup",
    "load",
    "truncation",
    "factor",
    "solve",
    "reorder",
    "analysis_other",
    "output",
    "other",
];
/// The phases inside the oracle's `Total analysis time`.
pub const ANALYSIS_PHASES: [&str; 8] = [
    "setup",
    "load",
    "truncation",
    "factor",
    "solve",
    "reorder",
    "analysis_other",
    "sync",
];
/// The size classes, smallest first; any other name follows in order.
pub const SIZE_CLASS_ORDER: [&str; 4] = ["micro", "small", "medium", "large"];

/// Median, minimum and maximum of a set of runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub median: f64,
    pub min: f64,
    pub max: f64,
}

pub fn stats(values: &[f64]) -> Option<Stats> {
    let median = median(values)?;
    Some(Stats {
        median,
        min: values.iter().cloned().fold(f64::INFINITY, f64::min),
        max: values.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
    })
}

/// What the samples said about the transient intervals of a set of runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IntervalStats {
    pub runs: usize,
    pub interval_s_min: f64,
    pub interval_s_max: f64,
    /// CPU time over wall time between the bracketing samples.
    pub cpu_over_wall_min: f64,
    pub cpu_over_wall_median: f64,
    pub cpu_over_wall_max: f64,
    pub on_cpu_fraction_min: f64,
    pub schedstat_runs: usize,
    pub tick_runs: usize,
}

fn empty_interval_stats() -> IntervalStats {
    IntervalStats {
        runs: 0,
        interval_s_min: 0.0,
        interval_s_max: 0.0,
        cpu_over_wall_min: 0.0,
        cpu_over_wall_median: 0.0,
        cpu_over_wall_max: 0.0,
        on_cpu_fraction_min: 0.0,
        schedstat_runs: 0,
        tick_runs: 0,
    }
}

/// Cost per Newton iteration, from the medians.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerIteration {
    pub iterations: u64,
    pub load_us: f64,
    pub truncation_us: f64,
    pub factor_us: f64,
    pub solve_us: f64,
    pub analysis_other_us: f64,
    /// `load` per iteration and device, in nanoseconds.
    pub load_ns_per_device: Option<f64>,
}

/// One deck over its runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeckSummary {
    pub id: String,
    pub title: String,
    pub pdk: String,
    pub size_class: String,
    pub analyses: Vec<String>,
    pub devices: u32,
    pub nodes: u32,
    pub runtime: String,
    pub ci: bool,
    pub licence: String,
    pub mode: String,
    /// `ok` when every run printed an accounting block and exited 0,
    /// `partial` when some did, `failed` when none did.
    pub status: String,
    pub runs: usize,
    pub ok_runs: usize,
    pub equations: Option<u64>,
    pub iterations: Option<u64>,
    pub accepted_timepoints: Option<u64>,
    pub deck_lines: Option<u64>,
    pub wall_s: Option<Stats>,
    pub phases_s: BTreeMap<String, Stats>,
    /// Each phase's median over the median wall time.
    pub shares: BTreeMap<String, f64>,
    pub coverage: Option<Stats>,
    pub cpu_utilization: Option<Stats>,
    pub on_cpu_fraction: Option<Stats>,
    pub peak_threads: u64,
    pub loaded_runs: usize,
    pub transient_interval: Option<IntervalStats>,
    pub per_iteration: Option<PerIteration>,
    pub fallback_reason: Option<String>,
    /// No transient marker: start-up and the time after the analysis are
    /// one number, `other`.
    pub unsplit: bool,
}

/// A group of decks (a size class or a PDK) with its time added up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupSummary {
    pub name: String,
    pub decks: usize,
    pub unsplit_decks: usize,
    pub wall_s_sum: f64,
    pub wall_s_median_deck: f64,
    pub wall_s_min_deck: f64,
    pub wall_s_max_deck: f64,
    pub analysis_s_sum: f64,
    /// Sum of the phase medians over the sum of the wall medians.
    pub shares_weighted: BTreeMap<String, f64>,
    /// The median over the decks of each deck's share.
    pub shares_median_deck: BTreeMap<String, f64>,
    /// Sum of the phase medians over the sum of the analysis medians.
    pub shares_within_analysis: BTreeMap<String, f64>,
    pub coverage_weighted: f64,
    pub on_cpu_fraction_min: f64,
    pub cpu_utilization_min: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OracleSummary {
    pub path: String,
    pub version: String,
    pub creation_date: Option<String>,
    pub executable_sha256: String,
    pub solver: Option<String>,
    pub configure: Option<String>,
    pub pin: Option<String>,
    /// Whether the repository's wrapper `tools/oracle/ngspice` provided it.
    pub pinned: bool,
    pub banner: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostSummary {
    pub cpu: Option<String>,
    pub physical_cores: Option<u64>,
    pub logical_cpus: Option<u64>,
    pub memory_kb: Option<u64>,
    pub kernel: Option<String>,
    pub governor: Option<String>,
    pub loadavg_1m_start: Option<f64>,
    pub loadavg_1m_end: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrossChecks {
    pub runs: usize,
    pub ok_runs: usize,
    pub peak_threads: u64,
    /// Ok runs at least `MIN_JUDGED_WALL_S` long.
    pub judged_runs: usize,
    /// Judged runs below `LOADED_CPU_UTILIZATION`.
    pub loaded_runs: usize,
    pub cpu_utilization_min: f64,
    pub cpu_utilization_median: f64,
    pub on_cpu_fraction_min: f64,
    pub on_cpu_fraction_median: f64,
    pub transient_intervals: IntervalStats,
    /// Of the plain batch runs at most `MAX_PLAIN_RUN_S` long that the
    /// fallback decks were refused by: their wall time minus the rerun's
    /// `parse` plus `other`.
    pub plain_runs: Option<Stats>,
    pub plain_runs_counted: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub schema_version: u32,
    pub kind: String,
    pub tool: Tool,
    pub measured_start_utc: String,
    pub measured_end_utc: String,
    pub manifest: Option<ManifestRef>,
    pub decks_total: usize,
    pub oracle: Option<OracleSummary>,
    pub host: Option<HostSummary>,
    pub runs_per_deck: BTreeMap<String, usize>,
    pub modes: BTreeMap<String, usize>,
    /// The invocation that wrote the deck files, when they name one.
    pub command: Option<Vec<String>>,
    pub decks: Vec<DeckSummary>,
    pub classes: Vec<GroupSummary>,
    pub pdks: Vec<GroupSummary>,
    pub cross_checks: CrossChecks,
    pub notes: Vec<String>,
}

/// Every deck file under `dir`, sorted by deck id. `summary.json` is not a
/// deck file.
pub fn load_dir(dir: &Path) -> Result<Vec<DeckRuns>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<std::path::PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter(|path| path.file_name().is_some_and(|n| n != "summary.json"))
        .collect();
    files.sort();
    let mut decks = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let deck: DeckRuns =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if deck.kind != DECK_KIND {
            return Err(format!("{}: not a corpus deck file", path.display()));
        }
        decks.push(deck);
    }
    if decks.is_empty() {
        return Err(format!("{}: no deck files", dir.display()));
    }
    decks.sort_by(|a, b| a.deck.id.cmp(&b.deck.id));
    Ok(decks)
}

fn ok_runs(deck: &DeckRuns) -> Vec<&Report> {
    deck.runs
        .iter()
        .filter(|run| run.status == "ok" && run.phases.is_some() && run.run.is_some())
        .collect()
}

/// The run whose wall time is the median of `runs`.
fn median_run<'a>(runs: &[&'a Report]) -> Option<&'a Report> {
    let walls: Vec<f64> = runs
        .iter()
        .filter_map(|run| run.run.as_ref())
        .map(|r| r.wall_s)
        .collect();
    let middle = median(&walls)?;
    runs.iter().copied().min_by(|a, b| {
        let distance =
            |run: &Report| (run.run.as_ref().map_or(f64::MAX, |r| r.wall_s) - middle).abs();
        distance(a).total_cmp(&distance(b))
    })
}

fn phase_values(runs: &[&Report], phase: &str) -> Vec<f64> {
    runs.iter()
        .filter_map(|run| run.phases.as_ref())
        .filter_map(|phases| {
            phases
                .entries()
                .into_iter()
                .find(|(name, _)| *name == phase)
        })
        .map(|(_, value)| value)
        .collect()
}

fn run_values(runs: &[&Report], pick: impl Fn(&RunReport) -> f64) -> Vec<f64> {
    runs.iter()
        .filter_map(|run| run.run.as_ref())
        .map(pick)
        .collect()
}

fn interval_values<'a>(runs: &[&'a Report]) -> Vec<&'a IntervalReport> {
    runs.iter()
        .filter_map(|run| run.sampling.as_ref())
        .filter_map(|sampling| sampling.transient.as_ref())
        .collect()
}

fn interval_stats(all: &[&IntervalReport]) -> Option<IntervalStats> {
    let intervals: Vec<&IntervalReport> = all
        .iter()
        .copied()
        .filter(|interval| interval.end_s - interval.start_s >= MIN_JUDGED_INTERVAL_S)
        .collect();
    if intervals.is_empty() {
        return None;
    }
    let length = |interval: &IntervalReport| interval.end_s - interval.start_s;
    let lengths: Vec<f64> = intervals.iter().map(|i| length(i)).collect();
    let ratios: Vec<f64> = intervals
        .iter()
        .map(|i| i.cpu_s / (i.after_s - i.before_s))
        .collect();
    let on_cpu: Vec<f64> = intervals.iter().map(|i| i.on_cpu_fraction).collect();
    Some(IntervalStats {
        runs: intervals.len(),
        interval_s_min: lengths.iter().cloned().fold(f64::INFINITY, f64::min),
        interval_s_max: lengths.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        cpu_over_wall_min: stats(&ratios).map_or(0.0, |s| s.min),
        cpu_over_wall_median: median(&ratios).unwrap_or(0.0),
        cpu_over_wall_max: stats(&ratios).map_or(0.0, |s| s.max),
        on_cpu_fraction_min: stats(&on_cpu).map_or(0.0, |s| s.min),
        schedstat_runs: intervals
            .iter()
            .filter(|i| i.cpu_clock == "schedstat")
            .count(),
        tick_runs: intervals.iter().filter(|i| i.cpu_clock == "ticks").count(),
    })
}

fn per_iteration(
    phases: &BTreeMap<String, Stats>,
    iterations: u64,
    devices: u32,
) -> Option<PerIteration> {
    if iterations == 0 {
        return None;
    }
    let median_of = |phase: &str| phases.get(phase).map_or(0.0, |s| s.median);
    let per = |phase: &str| median_of(phase) / iterations as f64 * 1e6;
    Some(PerIteration {
        iterations,
        load_us: per("load"),
        truncation_us: per("truncation"),
        factor_us: per("factor"),
        solve_us: per("solve"),
        analysis_other_us: per("analysis_other"),
        load_ns_per_device: (devices > 0)
            .then(|| median_of("load") / (iterations as f64 * f64::from(devices)) * 1e9),
    })
}

fn deck_summary(deck: &DeckRuns) -> DeckSummary {
    let runs = ok_runs(deck);
    let phases: BTreeMap<String, Stats> = PhasesReport::ALL
        .iter()
        .filter_map(|phase| stats(&phase_values(&runs, phase)).map(|s| (phase.to_string(), s)))
        .collect();
    let wall_s = stats(&run_values(&runs, |run| run.wall_s));
    let shares = wall_s.map_or_else(BTreeMap::new, |wall| {
        phases
            .iter()
            .map(|(name, s)| (name.clone(), s.median / wall.median))
            .collect()
    });
    let middle = median_run(&runs);
    let counts = middle.and_then(|run| run.counts.as_ref());
    let modes: BTreeMap<String, usize> = deck.runs.iter().fold(BTreeMap::new(), |mut acc, run| {
        *acc.entry(run.mode.clone()).or_default() += 1;
        acc
    });
    let mode = modes
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map_or_else(String::new, |(mode, _)| mode);
    let status = if deck.runs.iter().all(|run| run.status == "ok") {
        "ok"
    } else if runs.is_empty() {
        "failed"
    } else {
        "partial"
    };
    DeckSummary {
        id: deck.deck.id.clone(),
        title: deck.deck.title.clone(),
        pdk: deck.deck.pdk.clone(),
        size_class: deck.deck.size_class.clone(),
        analyses: deck.deck.analyses.clone(),
        devices: deck.deck.devices,
        nodes: deck.deck.nodes,
        runtime: deck.deck.runtime.clone(),
        ci: deck.deck.ci,
        licence: deck.deck.licence.clone(),
        mode,
        status: status.to_owned(),
        runs: deck.runs.len(),
        ok_runs: runs.len(),
        equations: counts.map(|c| c.equations),
        iterations: counts.map(|c| c.total_iterations),
        accepted_timepoints: counts.map(|c| c.accepted_timepoints),
        deck_lines: counts.map(|c| c.deck_lines),
        wall_s,
        phases_s: phases.clone(),
        shares,
        coverage: stats(
            &runs
                .iter()
                .filter_map(|run| run.coverage)
                .collect::<Vec<_>>(),
        ),
        cpu_utilization: stats(&run_values(&runs, |run| run.cpu_utilization)),
        on_cpu_fraction: stats(&run_values(&runs, |run| run.on_cpu_fraction)),
        peak_threads: runs
            .iter()
            .filter_map(|run| run.run.as_ref())
            .map(|run| run.peak_threads)
            .max()
            .unwrap_or(0),
        loaded_runs: runs
            .iter()
            .filter_map(|run| run.run.as_ref())
            .filter(|run| {
                run.wall_s >= MIN_JUDGED_WALL_S && run.cpu_utilization < LOADED_CPU_UTILIZATION
            })
            .count(),
        transient_interval: interval_stats(&interval_values(&runs)),
        per_iteration: counts
            .and_then(|counts| per_iteration(&phases, counts.total_iterations, deck.deck.devices)),
        fallback_reason: middle
            .and_then(|run| run.fallback.as_ref())
            .map(|fallback| fallback.reason.clone()),
        unsplit: middle.is_none_or(|run| run.phases.as_ref().is_none_or(|p| p.output.is_none())),
    }
}

fn group(decks: &[&DeckSummary], name: &str) -> Option<GroupSummary> {
    let with_wall: Vec<&DeckSummary> = decks
        .iter()
        .copied()
        .filter(|d| d.wall_s.is_some())
        .collect();
    if with_wall.is_empty() {
        return None;
    }
    let walls: Vec<f64> = with_wall
        .iter()
        .filter_map(|d| d.wall_s.map(|w| w.median))
        .collect();
    let wall_sum: f64 = walls.iter().sum();
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    for deck in &with_wall {
        for phase in PhasesReport::ALL {
            if let Some(stats) = deck.phases_s.get(phase) {
                *sums.entry(phase.to_string()).or_default() += stats.median;
            }
        }
    }
    let analysis_sum: f64 = ANALYSIS_PHASES
        .iter()
        .filter_map(|phase| sums.get(*phase))
        .sum();
    let shares_weighted = sums
        .iter()
        .map(|(phase, sum)| (phase.clone(), sum / wall_sum))
        .collect();
    let shares_within_analysis: BTreeMap<String, f64> = ANALYSIS_PHASES
        .iter()
        .filter_map(|phase| {
            sums.get(*phase).map(|sum| {
                (
                    phase.to_string(),
                    if analysis_sum > 0.0 {
                        sum / analysis_sum
                    } else {
                        0.0
                    },
                )
            })
        })
        .collect();
    let mut median_shares = BTreeMap::new();
    for phase in PhasesReport::ALL {
        let values: Vec<f64> = with_wall
            .iter()
            .filter_map(|d| d.shares.get(phase).copied())
            .collect();
        if let Some(middle) = median(&values) {
            median_shares.insert(phase.to_string(), middle);
        }
    }
    let coverage_sum: f64 = with_wall
        .iter()
        .filter_map(|d| {
            d.coverage
                .map(|c| c.median * d.wall_s.map_or(0.0, |w| w.median))
        })
        .sum();
    let judged: Vec<&DeckSummary> = with_wall
        .iter()
        .copied()
        .filter(|d| d.wall_s.is_some_and(|w| w.median >= MIN_JUDGED_WALL_S))
        .collect();
    let min_of = |pick: fn(&DeckSummary) -> Option<f64>| {
        judged
            .iter()
            .filter_map(|d| pick(d))
            .fold(f64::INFINITY, f64::min)
    };
    Some(GroupSummary {
        name: name.to_owned(),
        decks: decks.len(),
        unsplit_decks: decks.iter().filter(|d| d.unsplit).count(),
        wall_s_sum: wall_sum,
        wall_s_median_deck: median(&walls).unwrap_or(0.0),
        wall_s_min_deck: walls.iter().cloned().fold(f64::INFINITY, f64::min),
        wall_s_max_deck: walls.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        analysis_s_sum: analysis_sum,
        shares_weighted,
        shares_median_deck: median_shares,
        shares_within_analysis,
        coverage_weighted: if wall_sum > 0.0 {
            coverage_sum / wall_sum
        } else {
            0.0
        },
        on_cpu_fraction_min: min_of(|d| d.on_cpu_fraction.map(|s| s.min)),
        cpu_utilization_min: min_of(|d| d.cpu_utilization.map(|s| s.min)),
    })
}

fn grouped(decks: &[DeckSummary], key: impl Fn(&DeckSummary) -> String) -> Vec<GroupSummary> {
    let mut names: Vec<String> = decks.iter().map(&key).collect();
    names.sort();
    names.dedup();
    let order: Vec<String> = SIZE_CLASS_ORDER
        .iter()
        .filter(|name| names.contains(&name.to_string()))
        .map(|name| name.to_string())
        .chain(
            names
                .iter()
                .filter(|name| !SIZE_CLASS_ORDER.contains(&name.as_str()))
                .cloned(),
        )
        .collect();
    order
        .into_iter()
        .filter_map(|name| {
            let members: Vec<&DeckSummary> = decks.iter().filter(|d| key(d) == name).collect();
            group(&members, &name)
        })
        .collect()
}

fn oracle_summary(decks: &[DeckRuns], notes: &mut Vec<String>) -> Option<OracleSummary> {
    let first = decks.first()?;
    let run = first
        .runs
        .iter()
        .find(|run| run.status == "ok")
        .or(first.runs.first())?;
    let digest = &run.oracle.executable_sha256;
    let others: Vec<String> = decks
        .iter()
        .filter(|d| {
            d.runs
                .iter()
                .any(|run| run.oracle.executable_sha256 != *digest)
        })
        .map(|d| d.deck.id.clone())
        .collect();
    if !others.is_empty() {
        notes.push(format!(
            "these decks ran under another oracle binary: {}",
            others.join(", ")
        ));
    }
    Some(OracleSummary {
        path: run.oracle.path.clone(),
        version: run.oracle.version.clone(),
        creation_date: run.oracle.creation_date.clone(),
        executable_sha256: digest.clone(),
        solver: run.oracle.solver.clone(),
        configure: first.oracle.configure.clone(),
        pin: first.oracle.pin.clone(),
        pinned: first.oracle.wrapper.is_some(),
        banner: run.oracle.banner.clone(),
    })
}

/// The summary of the deck files: per deck, per size class, per PDK, and
/// the cross-checks over every run.
pub fn summarize(decks: &[DeckRuns]) -> Summary {
    let mut notes = Vec::new();
    let deck_summaries: Vec<DeckSummary> = decks.iter().map(deck_summary).collect();
    let classes = grouped(&deck_summaries, |d| d.size_class.clone());
    let pdks = grouped(&deck_summaries, |d| d.pdk.clone());
    let oracle = oracle_summary(decks, &mut notes);

    let first = &decks[0];
    let host = first.runs.first().map(|run| HostSummary {
        cpu: run.host.cpu.clone(),
        physical_cores: first.host.physical_cores,
        logical_cpus: run.host.logical_cpus,
        memory_kb: first.host.memory_kb,
        kernel: run.host.kernel.clone(),
        governor: first.host.governor.clone(),
        // The load average where the campaign began and where it ended: the
        // first deck started and the last deck finished, not the extremes.
        loadavg_1m_start: decks
            .iter()
            .filter(|d| d.host.loadavg_1m_start.is_some())
            .min_by(|a, b| a.measured_at.cmp(&b.measured_at))
            .and_then(|d| d.host.loadavg_1m_start),
        loadavg_1m_end: decks
            .iter()
            .filter(|d| d.host.loadavg_1m_end.is_some())
            .max_by(|a, b| a.finished_at.cmp(&b.finished_at))
            .and_then(|d| d.host.loadavg_1m_end),
    });
    let hosts: Vec<(Option<String>, Option<String>, Option<u64>)> = decks
        .iter()
        .filter_map(|d| d.runs.first())
        .map(|run| {
            (
                run.host.cpu.clone(),
                run.host.kernel.clone(),
                run.host.logical_cpus,
            )
        })
        .collect();
    if hosts.iter().any(|h| h != &hosts[0]) {
        notes.push("the deck files name more than one host".to_owned());
    }
    let manifests: Vec<ManifestRef> = decks.iter().filter_map(|d| d.manifest.clone()).collect();
    let manifest = manifests.first().cloned();
    if manifests.iter().any(|m| Some(m) != manifest.as_ref()) || manifests.len() != decks.len() {
        notes.push("the deck files name more than one manifest".to_owned());
    }
    let commands: Vec<&Vec<String>> = decks.iter().map(|d| &d.command).collect();
    let command = commands.first().map(|c| (*c).clone());
    if commands.iter().any(|c| *c != commands[0]) {
        notes.push("the deck files were written by different invocations".to_owned());
    }
    let runs_per_deck: BTreeMap<String, usize> = decks
        .iter()
        .map(|d| (d.deck.id.clone(), d.runs.len()))
        .collect();
    let modes: BTreeMap<String, usize> =
        decks
            .iter()
            .flat_map(|d| d.runs.iter())
            .fold(BTreeMap::new(), |mut acc, run| {
                *acc.entry(run.mode.clone()).or_default() += 1;
                acc
            });
    let measured_start = decks
        .iter()
        .map(|d| d.measured_at.as_str())
        .min()
        .unwrap_or_default()
        .to_owned();
    let measured_end = decks
        .iter()
        .map(|d| d.finished_at.as_str())
        .max()
        .unwrap_or_default()
        .to_owned();

    let all_runs: Vec<&Report> = decks.iter().flat_map(|d| d.runs.iter()).collect();
    let ok: Vec<&Report> = all_runs
        .iter()
        .copied()
        .filter(|run| run.status == "ok" && run.run.is_some() && run.phases.is_some())
        .collect();
    let judged: Vec<&RunReport> = ok
        .iter()
        .filter_map(|run| run.run.as_ref())
        .filter(|run| run.wall_s >= MIN_JUDGED_WALL_S)
        .collect();
    let utilization: Vec<f64> = judged.iter().map(|run| run.cpu_utilization).collect();
    let on_cpu: Vec<f64> = judged.iter().map(|run| run.on_cpu_fraction).collect();
    // A plain run longer than a second is dominated by a library parse
    // whose run-to-run spread is wider than the quantity being checked.
    let plain: Vec<f64> = ok
        .iter()
        .filter_map(|run| {
            // Only a plain run the oracle refused before any analysis is
            // parse and start-up alone; one that ran the operating point
            // first did more work than the rerun's parse phase accounts for.
            let fallback = run
                .fallback
                .as_ref()
                .filter(|f| f.reason == "no-simulations")?;
            let first_wall = fallback.first_run.wall_s;
            let phases = run.phases.as_ref()?;
            (first_wall <= MAX_PLAIN_RUN_S).then_some(first_wall - phases.parse - phases.other)
        })
        .collect();
    let cross_checks = CrossChecks {
        runs: all_runs.len(),
        ok_runs: ok.len(),
        peak_threads: all_runs
            .iter()
            .filter_map(|run| run.run.as_ref())
            .map(|run| run.peak_threads)
            .max()
            .unwrap_or(0),
        judged_runs: judged.len(),
        loaded_runs: judged
            .iter()
            .filter(|run| run.cpu_utilization < LOADED_CPU_UTILIZATION)
            .count(),
        cpu_utilization_min: stats(&utilization).map_or(0.0, |s| s.min),
        cpu_utilization_median: median(&utilization).unwrap_or(0.0),
        on_cpu_fraction_min: stats(&on_cpu).map_or(0.0, |s| s.min),
        on_cpu_fraction_median: median(&on_cpu).unwrap_or(0.0),
        transient_intervals: interval_stats(&interval_values(&ok))
            .unwrap_or_else(empty_interval_stats),
        plain_runs: stats(&plain),
        plain_runs_counted: plain.len(),
    };

    Summary {
        schema_version: SUMMARY_SCHEMA_VERSION,
        kind: SUMMARY_KIND.to_owned(),
        tool: Tool {
            name: "capsaicin-profile".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        measured_start_utc: measured_start,
        measured_end_utc: measured_end,
        manifest,
        decks_total: decks.len(),
        oracle,
        host,
        runs_per_deck,
        modes,
        command,
        decks: deck_summaries,
        classes,
        pdks,
        cross_checks,
        notes,
    }
}

/// A number with three significant digits.
pub fn sig3(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".to_owned();
    }
    let magnitude = x.abs().log10().floor() as i32;
    let decimals = (2 - magnitude).max(0) as usize;
    format!("{:.*}", decimals, x)
}

/// A share as a percentage with one decimal.
pub fn pct(share: f64) -> String {
    format!("{:.1}", share * 100.0)
}

fn share_cells(shares: &BTreeMap<String, f64>, phases: &[&str]) -> Vec<String> {
    phases
        .iter()
        .map(|phase| {
            shares
                .get(*phase)
                .map(|share| pct(*share))
                .unwrap_or_else(|| "–".to_owned())
        })
        .collect()
}

fn row(cells: Vec<String>) -> String {
    format!("| {} |\n", cells.join(" | "))
}

fn dashes(count: usize) -> Vec<String> {
    vec!["---".to_owned(); count]
}

fn group_table(
    groups: &[GroupSummary],
    label: &str,
    pick: fn(&GroupSummary) -> &BTreeMap<String, f64>,
) -> String {
    let mut out = String::new();
    out.push_str(&row([
        label.to_owned(),
        "Decks".to_owned(),
        "Wall s, sum".to_owned(),
        "Wall s, median deck".to_owned(),
        "Wall s, min–max deck".to_owned(),
    ]
    .into_iter()
    .chain(TABLE_PHASES.iter().map(|p| p.to_string()))
    .chain(["Coverage".to_owned()])
    .collect()));
    out.push_str(&row(dashes(5 + TABLE_PHASES.len() + 1)));
    for group in groups {
        out.push_str(&row([
            group.name.clone(),
            group.decks.to_string(),
            sig3(group.wall_s_sum),
            sig3(group.wall_s_median_deck),
            format!(
                "{}–{}",
                sig3(group.wall_s_min_deck),
                sig3(group.wall_s_max_deck)
            ),
        ]
        .into_iter()
        .chain(share_cells(pick(group), &TABLE_PHASES))
        .chain([pct(group.coverage_weighted)])
        .collect()));
    }
    out.push('\n');
    out
}

/// The tables of `docs/profile.md`, from the summary.
pub fn markdown(summary: &Summary) -> String {
    let mut out = String::new();
    out.push_str("### Decks\n\n");
    out.push_str(&row([
        "Deck".to_owned(),
        "Class".to_owned(),
        "PDK".to_owned(),
        "Analysis".to_owned(),
        "Devices".to_owned(),
        "Eq.".to_owned(),
        "Mode".to_owned(),
        "Wall s, median (min–max)".to_owned(),
    ]
    .into_iter()
    .chain(TABLE_PHASES.iter().map(|p| p.to_string()))
    .chain(["Coverage".to_owned()])
    .collect()));
    out.push_str(&row(dashes(8 + TABLE_PHASES.len() + 1)));
    for deck in &summary.decks {
        let wall = deck.wall_s.map_or_else(
            || "–".to_owned(),
            |w| format!("{} ({}–{})", sig3(w.median), sig3(w.min), sig3(w.max)),
        );
        out.push_str(&row([
            deck.id.clone(),
            deck.size_class.clone(),
            deck.pdk.clone(),
            deck.analyses.join(", "),
            deck.devices.to_string(),
            deck.equations
                .map_or_else(|| "–".to_owned(), |e| e.to_string()),
            deck.mode.clone(),
            wall,
        ]
        .into_iter()
        .chain(TABLE_PHASES.iter().map(|phase| {
            deck.phases_s
                .get(*phase)
                .map_or_else(|| "–".to_owned(), |s| sig3(s.median))
        }))
        .chain([deck
            .coverage
            .map_or_else(|| "–".to_owned(), |c| pct(c.median))])
        .collect()));
    }
    out.push('\n');

    // The phases as the profile document groups them: the two timers in
    // which devices are evaluated, and the matrix work, on their own.
    let share = |g: &GroupSummary, phases: &[&str]| -> f64 {
        phases
            .iter()
            .filter_map(|phase| g.shares_weighted.get(*phase))
            .sum()
    };
    out.push_str("### Size classes: phases and groups\n\n");
    let headers = [
        "Class",
        "Decks",
        "Wall s, sum",
        "parse",
        "setup",
        "load",
        "truncation",
        "factor",
        "solve",
        "reorder",
        "analysis remainder",
        "output and start-up",
        "device evaluation (load + truncation)",
        "matrix (factor, solve, reorder)",
    ];
    out.push_str(&row(headers.iter().map(|h| h.to_string()).collect()));
    out.push_str(&row(dashes(headers.len())));
    for g in &summary.classes {
        let cells = [
            g.name.clone(),
            g.decks.to_string(),
            sig3(g.wall_s_sum),
            pct(share(g, &["parse"])),
            pct(share(g, &["setup"])),
            pct(share(g, &["load"])),
            pct(share(g, &["truncation"])),
            pct(share(g, &["factor"])),
            pct(share(g, &["solve"])),
            pct(share(g, &["reorder", "sync"])),
            pct(share(g, &["analysis_other"])),
            pct(share(g, &["output", "other"])),
            pct(share(g, &["load", "truncation"])),
            pct(share(g, &["factor", "solve", "reorder", "sync"])),
        ];
        out.push_str(&row(cells.to_vec()));
    }
    out.push('\n');
    out.push_str("### Size classes, time-weighted\n\n");
    out.push_str(&group_table(&summary.classes, "Class", |g| {
        &g.shares_weighted
    }));
    out.push_str("### Process design kits, time-weighted\n\n");
    out.push_str(&group_table(&summary.pdks, "PDK", |g| &g.shares_weighted));

    let analysis_cols: [&str; 7] = [
        "setup",
        "load",
        "truncation",
        "factor",
        "solve",
        "reorder",
        "analysis_other",
    ];
    for (title, groups, label) in [
        (
            "Size classes: within the analysis",
            &summary.classes,
            "Class",
        ),
        (
            "Process design kits: within the analysis",
            &summary.pdks,
            "PDK",
        ),
    ] {
        out.push_str(&format!("### {title}\n\n"));
        out.push_str(&row([
            label.to_owned(),
            "Analysis s, sum".to_owned(),
            "Decks without a marker".to_owned(),
        ]
        .into_iter()
        .chain(analysis_cols.iter().map(|p| p.to_string()))
        .collect()));
        out.push_str(&row(dashes(3 + analysis_cols.len())));
        for group in groups {
            out.push_str(&row([
                group.name.clone(),
                sig3(group.analysis_s_sum),
                group.unsplit_decks.to_string(),
            ]
            .into_iter()
            .chain(share_cells(&group.shares_within_analysis, &analysis_cols))
            .collect()));
        }
        out.push('\n');
    }

    let c = &summary.cross_checks;
    let t = &c.transient_intervals;
    out.push_str("### Cross-checks\n\n");
    out.push_str(&format!(
        "- {} runs, {} with an accounting block and exit 0; peak threads {}\n",
        c.runs, c.ok_runs, c.peak_threads
    ));
    out.push_str(&format!(
        "- runs at least {} s long: {}; loaded (CPU utilization below {}): {}; CPU utilization min {}, median {}; on-CPU fraction min {}, median {}\n",
        MIN_JUDGED_WALL_S,
        c.judged_runs,
        LOADED_CPU_UTILIZATION,
        c.loaded_runs,
        sig3(c.cpu_utilization_min),
        sig3(c.cpu_utilization_median),
        sig3(c.on_cpu_fraction_min),
        sig3(c.on_cpu_fraction_median)
    ));
    out.push_str(&format!(
        "- transient intervals at least {} s long: {}; CPU over wall between the bracketing samples: min {}, median {}, max {}; on-CPU fraction min {}; CPU clock: schedstat in {}, ticks in {}\n",
        MIN_JUDGED_INTERVAL_S,
        t.runs,
        sig3(t.cpu_over_wall_min),
        sig3(t.cpu_over_wall_median),
        sig3(t.cpu_over_wall_max),
        sig3(t.on_cpu_fraction_min),
        t.schedstat_runs,
        t.tick_runs
    ));
    if let Some(plain) = c.plain_runs {
        out.push_str(&format!(
            "- plain batch runs refused and rerun: {}; their wall time minus the rerun's parse plus other: median {} s, min {}, max {}\n",
            c.plain_runs_counted,
            sig3(plain.median),
            sig3(plain.min),
            sig3(plain.max)
        ));
    }
    out
}

pub fn write(path: &Path, summary: &Summary) -> Result<(), String> {
    let text = serde_json::to_string_pretty(summary).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, format!("{text}\n")).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_significant_digits() {
        assert_eq!(sig3(0.0), "0");
        assert_eq!(sig3(0.003_058_004), "0.00306");
        assert_eq!(sig3(0.123_45), "0.123");
        assert_eq!(sig3(0.998_46), "0.998");
        assert_eq!(sig3(1.613_496_9), "1.61");
        assert_eq!(sig3(44.520_85), "44.5");
        assert_eq!(sig3(128.0), "128");
    }

    #[test]
    fn shares_print_as_percentages() {
        assert_eq!(pct(0.123_45), "12.3");
        assert_eq!(pct(1.0), "100.0");
    }

    #[test]
    fn stats_take_the_median_and_the_extremes() {
        let s = stats(&[3.0, 1.0, 2.0]).unwrap();
        assert_eq!(
            s,
            Stats {
                median: 2.0,
                min: 1.0,
                max: 3.0
            }
        );
        assert!(stats(&[]).is_none());
    }

    #[test]
    fn a_group_without_an_ok_deck_is_skipped_and_names_come_in_size_order() {
        let failed = DeckSummary {
            id: "x".to_owned(),
            title: String::new(),
            pdk: "generic".to_owned(),
            size_class: "large".to_owned(),
            analyses: vec![],
            devices: 1,
            nodes: 1,
            runtime: "short".to_owned(),
            ci: false,
            licence: "MIT".to_owned(),
            mode: "batch".to_owned(),
            status: "failed".to_owned(),
            runs: 1,
            ok_runs: 0,
            equations: None,
            iterations: None,
            accepted_timepoints: None,
            deck_lines: None,
            wall_s: None,
            phases_s: BTreeMap::new(),
            shares: BTreeMap::new(),
            coverage: None,
            cpu_utilization: None,
            on_cpu_fraction: None,
            peak_threads: 0,
            loaded_runs: 0,
            transient_interval: None,
            per_iteration: None,
            fallback_reason: None,
            unsplit: true,
        };
        let mut small = failed.clone();
        small.id = "y".to_owned();
        small.size_class = "small".to_owned();
        small.status = "ok".to_owned();
        small.ok_runs = 1;
        small.wall_s = Some(Stats {
            median: 2.0,
            min: 1.0,
            max: 3.0,
        });
        small.phases_s = [
            (
                "parse",
                Stats {
                    median: 0.5,
                    min: 0.5,
                    max: 0.5,
                },
            ),
            (
                "load",
                Stats {
                    median: 1.0,
                    min: 1.0,
                    max: 1.0,
                },
            ),
            (
                "other",
                Stats {
                    median: 0.5,
                    min: 0.5,
                    max: 0.5,
                },
            ),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        small.shares = [("parse", 0.25), ("load", 0.5), ("other", 0.25)]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        let groups = grouped(&[failed, small], |d| d.size_class.clone());
        assert_eq!(
            groups.len(),
            1,
            "a class without a measured deck has no row"
        );
        let small = &groups[0];
        assert_eq!(small.name, "small");
        assert_eq!(small.decks, 1);
        assert_eq!(small.wall_s_sum, 2.0);
        assert!((small.shares_weighted["parse"] - 0.25).abs() < 1e-12);
        assert!((small.shares_within_analysis["load"] - 1.0).abs() < 1e-12);
        assert_eq!(small.unsplit_decks, 1);
    }

    #[test]
    fn per_iteration_costs_are_per_run_medians_over_iterations() {
        let phases = [(
            "load".to_owned(),
            Stats {
                median: 0.5,
                min: 0.4,
                max: 0.6,
            },
        )]
        .into_iter()
        .collect();
        let per = per_iteration(&phases, 1000, 50).unwrap();
        assert!((per.load_us - 500.0).abs() < 1e-9);
        assert!((per.load_ns_per_device.unwrap() - 10_000.0).abs() < 1e-6);
        assert!(per_iteration(&phases, 0, 50).is_none());
    }

    #[test]
    fn intervals_shorter_than_the_minimum_are_left_out() {
        let interval = |start_s: f64, end_s: f64| IntervalReport {
            start_s,
            end_s,
            before_s: start_s,
            after_s: end_s,
            cpu_s: end_s - start_s,
            cpu_clock: "schedstat".to_owned(),
            samples: 0,
            on_cpu_fraction: 1.0,
            written_before_bytes: 0,
            written_inside_bytes: 0,
        };
        let long = interval(0.0, 0.5);
        let short = interval(0.0, 0.05);
        let stats = interval_stats(&[&long, &short]).unwrap();
        assert_eq!(stats.runs, 1);
        assert_eq!(stats.interval_s_min, 0.5);
        assert!((stats.cpu_over_wall_min - 1.0).abs() < 1e-12);
    }
}
