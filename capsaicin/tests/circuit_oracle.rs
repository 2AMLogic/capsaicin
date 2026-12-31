//! An inverter, a ring oscillator and a two-stage op-amp on sky130 and
//! gf180mcu agree with the oracle: DC transfer, operating point and
//! transient.
//!
//! Each deck of `tests/circuit_decks` is the only description of its
//! circuit: this test reads it, resolves every `x` line through the PDK's
//! own library with `capsaicin-modelcard`, puts all the MOSFETs in one
//! [`MosfetBlock`] and runs the deck's analyses. `update_expected.sh`
//! beside the decks runs the same text through the pinned oracle
//! (`tools/oracle/ngspice`, ngspice-47) and writes the `.raw` files.
//!
//! The PDK is read through `$CAPSAICIN_PDK_SKY130` and
//! `$CAPSAICIN_PDK_GF180MCU`, as the corpus's decks read it. A deck whose
//! variable is unset is skipped, unless `CAPSAICIN_CIRCUIT_REQUIRE_PDK` is
//! set. The tolerances and what they bound are in `docs/bsim4.md`,
//! "Circuits against the oracle".

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Polarity};
use capsaicin::mna::{Assembly, Circuit};
use capsaicin::newton::{Block, OperatingPoint, Options};
use capsaicin::transient::{Sources, Tran, TranResult, TransientAnalysis, Waveform};
use capsaicin_diff::compare::{compare, CompareOptions, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot};
use capsaicin_modelcard::{Instance as Call, Library, LibraryBuilder};
use capsaicin_netlist::parse_signed_number;

mod pdk_card;
mod rederive;
mod tran_plot;

/// The committed tolerances of one deck's comparisons. A sample passes when
/// `|ours - oracle| <= atol + rtol * |oracle|`.
struct Limits {
    deck: &'static str,
    /// Node voltages in transient, in volts.
    volts: Tolerance,
    /// The charge the supply has delivered in transient, in coulombs.
    charge: Tolerance,
}

/// Operating point and DC transfer of every deck: node voltages in volts and
/// the supply current in amperes.
const DC: [Tolerance; 2] = [Tolerance::new(5e-5, 1e-4), Tolerance::new(1e-9, 1e-3)];

const fn limits(deck: &'static str, volts: f64, charge: f64) -> Limits {
    Limits {
        deck,
        volts: Tolerance::new(volts, 1e-3),
        charge: Tolerance::new(charge, 1e-3),
    }
}

const DECKS: [Limits; 6] = [
    limits("inverter_sky130", 1e-3, 2e-17),
    limits("inverter_gf180mcu", 1e-3, 2e-17),
    limits("ring_sky130", 2e-3, 5e-17),
    limits("ring_gf180mcu", 2e-3, 5e-17),
    limits("opamp_sky130", 2e-3, 1e-15),
    limits("opamp_gf180mcu", 2e-3, 1e-15),
];

/// The largest difference in the time of a ring oscillator's edge, in
/// seconds: its frequency, which the waveform tolerance bounds only loosely.
const EDGE_TOLERANCE: f64 = 1e-12;

fn decks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/circuit_decks")
}

fn number(text: &str) -> f64 {
    parse_signed_number(text).unwrap_or_else(|| panic!("a number: {text}"))
}

/// One MOSFET of a deck: its ports and the card and instance the wrapper
/// resolves to.
struct Mosfet {
    name: String,
    ports: [String; 4],
    model: String,
    card: (capsaicin::bsim4::Params, Polarity),
    instance: Instance,
}

enum Linear {
    Resistor([String; 3], f64),
    Capacitor([String; 3], f64),
    /// Name and nodes, the value at time zero and the pulse's arguments.
    Voltage([String; 3], f64, Option<Vec<f64>>),
}

struct Deck {
    linear: Vec<Linear>,
    mosfets: Vec<Mosfet>,
    temp: f64,
    /// `reltol`, `vntol` and `abstol`.
    tolerances: [f64; 3],
    dc: Option<(String, [f64; 3])>,
    tran: [f64; 4],
}

