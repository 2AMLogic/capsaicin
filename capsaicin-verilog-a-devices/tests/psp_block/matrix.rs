//! The generated PSP block held to the oracle over the matrix of
//! `tools/oracle/psp-matrix`: DC terminal currents, conductances and
//! capacitances of both polarities, two cards, five geometries, three
//! temperatures and eight biases ([`docs/verilog-a.md`], "The PSP block").
//!
//! The cards and the geometries are read from the committed deck,
//! `tools/oracle/decks/psp103-matrix.sp.in`, and the biases, temperatures,
//! tolerance and floors from `tools/oracle/expected/psp103-matrix.txt`.
//!
//! The observable is the oracle's: the DC current of each of the four ports,
//! and the admittance `Y = G + j omega C` of the ports from AC analysis at
//! `FREQUENCY`, with the internal nodes eliminated by the solve. At each point four
//! copies each drive one AC port. A fifth measures the gate diagonal with
//! the gate at AC ground.
//!
//! [`docs/verilog-a.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md

mod common;

use std::collections::HashMap;
use std::f64::consts::TAU;
use std::path::PathBuf;

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit, Complex};
use capsaicin::newton::{OperatingPoint, Options};
use capsaicin_verilog_a_devices::Argument;
use common::{block, nodes};
use psp_device::psp103va::PSP103VAInstance;

/// The frequency of the deck's AC analyses, in hertz.
const FREQUENCY: f64 = 1e6;

/// The terminals, in the order of the expected file's columns.
const PORTS: [&str; 4] = ["d", "g", "s", "b"];

/// The gate diagonal uses a separate copy to resolve the small gate current.
const COPIES: [&str; 5] = ["d", "g", "s", "b", "gg"];

/// The relative tolerance and the absolute floors, in A, S and F, which the
/// expected file states too.
const RELTOL: f64 = 1e-3;
const FLOORS: [f64; 3] = [1e-12, 1e-14, 1e-18];
const CLASSES: [&str; 3] = ["current", "conductance", "capacitance"];

/// The entries of one point: 4 currents, 16 conductances, 16 capacitances.
const ENTRIES: usize = 36;

/// The class of entry `k` of a point.
fn class(k: usize) -> usize {
    match k {
        0..=3 => 0,
        4..=19 => 1,
        _ => 2,
    }
}

fn read(relative: &str) -> String {
    let path = PathBuf::from(env!("CAPSAICIN_PSP_REPO")).join(relative);
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{relative}: {error}"))
}

/// A number of a deck, with its scale suffix if it has one.
fn number(text: &str) -> f64 {
    let (digits, scale) = match text.as_bytes().last() {
        Some(b'u') => (&text[..text.len() - 1], 1e-6),
        Some(b'p') => (&text[..text.len() - 1], 1e-12),
        Some(b'n') => (&text[..text.len() - 1], 1e-9),
        _ => (text, 1.0),
    };
    let value: f64 = digits
        .parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"));
    value * scale
}

/// `name=value` as the upper-case parameter of the model and its value.
fn parameter(text: &str) -> (String, f64) {
    let (name, value) = text
        .split_once('=')
        .unwrap_or_else(|| panic!("{text} is not name=value"));
    (name.to_uppercase(), number(value))
}

/// What the deck states: the parameters of each card, and the parameters of
/// each geometry.
struct Deck {
    cards: HashMap<String, Vec<(String, f64)>>,
    geometries: HashMap<String, Vec<(String, f64)>>,
}

fn deck() -> Deck {
    let text = read("tools/oracle/decks/psp103-matrix.sp.in");
    let mut cards = HashMap::new();
    let mut geometries = HashMap::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if line.starts_with(".model ") {
            assert_eq!(fields[2], "psp103va", "{line}");
            cards.insert(
                fields[1].to_owned(),
                fields[3..].iter().map(|f| parameter(f)).collect(),
            );
        } else if line.starts_with('N') {
            // N<card>_<geometry>_<copy> d g s b card w=.. l=.. ...
            let name: Vec<&str> = fields[0][1..].split('_').collect();
            geometries.insert(
                name[1].to_owned(),
                fields[6..].iter().map(|f| parameter(f)).collect(),
            );
        }
    }
    assert_eq!((cards.len(), geometries.len()), (4, 5));
    Deck { cards, geometries }
}

/// One point of the expected file.
struct Point {
    label: String,
    card: String,
    geometry: String,
    celsius: f64,
    /// The port voltages, d g s b.
    volts: [f64; 4],
    want: [f64; ENTRIES],
}

