//! The diode agrees with the oracle.
//!
//! `tests/diode_decks/*.sp` are decks of the oracle's built-in diode. The
//! `.expected` file of a static deck holds the current of every voltage
//! source at the operating point and at each AC frequency, written by the
//! pinned oracle (`tools/oracle/ngspice`, ngspice-47); the `.raw` file of a
//! transient deck holds its waveforms. Each deck is read here
//! (`tests/diode_support`), solved with [`capsaicin::diode::DiodeBlock`] and
//! compared. `pdk_*.sp` decks read a model card from an open PDK and are
//! skipped when its `$CAPSAICIN_PDK_<ID>` variable is unset.
//!
//! # Tolerances
//!
//! A sample passes when `|ours - oracle| <= atol + rtol * |oracle|`.
//!
//! | Quantity | `rtol` | `atol` |
//! |---|---|---|
//! | operating-point current | `1e-6` | `1e-18` A |
//! | AC current, each of real and imaginary part against the magnitude | `1e-6` | `1e-18` A |
//! | `tran_rectifier` voltages, currents | `1e-3` | `5e-4` V, `5e-5` A |
//! | `tran_ringdown` voltages, currents | `1e-3` | `3e-3` V, `2e-5` A |
//! | `tran_clamp` voltages, currents | `1e-3` | `1e-4` V, `2e-6` A |
//! | operating-point and AC current of a lane with `rs` | `1e-6` | round-off of the series resistance, at least `5e-16` A (`series_floor`) |
//!
//! Regenerate with `tests/diode_decks/update_expected.sh`; compare with a
//! live oracle by
//! `CAPSAICIN_NGSPICE=tools/oracle/ngspice cargo test -p capsaicin --test diode_oracle -- --ignored`.

use std::fs;
use std::path::PathBuf;

use capsaicin::ac::AcAnalysis;
use capsaicin::newton::{Block, OperatingPoint, Options};
use capsaicin::transient::{Method, TranResult, TransientAnalysis};
use capsaicin_diff::compare::{compare, CompareOptions, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};

mod diode_support;
use diode_support::{decks_dir, read, Deck};

mod rederive;
use rederive::rederive;

const RTOL: f64 = 1e-6;
const ATOL: f64 = 1e-18;
/// The floor of a lane with series resistance, whose current is a difference
/// of two node voltages over the resistance: round-off of the voltage across
/// it, in either simulator. It is `5e-16` A, or 16 units in the last place
/// of the largest voltage, at least 1 V, over the resistance `rs / area`.
fn series_floor(deck: &Deck, lane: usize, volts: f64) -> Option<f64> {
    let (model, instance) = &deck.lanes[lane];
    let rs = model.get("rs").filter(|&rs| rs > 0.0)?;
    let area = instance.get("area").or(model.get("area")).unwrap_or(1.0)
        * instance.get("m").unwrap_or(1.0);
    Some(5e-16_f64.max(16.0 * f64::EPSILON * volts.abs().max(1.0) * area / rs))
}

/// Each transient deck: its tolerance for voltages and for currents, as
/// `(atol, rtol)`.
const TRANSIENT: [(&str, Tolerance, Tolerance); 3] = [
    // Peaks of 4 V and 5 mA. The current error is inside the first step,
    // where the capacitive current starts from zero.
    (
        "tran_rectifier",
        Tolerance::new(5e-4, 1e-3),
        Tolerance::new(5e-5, 1e-3),
    ),
    // A 6 V swing in 2 ns and the recovery of the stored charge.
    (
        "tran_ringdown",
        Tolerance::new(3e-3, 1e-3),
        Tolerance::new(2e-5, 1e-3),
    ),
    // Peaks of 9 V and 3 mA.
    (
        "tran_clamp",
        Tolerance::new(1e-4, 1e-3),
        Tolerance::new(2e-6, 1e-3),
    ),
];

fn exact() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-12,
        vntol: 1e-15,
        ..Options::default()
    }
}

fn decks() -> Vec<PathBuf> {
    let mut decks: Vec<PathBuf> = fs::read_dir(decks_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "sp"))
        .collect();
    decks.sort();
    decks
}

