//! AC sweeps agree with the oracle.
//!
//! `tests/ac_decks/*.raw` holds what the pinned oracle
//! (`tools/oracle/ngspice`, ngspice-47) wrote for the three AC decks of
//! `corpus/decks/generic/`, for `ac_decks/controlled-phase.sp` and for the
//! four decks with nonlinear devices beside it, and `ac_decks/grids.expected`
//! the frequencies it laid out for the cards of `grids.txt`;
//! `ac_decks/update_expected.sh` regenerates them. Each deck is swept here
//! over the grid of its own `.ac` card and compared with `capsaicin-diff`,
//! after the frequency points are held to be the same.
//!
//! The decks with nonlinear devices are built from the blocks in
//! `tests/common`, solved at their operating point and swept around it
//! (`AcAnalysis::around`). Their cards carry `.options reltol=1e-6` and the
//! operating point here is solved to round-off, so that the comparison
//! measures the small-signal model and not where the oracle stopped: at
//! its default `reltol` of 1e-3 the oracle's operating point lies 3e-6 V
//! off the root, which the diode's exponential turns into 1e-4 on the
//! conductance, and at 1e-6 what remains of that is 5e-7. The diode decks
//! are therefore held to `rtol = 1e-5`, and the transconductor deck, whose
//! behavioural sources the oracle differentiates exactly, to the `1e-10` of
//! the linear decks.

use capsaicin::ac::{AcAnalysis, AcResult, FrequencyGrid, Spacing};
use capsaicin::bsim4::{Dc, Instance, MosfetBlock, Params, Polarity};
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::{Block, OperatingPoint, Options};
use capsaicin::solver::left_looking::ComplexLeftLooking;
use capsaicin::solver::{Pattern, SparseLu};
use capsaicin_diff::compare::{compare, CompareOptions, Comparison, Tolerance};
use capsaicin_diff::raw::{self, Data, Plot, Variable};
use capsaicin_netlist::{parse_number, AcSweepKind, Analysis, Expr, ExprKind, Statement};
use std::f64::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
#[path = "../benches/solver/deck.rs"]
mod deck;

mod common;
use common::{Diode, InverterHalf, KELVIN};

/// The largest relative difference between two frequencies that are the
/// same point.
const FREQUENCY_RTOL: f64 = 1e-12;

/// The committed tolerance of each deck: a sample passes when
/// `|ours - oracle| <= atol + rtol * |oracle|`, in volts or amperes. Both
/// sides solve one linear system per frequency, so the difference is
/// round-off.
const DECKS: [(&str, &str, Tolerance); 4] = [
    (
        "rlc-resonance-ac",
        "../corpus/decks/generic/rlc-resonance-ac.spice",
        Tolerance::new(1e-15, 1e-10),
    ),
    (
        "rc-ladder-ac",
        "../corpus/decks/generic/rc-ladder-ac.spice",
        Tolerance::new(1e-15, 1e-10),
    ),
    (
        "lc-ladder-ac",
        "../corpus/decks/generic/lc-ladder-ac.spice",
        Tolerance::new(1e-15, 1e-9),
    ),
    (
        "controlled-phase",
        "tests/ac_decks/controlled-phase.sp",
        Tolerance::new(1e-15, 1e-10),
    ),
];

/// The committed tolerance of each deck with nonlinear devices, by the
/// name of its deck under `ac_decks/`.
const NONLINEAR_DECKS: [(&str, Tolerance); 4] = [
    ("bsim4-substrate-ac", Tolerance::new(1e-12, 1e-5)),
    ("diode-ac", Tolerance::new(1e-15, 1e-5)),
    ("diode-ac-bias-temp", Tolerance::new(1e-15, 1e-5)),
    ("transconductor-ac", Tolerance::new(1e-15, 1e-10)),
];

/// The tolerances the operating points are solved to here: tight enough
/// that the solution is at the root to round-off.
fn exact() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-15,
        vntol: 1e-15,
        ..Options::default()
    }
}

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn decks_dir() -> PathBuf {
    manifest_dir().join("tests/ac_decks")
}

/// A literal number of a deck card.
fn literal(expr: &Expr) -> f64 {
    match &expr.kind {
        ExprKind::Num(value) => *value,
        other => panic!("not a literal number: {other:?}"),
    }
}

