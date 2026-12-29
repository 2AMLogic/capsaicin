//! The blocks that `tools/oracle/mom-device` writes from the pinned SG13G2
//! `cap_cmomi` and `cap_cmomf` sources, held to the oracle's decks and to
//! themselves. The command compiles this file beside those blocks, in a crate
//! outside the repository, because the blocks are derived from the sources and
//! are never committed ([`docs/verilog-a.md`], "The MoM capacitor blocks").
//!
//! The decks are `tools/oracle/decks/cap_cmomi.sp.in` and
//! `cap_cmomf.sp.in`, and `tools/oracle/expected/` holds what the oracle
//! printed for them. Each instance here is one of the deck's, connected the
//! same way: ports from sources of its own for DC and AC, and behind 1 kOhm
//! from one ramp for the transient.
//!
//! - **gmin.** Neither model reads `gmin`, and the oracle adds none to a
//!   compiled model's branches, while a generated block places the circuit's
//!   `gmin` across its current branches. DC and AC therefore solve at
//!   `gmin = 0`. `TransientAnalysis` takes no `gmin` and uses 1e-12 S, the
//!   size of the models' own DC anchors, so the transient runs each block
//!   inside `NoGmin`, which hands it zero. The wrapper hides that difference
//!   from this comparison; issue #586 tracks removing it.
//! - **DC** is within `DC_RELTOL` of each current plus `DC_ABSTOL`, **AC**
//!   within `AC_RELTOL` of each complex current's magnitude. Both allowances
//!   are for the roundoff of an ampere-scale conductance in series with
//!   picoampere leakage: a node one unit in the last place from its
//!   neighbour.
//! - **Transient.** Both simulators take steps of at most 0.1 ps with the
//!   trapezoidal rule; the result here is interpolated linearly onto the
//!   oracle's 10 ps grid. A value is within `TRAN_RELTOL` of the largest
//!   magnitude its vector reaches.
//!
//! The blocks are then held to themselves: `dI/dV` and `dQ/dV`, the branch
//! flows of `cap_cmomi` included, against central differences; currents and
//! charges summing to zero over the nodes; and each lane of a block against
//! the same instance alone, to the bit.
//!
//! [`docs/verilog-a.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md

use std::collections::HashMap;
use std::path::PathBuf;

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options};
use capsaicin::transient::{InitialConditions, Method, Sources, Tran, TransientAnalysis, Waveform};
use capsaicin_verilog_a_devices::Argument;
use mom_device::cap_cmomf::{CapCmomf, CapCmomfInstance};
use mom_device::cap_cmomi::{CapCmomi, CapCmomiInstance};

/// The oracle's nominal temperature, 27 °C.
const KELVIN: f64 = 300.15;

/// The tolerances of a DC current and of an AC current. Both circuits are
/// linear, so what separates the two simulators is roundoff: measured on
/// 2026-12-29 at most 2.8e-17 A in DC, against currents of 1e-11 A and more,
/// and 7.4e-9 of the current in AC, at 1 MHz.
const DC_RELTOL: f64 = 1e-9;
const DC_ABSTOL: f64 = 2e-16;
const AC_RELTOL: f64 = 1e-7;

/// The tolerance of a transient value, as a share of the largest magnitude of
/// its vector: the truncation and interpolation error of the two step
/// sequences. Measured on 2026-12-29 at most 8.2e-6.
const TRAN_RELTOL: f64 = 1e-4;

/// The AC frequencies of the decks, in hertz.
const FREQUENCIES: [f64; 6] = [1e6, 1e9, 10e9, 30e9, 50e9, 100e9];

/// The corners of the decks' ramp, `(seconds, volts)`.
const RAMP: [(f64, f64); 6] = [
    (0.0, 0.0),
    (20e-12, 0.0),
    (120e-12, 1.0),
    (300e-12, 1.0),
    (400e-12, 0.0),
    (600e-12, 0.0),
];