fn expected() -> Vec<Point> {
    let text = read("tools/oracle/expected/psp103-matrix.txt");
    let stated = |line: String| {
        assert!(
            text.lines().any(|l| l == line),
            "the expected file does not state {line:?}"
        );
    };
    stated(format!("reltol {RELTOL:e}"));
    stated(format!("floor I {:e}", FLOORS[0]));
    stated(format!("floor G {:e}", FLOORS[1]));
    stated(format!("floor C {:e}", FLOORS[2]));
    let points: Vec<Point> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("reltol") && !l.starts_with("floor"))
        .map(|line| {
            let f: Vec<&str> = line.split(' ').collect();
            assert_eq!(f.len(), 8 + ENTRIES, "{line}");
            let parse = |k: usize| f[k].parse::<f64>().unwrap();
            Point {
                label: f[..4].join(" "),
                card: f[0].to_owned(),
                geometry: f[1].to_owned(),
                celsius: parse(2),
                volts: std::array::from_fn(|k| parse(4 + k)),
                want: std::array::from_fn(|k| parse(8 + k)),
            }
        })
        .collect();
    assert_eq!(points.len(), 4 * 5 * 3 * 8, "the matrix");
    points
}

/// The instance of a card and a geometry at `celsius`.
fn instance(deck: &Deck, point: &Point) -> PSP103VAInstance {
    let mut mfactor = 1.0;
    let mut overrides: Vec<(&str, Argument)> = Vec::new();
    for (name, value) in deck.cards[&point.card]
        .iter()
        .chain(&deck.geometries[&point.geometry])
    {
        match name.as_str() {
            "M" => mfactor = *value,
            name => overrides.push((name, Argument::from(*value))),
        }
    }
    let mut instance = PSP103VAInstance::bind(point.celsius + 273.15, &overrides)
        .unwrap_or_else(|error| panic!("{}: {error:?}", point.label));
    instance.mfactor = mfactor;
    instance
}

/// The block's entries at `point`.
fn solve(deck: &Deck, point: &Point) -> [f64; ENTRIES] {
    let instance = instance(deck, point);
    let mut circuit = Circuit::new();
    for excited in COPIES {
        for (terminal, port) in PORTS.iter().enumerate() {
            // The gg drive is the g drive shifted by -1 V on every port.
            let magnitude = match (excited, *port) {
                ("gg", "g") => 0.0,
                ("gg", _) => -1.0,
                (copy, port) if port == copy => 1.0,
                _ => 0.0,
            };
            circuit.voltage_source_ac(
                format!("v{excited}_{port}"),
                format!("{port}_{excited}"),
                "0",
                point.volts[terminal],
                Ac::new(magnitude, 0.0),
            );
        }
        let ports = PORTS.map(|port| format!("{port}_{excited}"));
        circuit.nonlinear(
            format!("N{excited}"),
            nodes(&instance, excited, ports.each_ref().map(String::as_str)),
        );
    }
    let assembly = circuit.assemble().unwrap();
    let instances: Vec<usize> = COPIES
        .iter()
        .map(|copy| assembly.nonlinear.find(&format!("N{copy}")).unwrap())
        .collect();
    let block = block(&vec![instance; COPIES.len()], true);
    let options = Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-15,
        gmin: 0.0,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &instances).unwrap();
    op.solve()
        .unwrap_or_else(|error| panic!("{}: {error}", point.label));
    let ac = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&[FREQUENCY])
        .unwrap_or_else(|error| panic!("{}: {error}", point.label));
    // The current into terminal i is minus the current of its source.
    let into = |column: usize, row: usize| {
        let port = PORTS[row];
        let copy = if port == "g" && PORTS[column] == "g" {
            "gg"
        } else {
            PORTS[column]
        };
        let y: Complex = ac.signal(&format!("i(v{copy}_{port})")).unwrap()[0];
        Complex::new(-y.re, -y.im)
    };
    std::array::from_fn(|k| match class(k) {
        0 => -op.branch_current(&format!("vd_{}", PORTS[k])).unwrap(),
        1 => into((k - 4) % 4, (k - 4) / 4).re,
        _ => into((k - 20) % 4, (k - 20) / 4).im / (TAU * FREQUENCY),
    })
}

/// The relative error as a share of the tolerance in docs/models.md.
fn share(got: f64, want: f64, floor: f64) -> f64 {
    if !got.is_finite() || !want.is_finite() {
        return f64::INFINITY;
    }
    let magnitude = got.abs().max(want.abs());
    if magnitude <= floor {
        0.0
    } else {
        (got - want).abs() / magnitude / RELTOL
    }
}

