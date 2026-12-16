//! The samples criterion saves, in the statistic `docs/benchmarks.md` reports.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;

use crate::format::duration;

/// One benchmark's sample, as criterion stores it in `sample.json`: the
/// iterations and the total time, in nanoseconds, of each sample point.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub sampling_mode: String,
    pub iters: Vec<f64>,
    pub times: Vec<f64>,
}

impl Sample {
    /// Reads criterion's `sample.json`. The two arrays must have one entry
    /// per sample point, and the same count.
    pub fn parse(json: &str) -> Result<Sample, serde_json::Error> {
        let saved: SavedSample = serde_json::from_str(json)?;
        if saved.iters.len() != saved.times.len() {
            return Err(serde::de::Error::custom(format!(
                "{} sample points but {} times",
                saved.iters.len(),
                saved.times.len()
            )));
        }
        Ok(Sample {
            sampling_mode: saved.sampling_mode,
            iters: saved.iters,
            times: saved.times,
        })
    }

    /// The time of one iteration in each sample point, in nanoseconds.
    pub fn per_iteration(&self) -> Vec<f64> {
        self.times
            .iter()
            .zip(&self.iters)
            .map(|(time, iters)| time / iters)
            .collect()
    }
}

/// The layout of criterion's `sample.json`.
#[derive(Deserialize)]
struct SavedSample {
    sampling_mode: String,
    iters: Vec<f64>,
    times: Vec<f64>,
}

/// The statistic the protocol reports: the median, with the minimum and the
/// maximum, in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub samples: usize,
}

/// Summarises one benchmark's per-iteration times; `None` when there are none.
pub fn summarize(values: &[f64]) -> Option<Summary> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let (low, high) = sorted.split_at(sorted.len() / 2);
    let median = match high.first() {
        Some(middle) if sorted.len() % 2 == 1 => *middle,
        Some(upper) => (low[low.len() - 1] + upper) / 2.0,
        None => return None,
    };
    Some(Summary {
        median,
        min: sorted[0],
        max: sorted[sorted.len() - 1],
        samples: sorted.len(),
    })
}

/// One benchmark that ran: its criterion id, the directory name under which
/// criterion filed it, and the statistic of its sample.
#[derive(Debug, Clone, PartialEq)]
pub struct Statistic {
    pub id: String,
    pub sampling_mode: String,
    pub summary: Summary,
}

/// Every sample criterion saved under `directory` since `since`, by id. A
/// sample an earlier run left is not included.
pub fn saved(directory: &Path, since: SystemTime) -> io::Result<Vec<Statistic>> {
    let mut rows = Vec::new();
    walk(directory, "", since, &mut rows)?;
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(rows)
}

/// The table printed after the run: one row per benchmark, or a line saying
/// that nothing was saved.
pub fn table(rows: &[Statistic]) -> String {
    const TITLE: &str = "capsaicin statistics: the median, minimum and maximum per-iteration time over each benchmark's samples";
    if rows.is_empty() {
        return format!("{TITLE}\n  no samples were saved in this run\n");
    }
    let times = |of: fn(&Summary) -> f64| -> Vec<String> {
        rows.iter()
            .map(|row| duration(of(&row.summary) * 1e-9))
            .collect()
    };
    let ids: Vec<String> = rows.iter().map(|row| row.id.clone()).collect();
    let counts: Vec<String> = rows
        .iter()
        .map(|row| row.summary.samples.to_string())
        .collect();
    let columns: [(&str, &[String], bool); 5] = [
        ("benchmark", &ids, false),
        ("median", &times(|summary| summary.median), true),
        ("min", &times(|summary| summary.min), true),
        ("max", &times(|summary| summary.max), true),
        ("samples", &counts, true),
    ];
    let widths: Vec<usize> = columns
        .iter()
        .map(|(header, column, _)| {
            column
                .iter()
                .map(String::len)
                .chain(std::iter::once(header.len()))
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |values: &[&str]| -> String {
        values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let width = widths[index];
                if columns[index].2 {
                    format!("{value:>width$}")
                } else {
                    format!("{value:<width$}")
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    };
    let mut text = format!("{TITLE}\n");
    let headers: Vec<&str> = columns.iter().map(|(header, _, _)| *header).collect();
    text.push_str(&format!("  {}\n", line(&headers)));
    for index in 0..rows.len() {
        let values: Vec<&str> = columns
            .iter()
            .map(|(_, column, _)| column[index].as_str())
            .collect();
        text.push_str(&format!("  {}\n", line(&values)));
    }
    text
}

/// Reads every benchmark directory under `directory`: one that holds a
/// sample, filed under the path it sits at in the criterion directory. A
/// benchmark's directory also holds the benchmarks filed beneath it (`solver`
/// and `solver/64`), so it is read and then searched for more.
fn walk(
    directory: &Path,
    prefix: &str,
    since: SystemTime,
    rows: &mut Vec<Statistic>,
) -> io::Result<()> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let mut children = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            children.push(path);
        }
    }
    children.sort();
    let baselines: Vec<&Path> = children
        .iter()
        .filter(|child| child.join(SAMPLE).is_file())
        .map(PathBuf::as_path)
        .collect();
    if !baselines.is_empty() {
        if let Some(path) = current(&baselines, since)? {
            let json = fs::read_to_string(&path)?;
            let sample = Sample::parse(&json).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {error}", path.display()),
                )
            })?;
            if let Some(summary) = summarize(&sample.per_iteration()) {
                rows.push(Statistic {
                    id: prefix.to_owned(),
                    sampling_mode: sample.sampling_mode,
                    summary,
                });
            }
        }
    }
    for child in &children {
        if baselines.contains(&child.as_path()) {
            continue;
        }
        // Criterion's own `report` directories hold no `sample.json`, so
        // walking them finds nothing; a benchmark named `report` is read.
        let name = child.file_name().unwrap_or_default().to_string_lossy();
        let prefix = if prefix.is_empty() {
            name.into_owned()
        } else {
            format!("{prefix}/{name}")
        };
        walk(child, &prefix, since, rows)?;
    }
    Ok(())
}

/// The sample this run wrote for one benchmark, among the baselines that hold
/// one: criterion writes `new`, and the baseline a run saves to, so an older
/// baseline from a previous run sits beside them. Of the samples modified
/// since `since`, `new` if it is one, else the latest.
fn current(baselines: &[&Path], since: SystemTime) -> io::Result<Option<PathBuf>> {
    let mut latest: Option<(SystemTime, PathBuf)> = None;
    for baseline in baselines {
        let path = baseline.join(SAMPLE);
        let modified = fs::metadata(&path)?.modified()?;
        if modified < since {
            continue;
        }
        if baseline.ends_with("new") {
            return Ok(Some(path));
        }
        if latest.as_ref().is_none_or(|(time, _)| modified > *time) {
            latest = Some((modified, path));
        }
    }
    Ok(latest.map(|(_, path)| path))
}

/// The file criterion writes a sample to, in a benchmark's baseline directory.
const SAMPLE: &str = "sample.json";