/// The grid and the step ceiling of `.tran 10p 600p 0 0.1p`.
const TSTEP: f64 = 10e-12;
const TSTOP: f64 = 600e-12;
const TMAX: f64 = 0.1e-12;

/// The series resistance of each transient instance, in ohms.
const RESISTANCE: f64 = 1e3;

/// The step of the central differences: volts, or amperes for a flow. The
/// models are linear, so a long step only reduces the roundoff.
const DIFFERENCE_STEP: f64 = 1e-3;
/// How far a derivative may be from its difference, as a share of the largest
/// derivative of the same equation, and how far a sum over the nodes may be
/// from zero, as a share of the sum of magnitudes.
const DIFFERENCE_RELTOL: f64 = 1e-7;
const SUM_RELTOL: f64 = 1e-12;

/// One instance of a deck: `w` and `l` in metres, the metal layers, the feed
/// code of `cap_cmomi` and the multiplier.
#[derive(Clone, Copy)]
struct Geometry {
    w: f64,
    l: f64,
    mmin: i32,
    mmax: i32,
    feed: Option<i32>,
    m: f64,
}

const fn cmomi(w: f64, l: f64, mmin: i32, mmax: i32, feed: i32, m: f64) -> Geometry {
    Geometry {
        w,
        l,
        mmin,
        mmax,
        feed: Some(feed),
        m,
    }
}

const fn cmomf(w: f64, l: f64, mmin: i32, mmax: i32, m: f64) -> Geometry {
    Geometry {
        w,
        l,
        mmin,
        mmax,
        feed: None,
        m,
    }
}

/// One model: its name, its instances and the voltages its deck puts on the
/// ports, DC and AC.
struct Model {
    name: &'static str,
    ports: &'static [(&'static str, &'static str, f64, f64)],
    instances: &'static [Geometry],
    block: fn(&[Geometry]) -> Box<dyn Block>,
}

/// For each port: the letter of the deck's source and node names, the letter
/// of its transient source, the DC volts and the AC magnitude.
const CMOMI: Model = Model {
    name: "cap_cmomi",
    ports: &[
        ("p", "p", 0.0, 1.0),
        ("m", "m", 0.0, 0.0),
        ("s", "s", 100.0, 0.25),
    ],
    instances: &[
        cmomi(5e-6, 5e-6, 1, 5, 2, 1.0),
        cmomi(10e-6, 60e-6, 2, 5, 1, 2.0),
        cmomi(30e-6, 30e-6, 3, 5, 0, 1.0),
        cmomi(8e-6, 20e-6, 4, 5, 2, 4.0),
        cmomi(20e-6, 10e-6, 1, 3, 1, 3.0),
        cmomi(3e-6, 40e-6, 1, 4, 0, 1.0),
    ],
    block: cmomi_block,
};

const CMOMF: Model = Model {
    name: "cap_cmomf",
    ports: &[("p", "p", 100.0, 1.0), ("m", "m", -30.0, 0.0)],
    instances: &[
        cmomf(5e-6, 5e-6, 1, 5, 1.0),
        cmomf(12e-6, 30e-6, 2, 4, 3.0),
        cmomf(40e-6, 8e-6, 1, 1, 2.0),
    ],
    block: cmomf_block,
};

fn overrides(g: &Geometry) -> Vec<(&'static str, Argument)> {
    let mut overrides = vec![
        ("w", Argument::from(g.w)),
        ("l", Argument::from(g.l)),
        ("mmin", Argument::from(g.mmin)),
        ("mmax", Argument::from(g.mmax)),
        ("$mfactor", Argument::from(g.m)),
    ];
    if let Some(feed) = g.feed {
        overrides.push(("feed", Argument::from(feed)));
    }
    overrides
}

fn cmomi_block(geometries: &[Geometry]) -> Box<dyn Block> {
    let instances: Vec<_> = geometries
        .iter()
        .map(|g| CapCmomiInstance::bind(KELVIN, &overrides(g)).unwrap())
        .collect();
    Box::new(CapCmomi::from_instances(&instances).unwrap())
}

