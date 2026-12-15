//! How long the two PDK libraries take to load and to resolve.
//!
//! `#[ignore]`: it needs the installed PDKs and ngspice, and a timing is
//! not an assertion. Run it in release and read what it prints:
//!
//! ```text
//! PDK_ROOT=... cargo test --release -p capsaicin-modelcard --test timing -- --ignored --nocapture
//! ```
//!
//! The numbers measured with it are in `docs/modelcard.md`, with the
//! hardware, thread count, ngspice version and command they were taken on.

mod common;

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use capsaicin_modelcard::{Instance, Pdk, Pdks, ResolveKind};

fn median(times: &mut [Duration]) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn millis(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

/// Loads `library` `runs` times and returns the median wall time.
fn time_load(runs: usize, load: impl Fn() -> capsaicin_modelcard::Library) -> Duration {
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let _ = load();
        times.push(start.elapsed());
    }
    median(&mut times)
}

/// Resolves every bin of every MOSFET once, and returns the median wall
/// time over `runs` passes.
fn time_resolve(runs: usize, lib: &capsaicin_modelcard::Library) -> Duration {
    let devices = lib.mos_devices();
    let scale = lib.scale();
    let mut times = Vec::with_capacity(runs);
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
        let elapsed = start.elapsed();
        times.push(elapsed / resolved.max(1) as u32);
    }
    median(&mut times)
}

/// Runs ngspice on a deck that loads the library and finds one resistor's
/// operating point: the time ngspice takes to read the same files, plus an
/// empty analysis. The median of `runs`.
fn time_ngspice(runs: usize, ngspice: &PathBuf, pdk: Pdk, corner: &str) -> Option<Duration> {
    let pdks = Pdks::from_env().ok()?;
    let dir = std::env::temp_dir()
        .join(format!("capsaicin-modelcard-timing-{}", std::process::id()))
        .join(format!("{}-{corner}", pdk.name()));
    std::fs::create_dir_all(&dir).ok()?;
    let mut deck = String::from("* load the library, analyse one resistor\n");
    deck.push_str(&common::library_lines(&pdks, pdk, corner));
    deck.push_str("vdd d 0 1\nr1 d 0 1k\n.op\n.control\nrun\nquit\n.endc\n.end\n");
    std::fs::write(dir.join("deck.spice"), deck).ok()?;
    std::fs::write(dir.join(".spiceinit"), common::spiceinit(pdk)).ok()?;
    let mut times = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        let status = Command::new(ngspice)
            .arg("-b")
            .arg("-o")
            .arg("deck.out")
            .arg("deck.spice")
            .current_dir(&dir)
            .status();
        let elapsed = start.elapsed();
        if !status.ok().is_some_and(|s| s.success()) {
            eprintln!("ngspice failed on {dir:?}; see deck.out");
            let _ = std::fs::read_to_string(dir.join("deck.out"))
                .map(|t| eprintln!("{}", t.lines().take(20).collect::<Vec<_>>().join("\n")));
            let _ = std::fs::remove_dir_all(&dir);
            return None;
        }
        times.push(elapsed);
    }
    let _ = std::fs::remove_dir_all(&dir);
    Some(median(&mut times))
}

#[test]
#[ignore = "a timing, not an assertion: run with --ignored in release"]
fn library_load_and_resolve_time() {
    let Some(pdks) = common::pdks() else {
        eprintln!("skipping: set PDK_ROOT to an install of 2AMLogic/pdks");
        return;
    };
    let ngspice = common::ngspice();
    let runs = 7;
    println!();
    println!("| PDK corner | files | statements | cards | load (median of {runs}) | resolve, one bin | ngspice-47, library + one resistor |");
    println!("|---|---|---|---|---|---|---|");
    for (pdk, corner) in [(Pdk::Sky130, "tt"), (Pdk::Gf180mcu, "typical")] {
        let lib = pdks.library(pdk, corner).unwrap();
        let stats = lib.stats();
        let load = time_load(runs, || pdks.library(pdk, corner).unwrap());
        let per_bin = time_resolve(runs, &lib);
        let reference = ngspice
            .as_ref()
            .and_then(|n| time_ngspice(runs, n, pdk, corner));
        println!(
            "| {} {corner} | {} | {} | {} | {:.1} ms | {:.1} µs | {} |",
            pdk.name(),
            stats.files,
            stats.statements,
            stats.models,
            millis(load),
            per_bin.as_secs_f64() * 1e6,
            reference.map_or_else(
                || "not run".to_owned(),
                |t| format!("{:.2} s", t.as_secs_f64())
            ),
        );
    }
}