/// The grid of the `.ac` card of a deck the parser reads.
fn grid(text: &str) -> FrequencyGrid {
    let parsed = capsaicin_netlist::parse_str(text).unwrap();
    parsed
        .statements
        .iter()
        .find_map(|statement| match statement {
            Statement::Analysis(card) => match &card.analysis {
                Analysis::Ac(ac) => Some(FrequencyGrid {
                    spacing: match ac.kind {
                        AcSweepKind::Dec => Spacing::Decade,
                        AcSweepKind::Oct => Spacing::Octave,
                        AcSweepKind::Lin => Spacing::Linear,
                    },
                    points: literal(&ac.points) as usize,
                    start: literal(&ac.fstart),
                    stop: literal(&ac.fstop),
                }),
                _ => None,
            },
            _ => None,
        })
        .expect("an .ac card")
}

/// The grid of the `.ac` card of a deck the parser cannot read, which
/// holds devices outside the linear subset: the card is read as the
/// `grids.expected` lines are.
fn ac_card(text: &str) -> FrequencyGrid {
    let card = text
        .lines()
        .find_map(|line| line.trim().strip_prefix(".ac"))
        .expect("an .ac card");
    let fields: Vec<&str> = card.split_whitespace().collect();
    let [kind, points, start, stop] = fields[..] else {
        panic!("not an .ac card: {card}");
    };
    FrequencyGrid {
        spacing: match kind {
            "dec" => Spacing::Decade,
            "oct" => Spacing::Octave,
            "lin" => Spacing::Linear,
            other => panic!("unknown spacing {other}"),
        },
        points: points.parse().unwrap(),
        start: parse_number(start).unwrap(),
        stop: parse_number(stop).unwrap(),
    }
}

/// The circuit of a deck and the grid of its `.ac` card. `None` when the
/// deck is not in the checkout, as in a packaged crate.
fn load(path: &str) -> Option<(Assembly, FrequencyGrid)> {
    let path = manifest_dir().join(path);
    if !path.exists() && !manifest_dir().join("../.git").exists() {
        return None;
    }
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Some((deck::assemble(&text).unwrap(), grid(&text)))
}

/// The circuit of a deck with nonlinear devices: its assembly, the grid
/// of its `.ac` card, and the blocks its instances need with the names of
/// the instances each takes.
struct Built {
    assembly: Assembly,
    grid: FrequencyGrid,
    blocks: Vec<Box<dyn Block>>,
    instances: Vec<Vec<usize>>,
}