fn cmomf_block(geometries: &[Geometry]) -> Box<dyn Block> {
    let instances: Vec<_> = geometries
        .iter()
        .map(|g| CapCmomfInstance::bind(KELVIN, &overrides(g)).unwrap())
        .collect();
    Box::new(CapCmomf::from_instances(&instances).unwrap())
}

fn repo_file(relative: &str) -> String {
    let path = PathBuf::from(env!("CAPSAICIN_MOM_REPO")).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The oracle's numbers, by vector and index.
fn expected(model: &Model) -> HashMap<(String, usize), f64> {
    parse_expected(&repo_file(&format!(
        "tools/oracle/expected/{}.txt",
        model.name
    )))
}

/// The numbers of an expected file's text. A nonfinite one is refused.
fn parse_expected(text: &str) -> HashMap<(String, usize), f64> {
    text.lines()
        .filter(|line| line.contains('\t'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let number: f64 = fields[2].parse().unwrap();
            assert!(number.is_finite(), "nonfinite sample: {line}");
            ((fields[0].to_owned(), fields[1].parse().unwrap()), number)
        })
        .collect()
}

fn value(expected: &HashMap<(String, usize), f64>, vector: &str, index: usize) -> f64 {
    *expected
        .get(&(vector.to_owned(), index))
        .unwrap_or_else(|| panic!("no {vector}[{index}] in the expected file"))
}

/// The larger of `worst` and `error`. A NaN compares false with everything,
/// so a nonfinite error is refused rather than dropped from the maximum.
fn larger(worst: f64, error: f64) -> f64 {
    assert!(error.is_finite(), "nonfinite error: {error}");
    worst.max(error)
}

/// The circuit nodes of one instance's terminals: the ports as given, then a
/// node of its own for each internal node and flow.
fn nodes(block: &dyn Block, instance: &str, ports: &[String]) -> Vec<String> {
    let mut nodes = ports.to_vec();
    assert_eq!(block.ports(), ports.len());
    assert!(block.shorts(0).is_empty());
    nodes.extend((ports.len()..block.terminals()).map(|t| format!("{instance}.{t}")));
    nodes
}

/// The DC and AC half of the deck.
fn small_signal_circuit(model: &Model, block: &dyn Block) -> Assembly {
    let mut circuit = Circuit::new();
    for (k, _) in model.instances.iter().enumerate() {
        let k = k + 1;
        let mut ports = Vec::new();
        for &(letter, _, dc, ac) in model.ports {
            let node = format!("{letter}{k}");
            circuit.voltage_source_ac(format!("v{node}"), &node, "0", dc, Ac::new(ac, 0.0));
            ports.push(node);
        }
        let name = format!("N{k}");
        let nodes = nodes(block, &name, &ports);
        circuit.nonlinear(name, nodes);
    }
    circuit.assemble().unwrap()
}

/// The transient half of the deck.
fn transient_circuit(model: &Model, block: &dyn Block) -> Assembly {
    let mut circuit = Circuit::new();
    circuit.voltage_source("vt", "t", "0", 0.0);
    for (k, _) in model.instances.iter().enumerate() {
        let k = k + 1;
        let mut ports = Vec::new();
        for &(letter, _, _, _) in model.ports {
            let node = format!("t{letter}{k}");
            let from = if letter == "p" {
                circuit.resistor(format!("rt{k}"), "t", format!("a{k}"), RESISTANCE);
                format!("a{k}")
            } else {
                node.clone()
            };
            // `vtpK a tpK` drives PLUS; `vtmK tmK 0` and `vtsK tsK 0` ground
            // the other ports.
            let to = if letter == "p" { &node } else { "0" };
            circuit.voltage_source(format!("vt{letter}{k}"), from, to, 0.0);
            ports.push(node);
        }
        let name = format!("NT{k}");
        let nodes = nodes(block, &name, &ports);
        circuit.nonlinear(name, nodes);
    }
    circuit.assemble().unwrap()
}

fn options() -> Options {
    Options {
        reltol: 1e-12,
        vntol: 1e-12,
        abstol: 1e-20,
        gmin: 0.0,
        ..Options::default()
    }
}

/// The assembly's indices of the instances `{prefix}1..`, in order.
fn placed(assembly: &Assembly, model: &Model, prefix: &str) -> Vec<usize> {
    (1..=model.instances.len())
        .map(|k| assembly.nonlinear.find(&format!("{prefix}{k}")).unwrap())
        .collect()
}

/// The DC currents and the AC currents of the deck with `block` in it: the
/// largest difference of each from the oracle, DC as a share of its tolerance
/// and AC relative to the expected current.
fn small_signal(model: &Model, block: &dyn Block) -> (f64, Vec<f64>) {
    let expected = expected(model);
    let assembly = small_signal_circuit(model, block);
    let mut op = OperatingPoint::new(&assembly, &options());
    op.block(block, &placed(&assembly, model, "N")).unwrap();
    op.solve().unwrap();
    let elements: Vec<String> = (1..=model.instances.len())
        .flat_map(|k| {
            model
                .ports
                .iter()
                .map(move |port| format!("v{}{k}", port.0))
        })
        .collect();
    let mut dc = 0.0_f64;
    for element in &elements {
        let got = op.branch_current(element).unwrap();
        let want = value(&expected, &format!("dc:i({element})"), 0);
        dc = larger(dc, (got - want).abs() / (DC_RELTOL * want.abs() + DC_ABSTOL));
    }
    let mut analysis = AcAnalysis::around(&op).unwrap();
    let result = analysis.sweep(&FREQUENCIES).unwrap();
    let ac = (0..FREQUENCIES.len())
        .map(|point| {
            elements
                .iter()
                .map(|element| {
                    let got: Complex = result.signal(&format!("i({element})")).unwrap()[point];
                    let re = value(&expected, &format!("ac:i({element}).re"), point);
                    let im = value(&expected, &format!("ac:i({element}).im"), point);
                    (got.re - re).hypot(got.im - im) / re.hypot(im)
                })
                .fold(0.0, larger)
        })
        .collect();
    (dc, ac)
}

/// A block evaluated at `gmin = 0`, whatever the analysis passes.
struct NoGmin(Box<dyn Block>);

impl Block for NoGmin {
    fn terminals(&self) -> usize {
        self.0.terminals()
    }
    fn ports(&self) -> usize {
        self.0.ports()
    }
    fn flows(&self) -> usize {
        self.0.flows()
    }
    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        self.0.evaluate(v, 0.0, out);
    }
    fn has_charge(&self) -> bool {
        self.0.has_charge()
    }
    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        self.0.evaluate_charge(v, out);
    }
}