/// The deck, or `None` when its PDK variable is unset.
fn read_deck(name: &str) -> Option<Deck> {
    let path = decks_dir().join(format!("{name}.sp"));
    let text = fs::read_to_string(&path).unwrap();
    let pdk = name.rsplit('_').next().unwrap().to_ascii_uppercase();
    let variable = format!("CAPSAICIN_PDK_{pdk}");
    let Some(root) = std::env::var_os(&variable).filter(|v| !v.is_empty()) else {
        assert!(
            std::env::var_os("CAPSAICIN_CIRCUIT_REQUIRE_PDK").is_none_or(|v| v.is_empty()),
            "{name}: {variable} is not set, and this run requires every deck"
        );
        eprintln!("skipping {name}: {variable} is not set");
        return None;
    };
    let file = |field: &str| {
        let rest = field.trim_matches('"');
        let rest = rest
            .strip_prefix(&format!("${variable}/"))
            .unwrap_or_else(|| panic!("{name}: a library outside ${variable}"));
        Path::new(&root).join(rest)
    };

    let mut builder = LibraryBuilder::new();
    let mut calls: Vec<Vec<String>> = Vec::new();
    let mut deck = Deck {
        linear: Vec::new(),
        mosfets: Vec::new(),
        temp: 27.0,
        tolerances: [0.0; 3],
        dc: None,
        tran: [0.0; 4],
    };
    for line in text.lines().filter(|l| !l.starts_with('*')) {
        // `pulse(a b c)` reads as the fields `pulse a b c`.
        let spaced = if line.starts_with('v') {
            line.replace(['(', ')'], " ")
        } else {
            line.to_owned()
        };
        let f: Vec<&str> = spaced.split_whitespace().collect();
        let Some(&first) = f.first() else { continue };
        let ends = || [f[0].to_owned(), f[1].to_owned(), f[2].to_owned()];
        match first {
            ".include" => builder = builder.include(file(f[1])),
            ".lib" => builder = builder.lib_section(file(f[1]), f[2]),
            ".temp" => deck.temp = number(f[1]),
            ".options" => {
                for (slot, key) in ["reltol", "vntol", "abstol"].into_iter().enumerate() {
                    let value = f[1..]
                        .iter()
                        .find_map(|item| item.strip_prefix(key)?.strip_prefix('='))
                        .unwrap_or_else(|| panic!("{name}: no {key}"));
                    deck.tolerances[slot] = number(value);
                }
            }
            ".dc" => {
                let range = [number(f[2]), number(f[3]), number(f[4])];
                deck.dc = Some((f[1].to_owned(), range));
            }
            ".tran" => deck.tran = tran_settings(line),
            ".end" => {}
            _ if first.starts_with('r') => {
                deck.linear.push(Linear::Resistor(ends(), number(f[3])));
            }
            _ if first.starts_with('c') => {
                deck.linear.push(Linear::Capacitor(ends(), number(f[3])));
            }
            _ if first.starts_with('v') => {
                let (dc, pulse) = if f[3] == "pulse" {
                    let args: Vec<f64> = f[4..].iter().map(|v| number(v)).collect();
                    (args[0], Some(args))
                } else {
                    (number(f[3]), None)
                };
                deck.linear.push(Linear::Voltage(ends(), dc, pulse));
            }
            _ if first.starts_with('x') => {
                calls.push(f.iter().map(|s| s.to_string()).collect());
            }
            _ => panic!("{name}: unread line {line:?}"),
        }
    }

    // As the pinned oracle runs the decks, with no `.spiceinit`: bins are
    // chosen by ngspice's default rule.
    let library: Library = builder.load().unwrap_or_else(|e| panic!("{name}: {e}"));
    for f in calls {
        let subckt = f.iter().rposition(|item| !item.contains('=')).unwrap();
        let mut call = Call::subckt(f[subckt].clone());
        for item in &f[subckt + 1..] {
            let (key, value) = item.split_once('=').expect("name=value");
            call = call.with(key, number(value));
        }
        let fet = library
            .resolve(&call)
            .unwrap_or_else(|e| panic!("{name}: {}: {e}", f[0]));
        let model = fet
            .ngspice_model_name(&f[0])
            .unwrap_or_else(|| panic!("{name}: {}: no model name", f[0]))
            .to_ascii_lowercase();
        let (params, polarity, instance, _, series) =
            pdk_card::resolved(name, &f[0], deck.temp, fet);
        assert!(
            series.iter().flatten().all(|way| way.resistors.is_empty()),
            "{name}: {} has wrapper resistors",
            f[0]
        );
        deck.mosfets.push(Mosfet {
            name: f[0].clone(),
            ports: std::array::from_fn(|t| f[t + 1].clone()),
            model,
            card: (params, polarity),
            instance,
        });
    }
    Some(deck)
}