/// Solves a static deck and compares every line of its expected file.
fn compare_static(name: &str, deck: &Deck, expected: &str) -> Vec<String> {
    let mut op = OperatingPoint::new(&deck.assembly, &exact());
    op.block(&deck.block, &deck.instances).unwrap();
    op.solve().unwrap_or_else(|e| panic!("{name}: {e}"));
    let ac = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&deck.frequencies)
        .unwrap();

    let mut failures = Vec::new();
    let mut seen = 0;
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let source = &fields[1][2..fields[1].len() - 1];
        let values: Vec<f64> = fields[2..].iter().map(|v| v.parse().unwrap()).collect();
        seen += 1;
        let (ours, oracle): (Vec<f64>, Vec<f64>) = if fields[0] == "op" {
            (vec![op.branch_current(source).unwrap()], values)
        } else {
            let frequency: f64 = fields[0].parse().unwrap();
            let point = deck
                .frequencies
                .iter()
                .position(|&f| f == frequency)
                .unwrap();
            let current = ac.signal(&format!("i({source})")).unwrap()[point];
            (vec![current.re, current.im], values)
        };
        let lane = deck.sources.iter().position(|s| s == source).unwrap();
        let atol = series_floor(deck, lane, deck.volts[lane]).unwrap_or(ATOL);
        let magnitude = oracle.iter().map(|v| v * v).sum::<f64>().sqrt();
        for (ours, oracle) in ours.iter().zip(&oracle) {
            let limit = atol + RTOL * magnitude;
            if (ours - oracle).abs() > limit {
                failures.push(format!(
                    "{name} {} {}: {ours:e} here, {oracle:e} in the oracle ({:.1} of the limit)",
                    fields[0],
                    fields[1],
                    (ours - oracle).abs() / limit
                ));
            }
        }
    }
    assert_eq!(
        seen,
        deck.sources.len() * (deck.frequencies.len() + 1),
        "{name}: values missing"
    );
    failures
}

#[test]
fn static_decks_match_the_oracle() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for path in decks() {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let deck = match read(&path) {
            Ok(deck) => deck,
            Err(variable) => {
                assert!(
                    std::env::var_os("CAPSAICIN_DIODE_REQUIRE_PDK").is_none(),
                    "{name}: {variable} is not set"
                );
                eprintln!("{name}: skipped, {variable} is not set");
                continue;
            }
        };
        if deck.tran.is_some() {
            continue;
        }
        let expected = fs::read_to_string(path.with_extension("expected")).unwrap();
        assert!(expected.starts_with("# ngspice-47"), "{name}");
        failures.extend(compare_static(&name, &deck, &expected));
        compared += 1;
    }
    assert!(compared >= 10, "only {compared} decks compared");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures[..failures.len().min(40)].join("\n")
    );
}

/// Re-derives the expected files from a live ngspice and checks that the
/// committed ones still match.
#[test]
#[ignore = "needs ngspice; run with CAPSAICIN_NGSPICE set"]
fn committed_expected_files_match_a_live_ngspice() {
    let work = rederive(&decks_dir(), "capsaicin-diode-decks");
    let mut checked = 0;
    for path in decks() {
        for extension in ["expected", "raw"] {
            let committed = path.with_extension(extension);
            let live = work.join(committed.file_name().unwrap());
            // A deck has one of the two, and a PDK deck whose variable is
            // unset has neither here.
            if !live.exists() {
                continue;
            }
            assert!(
                committed.exists(),
                "{} is not committed; run tests/diode_decks/update_expected.sh",
                committed.display()
            );
            assert!(
                fs::read(&live).unwrap() == fs::read(&committed).unwrap(),
                "{}",
                committed.display()
            );
            checked += 1;
        }
    }
    assert!(checked >= 13, "only {checked} references compared");
    let _ = fs::remove_dir_all(&work);
}

fn run(deck: &Deck, method: Method) -> TranResult {
    let (mut tran, sources) = deck.tran.clone().unwrap();
    tran.method = method;
    let placed: [(&dyn Block, &[usize]); 1] = [(&deck.block, &deck.instances)];
    TransientAnalysis::with_blocks(&deck.assembly, tran, &sources, &Default::default(), &placed)
        .unwrap()
        .run()
        .unwrap()
}