/// Builds the circuit of the deck `name` under `ac_decks/` as `tests/common`
/// blocks. `None` when the deck is not in the checkout, as in a packaged
/// crate.
fn build(name: &str) -> Option<Built> {
    let path = decks_dir().join(format!("{name}.sp"));
    if !path.exists() && !manifest_dir().join("../.git").exists() {
        return None;
    }
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut circuit = Circuit::new();
    let mut blocks: Vec<Box<dyn Block>> = Vec::new();
    let mut names: Vec<Vec<&str>> = Vec::new();
    match name {
        "bsim4-substrate-ac" => {
            let card = |network: bool| {
                let mut params = Params::with_polarity(Polarity::Nmos);
                for (key, value) in [
                    ("version", 4.5),
                    ("toxe", 4e-9),
                    ("toxm", 4e-9),
                    ("toxp", 4e-9),
                    ("paramchk", 0.0),
                    ("vth0", 0.4),
                    ("u0", 0.04),
                    ("cjd", 1e-3),
                    ("rbodymod", f64::from(network)),
                    ("rbpb", 1e4),
                    ("rbps", 1e4),
                    ("rbpd", 1e4),
                    ("rbsb", 1e4),
                    ("rbdb", 1e4),
                ] {
                    assert!(params.set(key, value), "{key}");
                }
                Dc::new(params, Polarity::Nmos, 27.0)
            };
            let mut instance = Instance::default();
            for (key, value) in [("w", 2e-6), ("l", 2e-7), ("ad", 1e-10)] {
                assert!(instance.set(key, value));
            }
            let block =
                MosfetBlock::new([(&card(true), &instance), (&card(false), &instance)]).unwrap();
            circuit
                .voltage_source_ac("vd", "d", "0", 0.5, Ac::ONE)
                .voltage_source_ac("vbare", "bare", "0", 0.5, Ac::ONE);
            for (lane, (name, drain)) in [("m1", "d"), ("m2", "bare")].into_iter().enumerate() {
                circuit.nonlinear(name, block.connections(lane, [drain, "0", "0", "0"], name));
            }
            blocks.push(Box::new(block));
            names.push(vec!["m1", "m2"]);
        }
        "diode-ac" => {
            circuit
                .voltage_source_ac("v1", "in", "0", 5.0, Ac::ONE)
                .resistor("r1", "in", "a", 1e3)
                .capacitor("c1", "a", "0", 10e-9)
                .nonlinear("d1", ["a", "0"]);
            blocks.push(Box::new(Diode::new(vec![1e-14], vec![1.0], KELVIN, true)));
            names.push(vec!["d1"]);
        }
        "diode-ac-bias-temp" => {
            // The deck runs at 100 °C with the model's tnom there, so its
            // `is` is the saturation current at 373.15 K.
            circuit
                .voltage_source_ac("v1", "in", "0", 3.0, Ac::ONE)
                .resistor("r1", "in", "a", 1e3)
                .capacitor("c1", "a", "0", 10e-9)
                .nonlinear("d1", ["a", "0"]);
            blocks.push(Box::new(Diode::new(vec![1e-14], vec![1.0], 373.15, true)));
            names.push(vec!["d1"]);
        }
        "transconductor-ac" => {
            circuit
                .voltage_source_ac("v1", "in", "0", 1.1, Ac::ONE)
                .voltage_source("v2", "vdd", "0", 1.8)
                .capacitor("c1", "out", "0", 1e-9)
                .nonlinear("b1", ["out", "vdd", "in"])
                .nonlinear("b2", ["out", "0", "in"]);
            for pull_up in [true, false] {
                blocks.push(Box::new(InverterHalf {
                    pull_up,
                    k: 1e-3,
                    center: 0.9,
                    width: 0.1,
                }));
                names.push(vec![if pull_up { "b1" } else { "b2" }]);
            }
        }
        other => panic!("no circuit is built for the deck {other}"),
    }
    let assembly = circuit.assemble().unwrap();
    let instances = names
        .iter()
        .map(|list| {
            list.iter()
                .map(|name| assembly.nonlinear.find(name).expect("the deck's instance"))
                .collect()
        })
        .collect();
    Some(Built {
        assembly,
        grid: ac_card(&text),
        blocks,
        instances,
    })
}

fn sweep(assembly: &Assembly, grid: FrequencyGrid) -> AcResult {
    let frequencies = grid.frequencies().unwrap();
    AcAnalysis::new(assembly)
        .unwrap()
        .sweep(&frequencies)
        .unwrap()
}

/// Sweeps a deck with nonlinear devices around its operating point.
fn sweep_around(built: &Built) -> AcResult {
    let mut op = OperatingPoint::new(&built.assembly, &exact());
    for (block, instances) in built.blocks.iter().zip(&built.instances) {
        op.block(block.as_ref(), instances).unwrap();
    }
    op.solve()
        .unwrap_or_else(|e| panic!("the operating point: {e}"));
    AcAnalysis::around(&op)
        .unwrap()
        .sweep(&built.grid.frequencies().unwrap())
        .unwrap()
}

/// The result as a plot of the form the oracle writes.
fn plot(result: &AcResult) -> Plot {
    let variable = |name: &str| Variable {
        name: name.to_owned(),
        kind: String::new(),
        extra: Vec::new(),
    };
    let column = |z: Complex| capsaicin_diff::Complex { re: z.re, im: z.im };
    let mut variables = vec![variable("frequency")];
    let mut columns = vec![result
        .frequencies()
        .iter()
        .map(|&f| column(Complex::new(f, 0.0)))
        .collect::<Vec<_>>()];
    for name in result.names() {
        variables.push(variable(name));
        columns.push(
            result
                .signal(name)
                .unwrap()
                .into_iter()
                .map(column)
                .collect(),
        );
    }
    Plot {
        title: String::new(),
        date: None,
        command: None,
        plot_name: None,
        flags: vec!["complex".to_owned()],
        n_points: result.frequencies().len(),
        variables,
        data: Data::Complex(columns),
    }
}

fn assert_same_frequencies(what: &str, actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len(), "{what}: number of points");
    for (k, (&a, &e)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (a - e).abs() <= FREQUENCY_RTOL * e.abs(),
            "{what}: point {k} is at {a} Hz, the oracle's at {e} Hz"
        );
    }
}