/// What a comparison found in one class.
#[derive(Clone, Default)]
struct Found {
    checked: usize,
    /// Entries no larger than the floor on both sides.
    below: usize,
    failed: usize,
    /// The largest share of a tolerance, and where.
    worst: f64,
    at: String,
    /// The largest absolute difference.
    difference: f64,
}

fn compare<'a>(points: impl Iterator<Item = (&'a Point, &'a [f64; ENTRIES])>) -> [Found; 3] {
    let mut found: [Found; 3] = Default::default();
    for (point, got) in points {
        for (k, (&got, &want)) in got.iter().zip(&point.want).enumerate() {
            let class = class(k);
            let found = &mut found[class];
            let share = share(got, want, FLOORS[class]);
            found.checked += 1;
            if got.abs().max(want.abs()) <= FLOORS[class] {
                found.below += 1;
            }
            if share > 1.0 {
                found.failed += 1;
            }
            found.difference = found.difference.max((got - want).abs());
            if share > found.worst || found.at.is_empty() {
                found.worst = share;
                found.at = format!(
                    "{} entry {k}: {got:e} here, {want:e} in the oracle",
                    point.label
                );
            }
        }
    }
    found
}

#[test]
fn the_matrix_meets_the_oracle() {
    let deck = deck();
    let points = expected();
    let solved: Vec<[f64; ENTRIES]> = points.iter().map(|p| solve(&deck, p)).collect();
    let found = compare(points.iter().zip(&solved));
    for (class, found) in CLASSES.iter().zip(&found) {
        println!(
            "matrix {class}: {} checked, {} at or below the floor, {} failed, largest share of the tolerance {:e} ({}), largest difference {:e}",
            found.checked, found.below, found.failed, found.worst, found.at, found.difference
        );
    }
    assert!(found.iter().all(|f| f.failed == 0), "the matrix differs");

    // The negative check, in each class. Relative part: the largest entry of
    // the matrix off by ten tolerances is refused, off by half of one is not.
    // Floor: its smallest entry off by ten floors is refused, off by half of
    // one is not.
    for (class_at, (name, floor)) in CLASSES.iter().zip(FLOORS).enumerate() {
        let entries = || {
            points.iter().flat_map(|point| {
                (0..ENTRIES)
                    .filter(|&k| class(k) == class_at)
                    .map(move |k| (point, k))
            })
        };
        let by_magnitude = |a: &(&Point, usize), b: &(&Point, usize)| {
            a.0.want[a.1].abs().total_cmp(&b.0.want[b.1].abs())
        };
        let (large, large_k) = entries().max_by(by_magnitude).unwrap();
        let (small, small_k) = entries().min_by(by_magnitude).unwrap();
        assert!(small.want[small_k].abs() <= floor / 2.0);
        for (part, refused) in [(10.0, 1), (0.5, 0)] {
            for (point, k, value) in [
                (large, large_k, large.want[large_k] * (1.0 + part * RELTOL)),
                (small, small_k, small.want[small_k] + part * floor),
            ] {
                let mut got = point.want;
                got[k] = value;
                let found = compare(std::iter::once((point, &got)));
                assert_eq!(
                    found[class_at].failed, refused,
                    "{}: a {name} off by {part} tolerances",
                    point.label
                );
            }
        }
    }
}

#[test]
fn conductances_just_above_the_floor_need_relative_agreement() {
    let points = expected();
    let point = points
        .iter()
        .find(|p| p.label == "pc narrow 27 rev")
        .unwrap();
    let ggs = 4 + PORTS.len() + 2; // four currents, then G in row-major order
    assert!(point.want[ggs].abs() > FLOORS[1]);
    let mut got = point.want;
    got[ggs] *= 1.05;
    assert_eq!(compare(std::iter::once((point, &got)))[1].failed, 1);
}

#[test]
fn oracle_gate_diagonal_agrees_with_the_other_three_excitations() {
    for point in expected() {
        // Adding a common AC voltage to all ports leaves gate current unchanged.
        let gate_row = &point.want[8..12];
        let gg = gate_row[1];
        let from_other_drives = -(gate_row[0] + gate_row[2] + gate_row[3]);
        assert!(
            share(gg, from_other_drives, FLOORS[1]) <= 1.0,
            "{}: Ggg {gg:e} S, other three drives give {from_other_drives:e} S",
            point.label
        );
    }
}