/// The block of the deck's MOSFETs, one lane each in deck order.
fn block(deck: &Deck) -> MosfetBlock {
    // The oracle checks a model's parameters once, at the geometry of the
    // last instance on it.
    let checked: HashMap<&str, [f64; 3]> = deck
        .mosfets
        .iter()
        .map(|m| {
            let size = [m.instance.w, m.instance.l, m.instance.nf];
            (m.model.as_str(), size)
        })
        .collect();
    let cards: Vec<Dc> = deck
        .mosfets
        .iter()
        .map(|m| {
            let (params, polarity) = m.card.clone();
            Dc::new(params, polarity, deck.temp).with_checked_size(checked[m.model.as_str()])
        })
        .collect();
    MosfetBlock::new(cards.iter().zip(deck.mosfets.iter().map(|m| &m.instance))).unwrap()
}

/// The assembly with the block's lanes placed, and their instance indices.
/// `swept` replaces the value of one source.
fn assemble(
    deck: &Deck,
    block: &MosfetBlock,
    swept: Option<(&str, f64)>,
) -> (Assembly, Vec<usize>) {
    let mut circuit = Circuit::new();
    for element in &deck.linear {
        match element {
            Linear::Resistor([name, a, b], ohms) => {
                circuit.resistor(name, a, b, *ohms);
            }
            Linear::Capacitor([name, a, b], farads) => {
                circuit.capacitor(name, a, b, *farads);
            }
            Linear::Voltage([name, a, b], dc, _) => {
                let value = match swept {
                    Some((source, value)) if source == name => value,
                    _ => *dc,
                };
                circuit.voltage_source(name, a, b, value);
            }
        }
    }
    for (lane, m) in deck.mosfets.iter().enumerate() {
        let ports = std::array::from_fn(|t| m.ports[t].as_str());
        circuit.nonlinear(&m.name, block.connections(lane, ports, &m.name));
    }
    let assembly = circuit.assemble().unwrap();
    let instances = deck
        .mosfets
        .iter()
        .map(|m| assembly.nonlinear.find(&m.name).unwrap())
        .collect();
    (assembly, instances)
}

/// The deck's signal names among the oracle's: all but the sweep scale.
fn saved(reference: &Plot) -> Vec<String> {
    reference
        .variables
        .iter()
        .map(|v| v.name.clone())
        .filter(|name| name != "time" && name != "v(v-sweep)")
        .collect()
}

/// Solves one operating point per value of `values` of the source `swept`,
/// and returns the signals `names` as columns.
fn operating_points(
    deck: &Deck,
    block: &MosfetBlock,
    names: &[String],
    swept: Option<(&str, &[f64])>,
) -> Vec<Vec<f64>> {
    let points = swept.map_or(1, |(_, values)| values.len());
    let [reltol, vntol, abstol] = deck.tolerances;
    let options = Options {
        reltol,
        vntol,
        abstol,
        ..Options::default()
    };
    let mut columns = vec![Vec::with_capacity(points); names.len()];
    for point in 0..points {
        let value = swept.map(|(source, values)| (source, values[point]));
        let (assembly, instances) = assemble(deck, block, value);
        let mut op = OperatingPoint::new(&assembly, &options);
        op.block(block, &instances).unwrap();
        op.solve().unwrap_or_else(|e| panic!("{value:?}: {e}"));
        for (column, name) in columns.iter_mut().zip(names) {
            let inner = &name[2..name.len() - 1];
            column.push(
                match &name[..1] {
                    "v" => op.node_voltage(inner),
                    _ => op.branch_current(inner),
                }
                .unwrap_or_else(|| panic!("no signal {name}")),
            );
        }
    }
    columns
}

fn transient(deck: &Deck, block: &MosfetBlock) -> TranResult {
    let (assembly, instances) = assemble(deck, block, None);
    let [tstep, tstop, tstart, tmax] = deck.tran;
    let sources: Vec<(&str, Waveform)> = deck
        .linear
        .iter()
        .filter_map(|element| match element {
            Linear::Voltage([name, ..], _, Some(a)) => {
                let waveform = Waveform::pulse(
                    a[0],
                    a[1],
                    Some(a[2]),
                    Some(a[3]),
                    Some(a[4]),
                    Some(a[5]),
                    Some(a[6]),
                    tstep,
                    tstop,
                );
                Some((name.as_str(), waveform.unwrap()))
            }
            _ => None,
        })
        .collect();
    let mut tran = Tran::new(tstep, tstop);
    (tran.tstart, tran.tmax) = (tstart, Some(tmax));
    [tran.reltol, tran.vntol, tran.abstol] = deck.tolerances;
    let placed: [(&dyn Block, &[usize]); 1] = [(block, &instances)];
    TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::new(sources),
        &Default::default(),
        &placed,
    )
    .unwrap()
    .run()
    .unwrap()
}