/// The largest difference of the transient from the oracle, as a share of the
/// largest magnitude of each vector.
fn transient(model: &Model) -> f64 {
    let expected = expected(model);
    let block = NoGmin((model.block)(model.instances));
    let assembly = transient_circuit(model, &block);
    let mut tran = Tran::new(TSTEP, TSTOP);
    tran.tmax = Some(TMAX);
    tran.method = Method::Trapezoidal;
    let placed = placed(&assembly, model, "NT");
    let result = TransientAnalysis::with_blocks(
        &assembly,
        tran,
        &Sources::new([("vt", Waveform::pwl(RAMP.to_vec()).unwrap())]),
        &InitialConditions::default(),
        &[(&block, placed.as_slice())],
    )
    .unwrap()
    .run()
    .unwrap();
    let times = result.times();
    let points = (TSTOP / TSTEP).round() as usize + 1;
    let mut worst = 0.0_f64;
    let mut at = String::new();
    for k in 1..=model.instances.len() {
        let mut vectors: Vec<(String, String)> = model
            .ports
            .iter()
            .map(|port| {
                let name = format!("i(vt{}{k})", port.1);
                (name.clone(), name)
            })
            .collect();
        vectors.push((format!("v(tp{k})"), format!("v(tp{k})")));
        for (here, there) in vectors {
            let signal = result.signal(&here).unwrap();
            let want: Vec<f64> = (0..points)
                .map(|point| value(&expected, &format!("tran:{there}"), point))
                .collect();
            let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
            assert!(scale > 0.0, "{there} is zero throughout");
            for (point, want) in want.iter().enumerate() {
                let time = point as f64 * TSTEP;
                let after = times
                    .partition_point(|&t| t < time)
                    .clamp(1, times.len() - 1);
                let (t0, t1) = (times[after - 1], times[after]);
                let along = (time - t0) / (t1 - t0);
                let got = signal[after - 1] + along * (signal[after] - signal[after - 1]);
                let share = (got - want).abs() / scale;
                assert!(share.is_finite(), "nonfinite error in {there} at {time:e} s");
                if share > worst {
                    worst = share;
                    at = format!("{there} at {time:e} s, peak {scale:e}");
                }
            }
        }
    }
    println!("{}: largest transient difference in {at}", model.name);
    worst
}