/// Compares `actual` with the oracle's `reference` on every vector the oracle
/// saved, after holding the frequencies to be the same.
fn against_oracle(name: &str, actual: &Plot, tolerance: Tolerance) -> Comparison {
    let reference = raw::read_file(decks_dir().join(format!("{name}.raw"))).unwrap();
    let frequencies = |plot: &Plot| -> Vec<f64> {
        let scale = plot.scale();
        (0..scale.len()).map(|k| scale.get(k).re).collect()
    };
    assert_same_frequencies(name, &frequencies(actual), &frequencies(&reference));
    let saved = reference.variables[1..]
        .iter()
        .map(|v| v.name.clone())
        .collect();
    let options = CompareOptions {
        signals: Some(saved),
        default: tolerance,
        ..CompareOptions::default()
    };
    compare(&reference, actual, &options).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn sweeps_match_the_oracle() {
    for (name, path, tolerance) in DECKS {
        let Some((assembly, grid)) = load(path) else {
            continue;
        };
        let comparison = against_oracle(name, &plot(&sweep(&assembly, grid)), tolerance);
        assert!(comparison.passed(), "{name}: {comparison:#?}");
    }
}

#[test]
fn sweeps_around_the_operating_point_match_the_oracle() {
    for (name, tolerance) in NONLINEAR_DECKS {
        let Some(built) = build(name) else {
            continue;
        };
        let comparison = against_oracle(name, &plot(&sweep_around(&built)), tolerance);
        assert!(comparison.passed(), "{name}: {comparison:#?}");
    }
}

/// The negative control: with the admittance of every capacitor conjugated,
/// the same comparison fails.
#[test]
fn conjugated_capacitors_fail_the_comparison() {
    let (name, path, tolerance) = DECKS[1];
    let Some((assembly, grid)) = load(path) else {
        return;
    };
    let mut actual = plot(&sweep(&assembly, grid));
    let mna = assembly.pattern();
    let pattern = Pattern::new(
        mna.dimension(),
        mna.column_ptr().to_vec(),
        mna.rows().to_vec(),
    )
    .unwrap();
    let symbolic = ComplexLeftLooking::analyze(&pattern).unwrap();
    let mut system = assembly.matrix::<Complex>();
    let mut x = vec![Complex::ZERO; assembly.dimension()];
    let Data::Complex(columns) = &mut actual.data else {
        unreachable!("the plot is complex");
    };
    for (point, f) in grid.frequencies().unwrap().into_iter().enumerate() {
        system.clear();
        assembly.stamp_ac(TAU * f, &mut system);
        // `j omega C - 2 j omega C` leaves `-j omega C`.
        assembly.capacitors.stamp_ac(-2.0 * TAU * f, &mut system);
        let mut numeric = ComplexLeftLooking::factor(&symbolic, system.values()).unwrap();
        ComplexLeftLooking::solve(&mut numeric, system.rhs_values(), &mut x);
        for (column, z) in columns[1..].iter_mut().zip(&x) {
            column[point] = capsaicin_diff::Complex { re: z.re, im: z.im };
        }
    }
    let comparison = against_oracle(name, &actual, tolerance);
    assert!(!comparison.passed(), "the conjugated circuit passed");
}

#[test]
fn grids_match_the_oracle() {
    let expected = fs::read_to_string(decks_dir().join("grids.expected")).unwrap();
    let cards = fs::read_to_string(decks_dir().join("grids.txt")).unwrap();
    let cards: Vec<&str> = cards
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let mut compared = Vec::new();
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let (card, frequencies) = line.split_once(':').expect("`card: frequencies`");
        let fields: Vec<&str> = card.split_whitespace().collect();
        let [kind, points, start, stop] = fields[..] else {
            panic!("not an .ac card: {card}");
        };
        let grid = FrequencyGrid {
            spacing: match kind {
                "dec" => Spacing::Decade,
                "oct" => Spacing::Octave,
                "lin" => Spacing::Linear,
                other => panic!("unknown spacing {other}"),
            },
            points: points.parse().unwrap(),
            start: parse_number(start).unwrap(),
            stop: parse_number(stop).unwrap(),
        };
        let frequencies: Vec<f64> = frequencies
            .split_whitespace()
            .map(|f| f.parse().unwrap())
            .collect();
        assert_same_frequencies(card, &grid.frequencies().unwrap(), &frequencies);
        compared.push(card);
    }
    assert_eq!(compared, cards, "grids.expected is out of date");
}