/// The oracle's plot with its columns replaced by ours.
fn like(reference: &Plot, scale: Vec<f64>, names: &[String], columns: Vec<Vec<f64>>) -> Plot {
    let mut plot = reference.clone();
    plot.n_points = scale.len();
    plot.variables = [reference.variables[0].name.as_str()]
        .into_iter()
        .chain(names.iter().map(String::as_str))
        .map(tran_plot::variable)
        .collect();
    plot.data = Data::Real(std::iter::once(scale).chain(columns).collect());
    plot
}

fn reference(deck: &str, kind: &str) -> Plot {
    raw::read_file(decks_dir().join(format!("{deck}.{kind}.raw"))).unwrap()
}

fn tran_settings(line: &str) -> [f64; 4] {
    let mut fields = line.split_whitespace().skip(1);
    std::array::from_fn(|_| number(fields.next().expect("a .tran argument")))
}

/// The waveform comparator uses the overlap of the two time grids. Check
/// each endpoint independently before integrating or comparing anything.
fn check_stop(name: &str, times: &[f64], stop: f64) {
    let end = *times.last().expect("a transient sample");
    assert!(
        (end / stop - 1.0).abs() < 1e-12,
        "{name}: ends at {end}, expected {stop}"
    );
}

#[test]
#[should_panic(expected = "ends at")]
fn a_two_sample_inverter_reference_is_incomplete() {
    let plot = reference("inverter_sky130", "tran");
    check_stop("inverter_sky130", &real(&plot, "time")[..2], 800e-12);
}

#[test]
fn committed_references_cover_each_deck_without_a_pdk() {
    for limit in &DECKS {
        let name = limit.deck;
        let text = fs::read_to_string(decks_dir().join(format!("{name}.sp"))).unwrap();
        let tran = text
            .lines()
            .find(|line| line.starts_with(".tran "))
            .unwrap();
        let stop = tran_settings(tran)[1];
        check_stop(name, &real(&reference(name, "tran"), "time"), stop);
        assert_eq!(reference(name, "op").n_points, 1, "{name}: operating point");
        if text.lines().any(|line| line.starts_with(".dc ")) {
            assert!(reference(name, "dc").n_points > 1, "{name}: DC transfer");
        }
    }
}

fn real(plot: &Plot, name: &str) -> Vec<f64> {
    let signal = plot.signal(name).unwrap_or_else(|| panic!("no {name}"));
    signal.as_real().unwrap().to_vec()
}

/// The plot with the current of `vdd` replaced by its integral from the
/// first sample, the charge through the source. The trapezoidal rule of
/// either simulator leaves a current that alternates about its value from
/// step to step, each with its own steps and phase; the integral does not.
fn integrated(plot: &Plot) -> Plot {
    let mut plot = plot.clone();
    let time = real(&plot, "time");
    let current = plot.index_of("i(vdd)").expect("the supply current");
    let Data::Real(columns) = &mut plot.data else {
        unreachable!("a transient plot is real");
    };
    let mut sum = 0.0;
    let mut last = (time[0], columns[current][0]);
    for (value, &t) in columns[current].iter_mut().zip(&time) {
        sum += 0.5 * (t - last.0) * (*value + last.1);
        last = (t, *value);
        *value = sum;
    }
    plot
}

/// Compares every saved signal, and prints the worst sample of each where
/// one fails or `CAPSAICIN_CIRCUIT_PRINT_DEVIATION` is set.
fn check(what: &str, reference: &Plot, actual: &Plot, [volts, amps]: [Tolerance; 2]) -> bool {
    let names = saved(reference);
    let options = CompareOptions {
        default: volts,
        per_signal: names
            .iter()
            .filter(|n| n.starts_with('i'))
            .map(|n| (n.clone(), amps))
            .collect(),
        signals: Some(names),
        ..CompareOptions::default()
    };
    let comparison = compare(reference, actual, &options).unwrap_or_else(|e| panic!("{what}: {e}"));
    if !comparison.passed() || std::env::var_os("CAPSAICIN_CIRCUIT_PRINT_DEVIATION").is_some() {
        for s in &comparison.signals {
            eprintln!(
                "{what} {}: {} of {} failed, max error {:e}",
                s.name, s.n_failed, comparison.n_samples, s.max_abs
            );
        }
    }
    comparison.passed()
}