fn check_small_signal(model: &Model) {
    let block = (model.block)(model.instances);
    let (dc, ac) = small_signal(model, &*block);
    println!("{}: DC largest share of the tolerance {dc:e}", model.name);
    println!(
        "{}: AC largest relative difference by frequency {ac:?}",
        model.name
    );
    assert!(dc <= 1.0, "DC: {dc:e} of the tolerance");
    assert!(ac.iter().all(|&d| d <= AC_RELTOL), "AC: {ac:?}");
}

fn check_transient(model: &Model) {
    let worst = transient(model);
    println!(
        "{}: transient largest difference {worst:e} of the peak",
        model.name
    );
    assert!(worst <= TRAN_RELTOL, "{worst:e}");
}

#[test]
fn cmomi_dc_and_ac_meet_the_oracle() {
    check_small_signal(&CMOMI);
}

#[test]
fn cmomf_dc_and_ac_meet_the_oracle() {
    check_small_signal(&CMOMF);
}

#[test]
fn cmomi_transient_meets_the_oracle() {
    check_transient(&CMOMI);
}

#[test]
fn cmomf_transient_meets_the_oracle() {
    check_transient(&CMOMF);
}

/// A block with the charges of its flow equations, the inductances, removed.
struct NoInductance(Box<dyn Block>);

impl Block for NoInductance {
    fn terminals(&self) -> usize {
        self.0.terminals()
    }
    fn ports(&self) -> usize {
        self.0.ports()
    }
    fn flows(&self) -> usize {
        self.0.flows()
    }
    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut Linearized) {
        self.0.evaluate(v, gmin, out);
    }
    fn has_charge(&self) -> bool {
        true
    }
    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        self.0.evaluate_charge(v, out);
        for row in self.terminals() - self.flows()..self.terminals() {
            for lane in 0..out.lanes() {
                out.set_charge(row, lane, 0.0);
                for column in 0..self.terminals() {
                    out.set_capacitance(row, column, lane, 0.0);
                }
            }
        }
    }
}

/// The AC points reach far enough for the series inductance to show: without
/// it the response leaves the oracle's by more than the tolerance.
#[test]
fn without_its_inductance_cmomi_misses_the_oracle() {
    let block = NoInductance((CMOMI.block)(CMOMI.instances));
    assert_eq!(block.flows(), 2);
    let (dc, ac) = small_signal(&CMOMI, &block);
    println!("cap_cmomi without inductance: AC differences by frequency {ac:?}");
    assert!(dc <= 1.0, "the inductance has no part in DC: {dc:e}");
    assert!(ac[FREQUENCIES.len() - 1] > AC_RELTOL, "{ac:?}");
}