/// The result as a plot of the form the oracle writes.
fn plot(result: &TranResult) -> Plot {
    let variable = |name: &str| Variable {
        name: name.to_owned(),
        kind: String::new(),
        extra: Vec::new(),
    };
    let mut variables = vec![variable("time")];
    let mut columns = vec![result.times().to_vec()];
    for name in result.names() {
        variables.push(variable(name));
        columns.push(result.signal(name).unwrap());
    }
    Plot {
        title: String::new(),
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["real".to_owned()],
        n_points: result.times().len(),
        variables,
        data: Data::Real(columns),
    }
}

#[test]
fn transient_decks_match_the_oracle() {
    let print = std::env::var_os("CAPSAICIN_TRAN_PRINT_DEVIATION").is_some();
    let mut failed = Vec::new();
    for (name, voltage, current) in TRANSIENT {
        let deck = read(&decks_dir().join(format!("{name}.sp"))).unwrap();
        let path = decks_dir().join(format!("{name}.raw"));
        let reference = raw::read_file(&path).unwrap_or_else(|e| {
            panic!(
                "{name}: cannot read {}: {e}; run tests/diode_decks/update_expected.sh",
                path.display()
            )
        });
        // Every saved signal but the internal nodes, which the two name
        // differently.
        let signals: Vec<String> = reference.variables[1..]
            .iter()
            .map(|v| v.name.clone())
            .filter(|n| !n.contains('#') || n.ends_with("#branch"))
            .collect();
        assert!(signals.len() >= 3, "{name}: {signals:?}");
        for method in [Method::Trapezoidal, Method::Gear2] {
            let actual = plot(&run(&deck, method));
            let last = |p: &Plot| p.scale().get(p.n_points - 1).re;
            assert!(
                (last(&actual) / last(&reference) - 1.0).abs() < 1e-12,
                "{name}: missing end of run"
            );
            let options = CompareOptions {
                signals: Some(signals.clone()),
                default: voltage,
                per_signal: signals
                    .iter()
                    .filter(|s| s.starts_with("i("))
                    .map(|s| (s.clone(), current))
                    .collect(),
                ..CompareOptions::default()
            };
            let comparison = compare(&reference, &actual, &options).unwrap();
            for signal in &comparison.signals {
                if print || signal.n_failed > 0 {
                    eprintln!(
                        "{name} {method:?} {}: {} of {} samples failed, max error {:e}",
                        signal.name, signal.n_failed, comparison.n_samples, signal.max_abs
                    );
                }
            }
            if !comparison.passed() {
                failed.push(format!("{name} {method:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// The canonical names of every parameter the diode accepts.
const MODEL_PARAMETERS: [&str; 52] = [
    "level", "is", "jsw", "n", "ns", "rs", "bv", "ibv", "nbv", "ikf", "ikr", "ikp", "cjo", "cjp",
    "fc", "fcs", "m", "mjsw", "vj", "php", "tt", "eg", "xti", "tnom", "trs", "trs2", "tm1", "tm2",
    "ttt1", "ttt2", "tlev", "tlevc", "gap1", "gap2", "cta", "ctp", "tpb", "tphp", "tcv", "area",
    "pj", "w", "l", "lm", "lp", "wm", "wp", "xom", "xoi", "xm", "xp", "xw",
];
const INSTANCE_PARAMETERS: [&str; 11] = [
    "area", "pj", "w", "l", "lm", "lp", "wm", "wp", "m", "temp", "dtemp",
];

/// Every parameter a card or an instance line may set is set by at least one
/// deck that is compared with the oracle without a PDK.
#[test]
fn every_parameter_is_in_an_oracle_deck() {
    let lanes: Vec<_> = decks()
        .iter()
        .filter(|p| !p.file_name().unwrap().to_string_lossy().starts_with("pdk_"))
        .flat_map(|path| read(path).unwrap().lanes)
        .collect();
    for name in MODEL_PARAMETERS {
        assert!(
            lanes.iter().any(|(model, _)| model.get(name).is_some()),
            "no deck sets the model parameter {name}"
        );
    }
    for name in INSTANCE_PARAMETERS {
        assert!(
            lanes.iter().any(|(_, i)| i.get(name).is_some()),
            "no deck sets the instance parameter {name}"
        );
    }
}