/// The times `signal` crosses `level`, in either direction.
fn edges(times: &[f64], signal: &[f64], level: f64) -> Vec<f64> {
    times
        .windows(2)
        .zip(signal.windows(2))
        .filter(|(_, v)| (v[0] < level) != (v[1] < level))
        .map(|(t, v)| t[0] + (t[1] - t[0]) * (level - v[0]) / (v[1] - v[0]))
        .collect()
}

#[test]
fn circuits_match_the_oracle() {
    let mut failed = Vec::new();
    for limit in &DECKS {
        let name = limit.deck;
        let Some(deck) = read_deck(name) else {
            continue;
        };
        let block = block(&deck);

        let op = reference(name, "op");
        let names = saved(&op);
        // A one-point plot takes its first variable as the scale.
        let scale = |plot: &Plot| real(plot, &plot.variables[0].name);
        let columns = operating_points(&deck, &block, &names, None);
        let mut ours = op.clone();
        ours.data = Data::Real(
            op.variables
                .iter()
                .map(|v| match names.iter().position(|n| *n == v.name) {
                    Some(k) => columns[k].clone(),
                    None => scale(&op),
                })
                .collect(),
        );
        if !check(&format!("{name} op"), &op, &ours, DC) {
            failed.push(format!("{name} op"));
        }

        if let Some((source, [start, stop, step])) = &deck.dc {
            let dc = reference(name, "dc");
            let sweep = scale(&dc);
            let count = ((stop - start) / step).round() as usize + 1;
            assert_eq!(sweep.len(), count, "{name}: sweep points");
            let names = saved(&dc);
            let columns = operating_points(&deck, &block, &names, Some((source.as_str(), &sweep)));
            let ours = like(&dc, sweep, &names, columns);
            if !check(&format!("{name} dc"), &dc, &ours, DC) {
                failed.push(format!("{name} dc"));
            }
        }

        let tran = reference(name, "tran");
        check_stop(name, &real(&tran, "time"), deck.tran[1]);
        let result = transient(&deck, &block);
        let ours = tran_plot::plot(&result);
        check_stop(name, result.times(), deck.tran[1]);
        let (want, got) = (integrated(&tran), integrated(&ours));
        let tolerances = [limit.volts, limit.charge];
        if !check(&format!("{name} tran"), &want, &got, tolerances) {
            failed.push(format!("{name} tran"));
        }
        if name.starts_with("ring") {
            let supply = deck.linear.iter().find_map(|e| match e {
                Linear::Voltage([n, ..], dc, None) if n == "vdd" => Some(*dc),
                _ => None,
            });
            let level = 0.5 * supply.expect("a vdd source");
            let want = edges(&real(&tran, "time"), &real(&tran, "v(n4)"), level);
            let got = edges(result.times(), &result.signal("v(n4)").unwrap(), level);
            assert!(
                want.len() >= 4,
                "{name}: {} edges, no oscillation",
                want.len()
            );
            assert_eq!(got.len(), want.len(), "{name}: edges");
            let worst = got
                .iter()
                .zip(&want)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            eprintln!("{name}: {} edges, worst {worst:e} s", want.len());
            if worst > EDGE_TOLERANCE {
                failed.push(format!("{name} edges"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// Re-runs the oracle and holds the committed `.raw` files to what it writes
/// now. Enabled with `CAPSAICIN_NGSPICE=/path/to/ngspice` and both PDK
/// variables; the pinned oracle is `tools/oracle/ngspice`.
#[test]
#[ignore = "needs ngspice and the PDKs"]
fn committed_raw_files_match_a_live_ngspice() {
    let work = rederive::rederive(&decks_dir(), "capsaicin-circuit-decks");
    for limit in &DECKS {
        let name = limit.deck;
        let kinds: &[&str] = if name.starts_with("inverter") {
            &["dc", "op", "tran"]
        } else {
            &["op", "tran"]
        };
        for kind in kinds {
            let committed = reference(name, kind);
            let live = raw::read_file(work.join(format!("{name}.{kind}.raw")))
                .unwrap_or_else(|e| panic!("{name} {kind}: {e}"));
            assert_eq!(live.data, committed.data, "{name} {kind}");
        }
    }
    let _ = fs::remove_dir_all(&work);
}