#[test]
#[should_panic(expected = "nonfinite sample")]
fn a_nonfinite_oracle_sample_is_refused() {
    parse_expected("dc:i(vp1)\t0\tNaN");
}

#[test]
#[should_panic(expected = "nonfinite error")]
fn a_nonfinite_error_is_not_dropped_from_the_maximum() {
    [1.0, f64::NAN].into_iter().fold(0.0, larger);
}

#[test]
fn the_decks_state_the_instances_built_here() {
    for model in [&CMOMI, &CMOMF] {
        let text = repo_file(&format!("tools/oracle/decks/{}.sp.in", model.name));
        let holds = |line: String| {
            assert!(
                text.lines().any(|l| l == line),
                "{}: the deck no longer holds the line {line:?}",
                model.name
            );
        };
        for (k, g) in model.instances.iter().enumerate() {
            let k = k + 1;
            let feed = g.feed.map(|f| format!(" feed={f}")).unwrap_or_default();
            // Micrometres as the deck writes them.
            let card = format!(
                "{}_mod w={}u l={}u mmin={} mmax={}{feed} m={}",
                model.name,
                (g.w * 1e6).round(),
                (g.l * 1e6).round(),
                g.mmin,
                g.mmax,
                g.m
            );
            let port = |prefix: &str| {
                model
                    .ports
                    .iter()
                    .map(|p| format!("{prefix}{}{k}", p.0))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            holds(format!("N{k} {} {card}", port("")));
            holds(format!("NT{k} {} {card}", port("t")));
            holds(format!("rt{k} t a{k} 1k"));
            for &(letter, _, dc, ac) in model.ports {
                let ac = if ac == 0.0 {
                    String::new()
                } else {
                    format!(" ac {ac}")
                };
                holds(format!("v{letter}{k} {letter}{k} 0 dc {dc}{ac}"));
            }
        }
        holds("vt t 0 pwl(0 0 20p 0 120p 1 300p 1 400p 0)".to_owned());
        holds("tran 10p 600p 0 0.1p".to_owned());
    }
}

/// Voltages and flows at which the blocks are held to themselves, in the
/// `[terminal][lane]` layout: fixed, unequal values of either sign, a flow in
/// milliamperes.
fn points(block: &dyn Block, lanes: usize) -> Vec<f64> {
    (0..block.terminals())
        .flat_map(|terminal| {
            let flow = terminal >= block.terminals() - block.flows();
            (0..lanes).map(move |lane| {
                let x = ((terminal * 7 + lane * 3 + 1) as f64).sin();
                if flow {
                    1e-3 * x
                } else {
                    x
                }
            })
        })
        .collect()
}

fn at(block: &dyn Block, v: &[f64], lanes: usize) -> (Linearized, Charges) {
    let mut out = Linearized::new(block.terminals(), lanes);
    block.evaluate(v, 0.0, &mut out);
    let mut charges = Charges::new(block.terminals(), lanes);
    block.evaluate_charge(v, &mut charges);
    for lane in 0..lanes {
        assert!(
            out.is_finite(lane) && charges.is_finite(lane),
            "lane {lane}"
        );
    }
    (out, charges)
}

#[test]
fn derivatives_are_central_differences() {
    for model in [&CMOMI, &CMOMF] {
        let block = (model.block)(model.instances);
        let (terminals, lanes) = (block.terminals(), model.instances.len());
        let v = points(&*block, lanes);
        let (out, charges) = at(&*block, &v, lanes);
        let moved = |j: usize, lane: usize, step: f64| {
            let mut v = v.clone();
            v[j * lanes + lane] += step;
            at(&*block, &v, lanes)
        };
        let mut worst = [0.0_f64; 2];
        for lane in 0..lanes {
            for j in 0..terminals {
                let plus = moved(j, lane, DIFFERENCE_STEP);
                let minus = moved(j, lane, -DIFFERENCE_STEP);
                for i in 0..terminals {
                    // Each equation has its own unit and size.
                    let scale = [
                        (0..terminals)
                            .map(|k| out.conductance(i, k, lane).abs())
                            .fold(0.0, f64::max),
                        (0..terminals)
                            .map(|k| charges.capacitance(i, k, lane).abs())
                            .fold(0.0, f64::max),
                    ];
                    let cases = [
                        (
                            plus.0.current(i, lane) - minus.0.current(i, lane),
                            out.conductance(i, j, lane),
                        ),
                        (
                            plus.1.charge(i, lane) - minus.1.charge(i, lane),
                            charges.capacitance(i, j, lane),
                        ),
                    ];
                    for (kind, (change, written)) in cases.into_iter().enumerate() {
                        let off = (change / (2.0 * DIFFERENCE_STEP) - written).abs();
                        if off == 0.0 {
                            continue;
                        }
                        let share = off / scale[kind];
                        assert!(
                            share <= DIFFERENCE_RELTOL,
                            "{} lane {lane}, d{}[{i}]/dV{j}: {share:e}",
                            model.name,
                            ["I", "Q"][kind]
                        );
                        worst[kind] = worst[kind].max(share);
                    }
                }
            }
        }
        println!(
            "{}: central differences, largest dI/dV {:e} and dQ/dV {:e}",
            model.name, worst[0], worst[1]
        );
    }
}

#[test]
fn currents_and_charges_sum_to_zero_over_the_nodes() {
    for model in [&CMOMI, &CMOMF] {
        let block = (model.block)(model.instances);
        let lanes = model.instances.len();
        let nodes = block.terminals() - block.flows();
        let (out, charges) = at(&*block, &points(&*block, lanes), lanes);
        let mut worst = [0.0_f64; 2];
        for lane in 0..lanes {
            let sides: [Vec<f64>; 2] = [
                (0..nodes).map(|t| out.current(t, lane)).collect(),
                (0..nodes).map(|t| charges.charge(t, lane)).collect(),
            ];
            for (kind, values) in sides.iter().enumerate() {
                let magnitude: f64 = values.iter().map(|x| x.abs()).sum();
                assert!(magnitude > 0.0);
                let share = values.iter().sum::<f64>().abs() / magnitude;
                assert!(share <= SUM_RELTOL, "{} lane {lane}: {share:e}", model.name);
                worst[kind] = worst[kind].max(share);
            }
        }
        println!(
            "{}: currents and charges sum to {:e} and {:e} of their magnitudes",
            model.name, worst[0], worst[1]
        );
    }
}

#[test]
fn a_lane_equals_its_instance_alone_to_the_bit() {
    for model in [&CMOMI, &CMOMF] {
        let block = (model.block)(model.instances);
        let (terminals, lanes) = (block.terminals(), model.instances.len());
        let v = points(&*block, lanes);
        let (out, charges) = at(&*block, &v, lanes);
        for lane in 0..lanes {
            let single = (model.block)(&model.instances[lane..=lane]);
            let v: Vec<f64> = (0..terminals).map(|t| v[t * lanes + lane]).collect();
            let (one, charge) = at(&*single, &v, 1);
            for i in 0..terminals {
                let same = |a: f64, b: f64, what: &str| {
                    assert_eq!(
                        a.to_bits(),
                        b.to_bits(),
                        "{} {what} {i}, lane {lane}",
                        model.name
                    );
                };
                same(out.current(i, lane), one.current(i, 0), "current");
                same(charges.charge(i, lane), charge.charge(i, 0), "charge");
                for j in 0..terminals {
                    same(out.conductance(i, j, lane), one.conductance(i, j, 0), "G");
                    same(
                        charges.capacitance(i, j, lane),
                        charge.capacitance(i, j, 0),
                        "C",
                    );
                }
            }
        }
    }
}
