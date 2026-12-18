//! How long the two PDK libraries take to load and to resolve.
//!
//! `#[ignore]`: it needs the installed PDKs, and a timing is not an
//! assertion. Run it in release and read what it prints:
//!
//! ```text
//! PDK_ROOT=... cargo test --release -p capsaicin-modelcard --test timing -- --ignored --nocapture
//! ```
//!
//! What is timed: the call that loads the library, in process, after one
//! untimed warm-up load so the files are in the page cache; and one
//! resolution of every bin at its centre, averaged over the bins and
//! repeated. Nothing else of the process is in either clock. There is no
//! reference time beside them: ngspice does more than read a library,
//! and `docs/benchmarks.md` lets only times that cover the same work be
//! compared. The numbers measured with this test, with their conditions,
//! are in `docs/modelcard.md`.

mod common;

use std::time::{Duration, Instant};

use capsaicin_modelcard::{Instance, Pdk, ResolveKind};

struct Sample {
    median: Duration,
    min: Duration,
    max: Duration,
}

impl Sample {
    fn of(mut times: Vec<Duration>) -> Self {
        times.sort();
        Self {
            median: times[times.len() / 2],
            min: times[0],
            max: times[times.len() - 1],
        }
    }
}

fn millis(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn micros(d: Duration) -> f64 {
    d.as_secs_f64() * 1e6
}

/// Loads `library` `runs` times, after an untimed warm-up, and samples
/// the wall time of each load.
fn time_load(runs: usize, mut load: impl FnMut()) -> Sample {
    load();
    let times = (0..runs)
        .map(|_| {
            let start = Instant::now();
            load();
            start.elapsed()
        })
        .collect();
    Sample::of(times)
}

/// Resolves every bin of every MOSFET at its centre, `runs` times over,
/// and samples the time per resolution.
fn time_resolve(runs: usize, lib: &capsaicin_modelcard::Library) -> (Sample, usize) {
    let devices = lib.mos_devices();
    let scale = lib.scale();
    let mut count = 0;
    let mut times = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        let mut resolved = 0;
        for device in &devices {
            for bin in &device.bins {
                let Some((l, w)) = bin.centre() else {
                    continue;
                };
                let direct = device.subckt.is_empty();
                let instance = Instance {
                    name: if direct {
                        device.family.to_owned()
                    } else {
                        device.subckt.to_owned()
                    },
                    kind: if direct {
                        ResolveKind::Mos
                    } else {
                        ResolveKind::Subckt
                    },
                    params: vec![("l".to_owned(), l / scale), ("w".to_owned(), w / scale)],
                };
                if lib.resolve(&instance).is_ok() {
                    resolved += 1;
                }
            }
        }
        count = resolved;
        times.push(start.elapsed() / resolved.max(1) as u32);
    }
    (Sample::of(times), count)
}

#[test]
#[ignore = "a timing, not an assertion: run with --ignored in release"]
fn library_load_and_resolve_time() {
    let Some(pdks) = common::pdks() else {
        eprintln!("skipping: set PDK_ROOT to an install of 2AMLogic/pdks");
        return;
    };
    let runs = 7;
    println!();
    println!("date: {}", today());
    println!("threads: 1 (single-threaded)");
    println!("runs: {runs}, after one untimed warm-up; median, min, max");
    println!();
    println!("| PDK corner | files | statements | cards | load | resolve, one bin |");
    println!("|---|---|---|---|---|---|");
    for (pdk, corner) in [(Pdk::Sky130, "tt"), (Pdk::Gf180mcu, "typical")] {
        let lib = pdks.library(pdk, corner).unwrap();
        let stats = lib.stats();
        let load = time_load(runs, || {
            pdks.library(pdk, corner).unwrap();
        });
        let (per_bin, bins) = time_resolve(runs, &lib);
        println!(
            "| {} {corner} | {} | {} | {} | {:.1} ms ({:.1}–{:.1}) | {:.0} µs ({:.0}–{:.0}), {bins} bins |",
            pdk.name(),
            stats.files,
            stats.statements,
            stats.models,
            millis(load.median),
            millis(load.min),
            millis(load.max),
            micros(per_bin.median),
            micros(per_bin.min),
            micros(per_bin.max),
        );
    }
}

/// Today's date as YYYY-MM-DD, UTC.
fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or_default() as i64;
    // Days since 1970-01-01 to a civil date, by shifting the era to a
    // leap-year-friendly start (March-based years).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}
