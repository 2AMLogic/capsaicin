//! Hand-solved nonlinear circuits.
//!
//! Every operating point here was worked out by hand before the code ran:
//! a cubic by Cardano's formula, a square law by the quadratic formula, a
//! diode by bisection on its single scalar equation, a latch by symmetry.
//! The device blocks are in `tests/common`, and each is small enough to
//! write its current and conductances down. Nothing in this file is
//! derived from the implementation.

use capsaicin::mna::{Assembly, Circuit, Matrix};
use capsaicin::newton::limiting::thermal_voltage;
use capsaicin::newton::{
    Block, LinearSolver, OperatingPoint, Options, Path, Reason, SetupError, SolveError,
};

mod common;
use common::{
    fet_bound, Diode, InverterHalf, Polynomial, SquareLawFet, SquareLawFetWithBulk, KELVIN,
};

/// Tolerances tight enough that the accepted iterate is at the root to
/// round-off, so a voltage can be compared with its closed form. The
/// current tolerance keeps a floor: a branch current that is the small
/// difference of large ones carries their round-off.
fn exact() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-15,
        vntol: 1e-15,
        ..Options::default()
    }
}

/// The real root of `v^3 + p v + q = 0` when it is the only real one.
fn cubic_root(p: f64, q: f64) -> f64 {
    let discriminant = (q / 2.0).powi(2) + (p / 3.0).powi(3);
    (-q / 2.0 + discriminant.sqrt()).cbrt() + (-q / 2.0 - discriminant.sqrt()).cbrt()
}

/// The anode voltage of the oracle's diode in series with `ohms` from
/// `supply`, found by bisection on its one equation.
fn diode_voltage(saturation: f64, emission: f64, supply: f64, ohms: f64) -> f64 {
    let vt = emission * thermal_voltage(KELVIN);
    let current = |v: f64| saturation * (v / vt).exp() - saturation + 1e-12 * v;
    let (mut low, mut high) = (-1.0, supply);
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if current(middle) > (supply - middle) / ohms {
            high = middle;
        } else {
            low = middle;
        }
    }
    (low + high) / 2.0
}

fn place<'a, S: LinearSolver>(
    op: &mut OperatingPoint<'a, S>,
    assembly: &Assembly,
    name: &str,
    block: &'a dyn Block,
) {
    let instance = assembly.nonlinear.find(name).expect("the instance exists");
    op.block(block, &[instance]).unwrap();
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: got {actual:e}, want {expected:e}"
    );
}

fn diode(saturation: f64, emission: f64, limiting: bool) -> Diode {
    Diode::new(vec![saturation], vec![emission], KELVIN, limiting)
}

/// Two identical junctions in series as one block with the terminals
/// `a`, `b`, `0`; `reversed` lists the limiter on `(b, 0)` first.
struct SeriesJunctions {
    limiters: Vec<capsaicin::newton::Limiter>,
    vt: f64,
    /// Every `(v_ab, v_b0)` the block was evaluated at.
    evaluated: std::cell::RefCell<Vec<(f64, f64)>>,
}

impl SeriesJunctions {
    fn new(reversed: bool) -> Self {
        let vt = thermal_voltage(KELVIN);
        let vcrit = capsaicin::newton::limiting::critical_voltage(vt, 1e-14);
        let upper = capsaicin::newton::Limiter::junction(0, 1, vec![vt], vec![vcrit]);
        let lower = capsaicin::newton::Limiter::junction(1, 2, vec![vt], vec![vcrit]);
        Self {
            limiters: if reversed {
                vec![lower, upper]
            } else {
                vec![upper, lower]
            },
            vt,
            evaluated: Default::default(),
        }
    }
}

impl Block for SeriesJunctions {
    fn terminals(&self) -> usize {
        3
    }

    fn limiters(&self) -> &[capsaicin::newton::Limiter] {
        &self.limiters
    }

    fn evaluate(&self, v: &[f64], gmin: f64, out: &mut capsaicin::newton::Linearized) {
        let (v1, v2) = (v[0] - v[1], v[1] - v[2]);
        self.evaluated.borrow_mut().push((v1, v2));
        let junction = |v: f64| {
            let exponent = (v / self.vt).exp();
            (
                1e-14 * (exponent - 1.0) + gmin * v,
                1e-14 * exponent / self.vt + gmin,
            )
        };
        let ((i1, g1), (i2, g2)) = (junction(v1), junction(v2));
        out.set_current(0, 0, i1);
        out.set_current(1, 0, i2 - i1);
        out.set_current(2, 0, -i2);
        for (row, col, g) in [
            (0, 0, g1),
            (0, 1, -g1),
            (1, 0, -g1),
            (1, 1, g1 + g2),
            (1, 2, -g2),
            (2, 1, -g2),
            (2, 2, g2),
        ] {
            out.set_conductance(row, col, 0, g);
        }
    }
}

fn series_junction_circuit() -> Assembly {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 48.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d", ["a", "b", "0"]);
    circuit.assemble().unwrap()
}

#[test]
fn limiters_honor_their_limits_together_or_are_refused() {
    let assembly = series_junction_circuit();

    // The limiter on (b, 0) rewrites b, which the limiter on (a, b) has
    // already used: refused at registration.
    let block = SeriesJunctions::new(false);
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    let error = op.block(&block, &[0]).unwrap_err();
    assert_eq!(
        error,
        SetupError::LimiterOrder {
            limiter: 1,
            earlier: 0
        }
    );
    assert!(!error.to_string().is_empty());

    // Listed the other way round, no evaluation sees a junction past its
    // limit, and the operating point is the oracle's (ngspice-47:
    // v(a) = 1.5088433, v(b) = 0.7544216).
    let block = SeriesJunctions::new(true);
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&block, &[0]).unwrap();
    let converged = op.solve().unwrap();
    assert_eq!(converged.path, Path::Direct);
    for (v1, v2) in block.evaluated.borrow().iter() {
        assert!(*v1 < 1.0 && *v2 < 1.0, "evaluated at ({v1}, {v2})");
    }
    near(op.node_voltage("a").unwrap(), 1.5088433, 1e-5, "v(a)");
    near(op.node_voltage("b").unwrap(), 0.7544216, 1e-5, "v(b)");
}

#[test]
fn an_initial_guess_is_where_the_first_iteration_starts() {
    // v^3 = 1 A at node a has the root v = 1; started on it the iteration
    // has nothing to do, instead of starting from zero where the tangent
    // is flat.
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "a", 1.0)
        .nonlinear("b1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(0.0, 1.0);
    let mut op = OperatingPoint::new(&assembly, &exact())
        .with_initial_guess(vec![1.0])
        .unwrap();
    op.block(&block, &[0]).unwrap();
    assert_eq!(op.solution(), [1.0]);
    op.iterate(1e-12, 1.0).unwrap();
    near(op.node_voltage("a").unwrap(), 1.0, 1e-9, "v(a)");
}

#[test]
fn a_cubic_resistor_matches_its_closed_form() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(1e-3, 1e-4);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "n1", &block);
    let converged = op.solve().unwrap();

    // (5 - v) / 1k = 1e-3 v + 1e-4 v^3 is v^3 + 20 v - 50 = 0.
    let root = cubic_root(20.0, -50.0);
    assert_eq!(converged.path, Path::Direct);
    near(op.node_voltage("a").unwrap(), root, 1e-12, "v(a)");
    near(
        op.branch_current("v1").unwrap(),
        -(5.0 - root) / 1e3,
        1e-15,
        "i(v1)",
    );
    assert_eq!(op.node_voltage("in"), Some(5.0));
    assert_eq!(op.node_voltage("0"), Some(0.0));
    assert_eq!(op.node_voltage("nowhere"), None);
    assert_eq!(op.branch_current("r1"), None);
}

#[test]
fn a_diode_with_a_series_resistor_matches_an_independent_bisection() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = diode(1e-14, 1.0, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &block);
    let converged = op.solve().unwrap();

    let root = diode_voltage(1e-14, 1.0, 5.0, 1e3);
    assert_eq!(converged.path, Path::Direct);
    near(op.node_voltage("a").unwrap(), root, 1e-12, "v(a)");
    near(
        op.branch_current("v1").unwrap(),
        -(5.0 - root) / 1e3,
        1e-15,
        "i(v1)",
    );
    // About 0.693 V and 4.3 mA, by any estimate of a silicon junction.
    assert!((op.node_voltage("a").unwrap() - 0.693).abs() < 0.01);
    assert!((-op.branch_current("v1").unwrap() - 4.3e-3).abs() < 1e-4);
}

#[test]
fn several_diodes_of_one_block_are_solved_together() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "in", "b", 2.2e3)
        .resistor("r3", "in", "c", 47.0)
        .nonlinear("d1", ["a", "0"])
        .nonlinear("d2", ["b", "0"])
        .nonlinear("d3", ["c", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Diode::new(vec![1e-14, 1e-15, 1e-13], vec![1.0, 1.2, 1.0], KELVIN, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    let instances: Vec<usize> = ["d1", "d2", "d3"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();

    for (node, saturation, emission, ohms) in [
        ("a", 1e-14, 1.0, 1e3),
        ("b", 1e-15, 1.2, 2.2e3),
        ("c", 1e-13, 1.0, 47.0),
    ] {
        let root = diode_voltage(saturation, emission, 5.0, ohms);
        near(op.node_voltage(node).unwrap(), root, 1e-12, node);
    }
    // Three lanes per evaluation.
    assert_eq!(block.evaluated.borrow().len() % 3, 0);
}

#[test]
fn two_diodes_in_series_share_a_node() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d1", ["a", "b"])
        .nonlinear("d2", ["b", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Diode::new(vec![1e-14, 1e-14], vec![1.0, 1.0], KELVIN, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    let instances: Vec<usize> = ["d1", "d2"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    op.block(&block, &instances).unwrap();
    op.solve().unwrap();

    // Equal junctions in series drop equal voltages: 2 v_d(v) = (5 - 2v) / 1k.
    let vt = thermal_voltage(KELVIN);
    let current = |v: f64| 1e-14 * (v / vt).exp() - 1e-14 + 1e-12 * v;
    let (mut low, mut high) = (0.0, 2.5);
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if current(middle) > (5.0 - 2.0 * middle) / 1e3 {
            high = middle;
        } else {
            low = middle;
        }
    }
    let junction = (low + high) / 2.0;
    near(op.node_voltage("b").unwrap(), junction, 1e-12, "v(b)");
    near(op.node_voltage("a").unwrap(), 2.0 * junction, 1e-12, "v(a)");
}

#[test]
fn a_diode_needs_junction_limiting() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();

    // Unlimited: the first linearisation sees a 1.4e-12 S diode and puts
    // the node at the supply voltage; from there the iteration walks down
    // by less than a thermal voltage per step.
    let unlimited = diode(1e-14, 1.0, false);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &unlimited);
    assert_eq!(op.iterate(1e-12, 1.0).unwrap_err(), Reason::IterationLimit);
    // The first evaluation is at the initial guess; the second at the
    // supply voltage.
    assert_eq!(*unlimited.evaluated.borrow().first().unwrap(), 0.0);
    assert!(*unlimited.evaluated.borrow().get(1).unwrap() >= 4.9);
    // gmin stepping is a way round it too: at 1e-2 S the first step lands
    // below the critical voltage.
    assert_eq!(op.solve().unwrap().path, Path::GminStepping);

    // Limited: the direct iteration converges, and soon.
    let limited = diode(1e-14, 1.0, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &limited);
    let converged = op.solve().unwrap();
    assert_eq!(converged.path, Path::Direct);
    let root = diode_voltage(1e-14, 1.0, 5.0, 1e3);
    near(op.node_voltage("a").unwrap(), root, 1e-12, "v(a)");
    // Every expansion point stayed near the root, and the iteration was
    // short.
    let evaluated = limited.evaluated.borrow();
    assert!(evaluated.iter().all(|v| *v < 0.8), "{evaluated:?}");
    assert!(evaluated.len() <= 30, "{} evaluations", evaluated.len());
}

#[test]
fn a_hard_driven_diode_overflows_without_limiting() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 30.0)
        .resistor("r1", "in", "a", 10.0)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();

    let unlimited = diode(1e-14, 1.0, false);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &unlimited);
    assert_eq!(
        op.iterate(1e-12, 1.0).unwrap_err(),
        Reason::NonFinite { instance: Some(0) }
    );
    // Ramping the source keeps every step near the solution before, so
    // even the unlimited device converges along that path.
    assert_eq!(op.solve().unwrap().path, Path::SourceStepping);

    let limited = diode(1e-14, 1.0, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &limited);
    assert_eq!(op.solve().unwrap().path, Path::Direct);
    let root = diode_voltage(1e-14, 1.0, 30.0, 10.0);
    near(op.node_voltage("a").unwrap(), root, 1e-12, "v(a)");
}

/// A square-law FET of 1e-3 A/V^2 and 1 V threshold, drain at `out`
/// through 1 kOhm to 5 V, gate at `gate` volts.
fn fet_circuit(gate: f64) -> (Assembly, SquareLawFet) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "dd", "0", 5.0)
        .resistor("r1", "dd", "out", 1e3)
        .voltage_source("v2", "gate", "0", gate)
        .nonlinear("m1", ["out", "gate", "0"]);
    (
        circuit.assemble().unwrap(),
        SquareLawFet::new(vec![1e-3], vec![1.0], true),
    )
}

#[test]
fn a_square_law_fet_in_saturation_matches_the_quadratic_formula() {
    let (assembly, block) = fet_circuit(3.0);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &block);
    op.solve().unwrap();

    // Overdrive 2 V: I_d = 1e-3 * 2^2 / 2 = 2 mA, and v_ds = 5 - 2 = 3 V
    // is above the overdrive, so the device is in saturation.
    near(op.node_voltage("out").unwrap(), 3.0, 1e-12, "v(out)");
    near(op.branch_current("v1").unwrap(), -2e-3, 1e-15, "i(v1)");
    assert_eq!(op.branch_current("v2"), Some(0.0));
}

#[test]
fn a_square_law_fet_in_the_linear_region_matches_the_quadratic_formula() {
    let (assembly, block) = fet_circuit(4.5);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &block);
    op.solve().unwrap();

    // Overdrive 3.5 V. Were the device saturated, v_ds would be -1.125 V,
    // so it is in the linear region: (5 - v) / 1k = 1e-3 (3.5 v - v^2 / 2),
    // that is v^2 - 9 v + 10 = 0, whose root below 5 V is (9 - sqrt(41)) / 2.
    let root = (9.0 - 41f64.sqrt()) / 2.0;
    assert!(root < 3.5, "in the linear region");
    near(op.node_voltage("out").unwrap(), root, 1e-12, "v(out)");
}

#[test]
fn fet_limiting_bounds_the_expansion_point() {
    // With limiting, consecutive expansion points never move further than
    // the FET limiter allows.
    let (assembly, limited) = fet_circuit(4.5);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &limited);
    op.solve().unwrap();
    let evaluated = limited.evaluated.borrow();
    assert!(evaluated.len() >= 3);
    let mut clamped = 0;
    for pair in evaluated.windows(2) {
        let ((old_gs, old_ds), (new_gs, new_ds)) = (pair[0], pair[1]);
        for (old, new, reference) in [(old_gs, new_gs, 1.0), (old_ds, new_ds, 0.0)] {
            let crossing = (new >= reference) != (old >= reference);
            let bound = fet_bound(old, reference, crossing);
            assert!(
                (new - old).abs() <= bound + 1e-12,
                "{old} -> {new} exceeds the bound {bound}"
            );
            if (new - old).abs() >= bound - 1e-12 {
                clamped += 1;
            }
        }
    }
    assert!(clamped >= 1, "no step was limited: {evaluated:?}");

    drop(evaluated);

    // Without it, the first step takes the drain to the supply: a 5 V move.
    let unlimited = SquareLawFet::new(vec![1e-3], vec![1.0], false);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &unlimited);
    op.solve().unwrap();
    let evaluated = unlimited.evaluated.borrow();
    assert!(
        (evaluated[1].1 - evaluated[0].1).abs() > 2.0,
        "{evaluated:?}"
    );
    // And the operating point is the same.
    near(
        op.node_voltage("out").unwrap(),
        (9.0 - 41f64.sqrt()) / 2.0,
        1e-12,
        "v(out)",
    );
}

/// A square-law FET of 1e-3 A/V^2 and 1 V threshold with its bulk, both
/// junctions of 1e-14 A and `n` = 1: drain at `d` through 1 kOhm to 5 V,
/// gate at 3 V, source grounded, bulk at `b` through 1 kOhm to 5 V.
fn bulk_fet_circuit() -> Assembly {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "dd", "0", 5.0)
        .voltage_source("v2", "gate", "0", 3.0)
        .resistor("r1", "dd", "b", 1e3)
        .resistor("r2", "dd", "d", 1e3)
        .nonlinear("m1", ["d", "gate", "0", "b"]);
    circuit.assemble().unwrap()
}

fn bulk_fet(limiting: bool, source_first: bool) -> SquareLawFetWithBulk {
    let block = SquareLawFetWithBulk::new(
        vec![1e-3],
        vec![1.0],
        vec![1e-14],
        vec![1e-14],
        vec![1.0],
        KELVIN,
        limiting,
    );
    if source_first {
        block.source_first()
    } else {
        block
    }
}

/// The bulk and the drain of the FET-with-bulk circuit whose source
/// junction is of `saturation`, worked out from the lone diode's root.
/// The drain sits at 3 V, so the drain junction is 2.3 V reverse: its gmin
/// brings 2.3 pA into the bulk, with its `-I_s`. The source junction's
/// slope there is `i / v_t`, 167 mS, with the resistor's 1 mS: the bulk
/// rises by that current over that slope, and the drain sits 1 kOhm times
/// it below 3 V.
fn bulk_fet_point(saturation: f64, drain_saturation: f64) -> (f64, f64) {
    let lone = diode_voltage(saturation, 1.0, 5.0, 1e3);
    let from_drain = 1e-12 * (3.0 - lone) + drain_saturation;
    let slope = ((5.0 - lone) / 1e3) / thermal_voltage(KELVIN) + 1e-3;
    (lone + from_drain / slope, 3.0 - 1e3 * from_drain)
}

#[test]
fn junctions_on_one_terminal_are_limited_together() {
    let assembly = bulk_fet_circuit();
    let block = bulk_fet(true, false);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &block);
    let converged = op.solve().unwrap();
    assert_eq!(converged.path, Path::Direct);

    // The drain takes the channel's 2 mA in saturation, and the bulk its
    // junction's 4.3 mA: by any estimate of a silicon junction.
    let (b, d) = bulk_fet_point(1e-14, 1e-14);
    near(op.node_voltage("b").unwrap(), b, 1e-13, "v(b)");
    near(op.node_voltage("d").unwrap(), d, 1e-13, "v(d)");
    near(
        op.branch_current("v1").unwrap(),
        -((5.0 - b) / 1e3 + (5.0 - d) / 1e3),
        1e-15,
        "i(v1)",
    );
    assert_eq!(op.branch_current("v2"), Some(0.0));

    // From zero the channel is off: the initial guess has the gate at
    // zero too. The first linearisation proposes the supply at the drain
    // and at the bulk, and the drain-source limiter caps its first step
    // at 2 V. Each junction then asks for the bulk from its own
    // logarithmic step: the source one v_t ln(1 + 5 / v_t) = 0.136 V, the
    // drain one 2 + v_t ln(1 + 3 / v_t) = 2.13 V. The lower request is the
    // expansion point, and the drain junction is expanded 1.86 V reverse.
    let vt = thermal_voltage(KELVIN);
    let step = vt * (1.0 + 5.0 / vt).ln();
    let evaluated = block.evaluated.borrow();
    assert_eq!(evaluated[0], (0.0, 0.0, 0.0, 0.0));
    assert_eq!(evaluated[1].1, 2.0);
    near(
        evaluated[1].3,
        step,
        1e-8,
        "v_bs at the second expansion point",
    );
    near(
        evaluated[1].2,
        step - 2.0,
        1e-8,
        "v_bd at the second expansion point",
    );
    // No expansion point puts either junction far forward.
    assert!(
        evaluated.iter().all(|e| e.2 < 1.0 && e.3 < 1.0),
        "{evaluated:?}"
    );
    assert!(evaluated.len() <= 40, "{} evaluations", evaluated.len());
    drop(evaluated);

    // Listed the other way round, the two junctions are still limited
    // together: every expansion point is the same.
    let reversed = bulk_fet(true, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &reversed);
    assert_eq!(op.solve().unwrap().path, Path::Direct);
    assert_eq!(*block.evaluated.borrow(), *reversed.evaluated.borrow());
    near(op.node_voltage("b").unwrap(), b, 1e-13, "v(b)");
    near(op.node_voltage("d").unwrap(), d, 1e-13, "v(d)");
}

#[test]
fn the_bulk_junctions_need_limiting() {
    let assembly = bulk_fet_circuit();

    // Unlimited: the second expansion point is the supply, and from there
    // the direct iteration walks down by about a thermal voltage a step.
    let unlimited = bulk_fet(false, false);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "m1", &unlimited);
    assert_eq!(op.iterate(1e-12, 1.0).unwrap_err(), Reason::IterationLimit);
    let evaluated = unlimited.evaluated.borrow();
    assert_eq!(evaluated[0], (0.0, 0.0, 0.0, 0.0));
    assert!(evaluated[1].3 >= 4.9, "{evaluated:?}");
    drop(evaluated);
    // At 1e-2 S the first step lands below the critical voltage.
    assert_eq!(op.solve().unwrap().path, Path::GminStepping);
}

#[test]
fn a_block_of_fets_with_bulks_holds_a_limit_per_junction_per_instance() {
    // Two of the FETs above on one supply and gate, each with its own
    // drain resistor and bulk resistor: m1's junctions of 1e-14 A, m2's of
    // 1e-13 A to the source and 1e-15 A to the drain.
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "dd", "0", 5.0)
        .voltage_source("v2", "gate", "0", 3.0)
        .resistor("r1", "dd", "b1", 1e3)
        .resistor("r2", "dd", "d1", 1e3)
        .resistor("r3", "dd", "b2", 1e3)
        .resistor("r4", "dd", "d2", 1e3)
        .nonlinear("m1", ["d1", "gate", "0", "b1"])
        .nonlinear("m2", ["d2", "gate", "0", "b2"]);
    let assembly = circuit.assemble().unwrap();
    let block = SquareLawFetWithBulk::new(
        vec![1e-3, 1e-3],
        vec![1.0, 1.0],
        vec![1e-14, 1e-15],
        vec![1e-14, 1e-13],
        vec![1.0, 1.0],
        KELVIN,
        true,
    );
    let mut op = OperatingPoint::new(&assembly, &exact());
    let instances: Vec<usize> = ["m1", "m2"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    op.block(&block, &instances).unwrap();
    assert_eq!(op.solve().unwrap().path, Path::Direct);

    for (bulk, drain, saturation, drain_saturation) in
        [("b1", "d1", 1e-14, 1e-14), ("b2", "d2", 1e-13, 1e-15)]
    {
        let (b, d) = bulk_fet_point(saturation, drain_saturation);
        near(op.node_voltage(bulk).unwrap(), b, 1e-13, bulk);
        near(op.node_voltage(drain).unwrap(), d, 1e-13, drain);
    }
    // Two lanes per evaluation, and neither junction of either lane is
    // ever expanded far forward.
    let evaluated = block.evaluated.borrow();
    assert_eq!(evaluated.len() % 2, 0);
    assert!(
        evaluated.iter().all(|e| e.2 < 1.0 && e.3 < 1.0),
        "{evaluated:?}"
    );
}

#[test]
fn junctions_on_one_terminal_are_limited_together_only_when_listed_together() {
    use capsaicin::newton::{Limiter, Linearized};

    struct Stray {
        limiters: Vec<Limiter>,
    }

    impl Block for Stray {
        fn terminals(&self) -> usize {
            4
        }

        fn limiters(&self) -> &[Limiter] {
            &self.limiters
        }

        fn evaluate(&self, _v: &[f64], _gmin: f64, _out: &mut Linearized) {}
    }

    let vt = [0.026];
    let vcrit = [0.73];
    let fet_gs = || Limiter::fet(1, 2, vec![1.0]);
    let fet_ds = || Limiter::fet(0, 2, vec![0.0]);
    let on_drain = || Limiter::junction(3, 0, vt.to_vec(), vcrit.to_vec());
    let on_source = || Limiter::junction(3, 2, vt.to_vec(), vcrit.to_vec());
    let mut circuit = Circuit::new();
    circuit.nonlinear("n1", ["d", "g", "s", "b"]);
    let assembly = circuit.assemble().unwrap();
    let register = |limiters: Vec<Limiter>| {
        let stray = Stray { limiters };
        let mut op = OperatingPoint::new(&assembly, &Options::default());
        op.block(&stray, &[0]).map(|()| "registered")
    };

    // A FET's control voltages first, then any number of junctions on one
    // terminal: registered, whichever junction comes first.
    for limiters in [
        vec![fet_gs(), fet_ds(), on_drain(), on_source()],
        vec![fet_gs(), fet_ds(), on_source(), on_drain()],
        vec![fet_gs(), fet_ds(), on_source(), on_drain(), on_drain()],
    ] {
        assert_eq!(register(limiters), Ok("registered"));
    }
    // A limiter between the two junctions reads a bulk the second one has
    // not limited yet, or moves a terminal the first one reads.
    assert_eq!(
        register(vec![on_drain(), fet_ds(), on_source()]),
        Err(SetupError::LimiterOrder {
            limiter: 1,
            earlier: 0
        })
    );
    assert_eq!(
        register(vec![fet_gs(), on_drain(), on_source(), fet_ds()]),
        Err(SetupError::LimiterOrder {
            limiter: 3,
            earlier: 1
        })
    );
    // Listed together after a limiter that reads their terminal, the
    // junctions are refused against the first of them, by its list index.
    assert_eq!(
        register(vec![
            fet_gs(),
            Limiter::fet(3, 1, vec![1.0]),
            on_drain(),
            on_source()
        ]),
        Err(SetupError::LimiterOrder {
            limiter: 2,
            earlier: 1
        })
    );
    // Two FET voltages on one terminal are not limited together: the bound
    // is two-sided and the lower request would not satisfy both.
    assert_eq!(
        register(vec![fet_gs(), Limiter::fet(1, 0, vec![1.0])]),
        Err(SetupError::LimiterOrder {
            limiter: 1,
            earlier: 0
        })
    );
}

/// The `i = v^3 - 2 v` resistor of the Newton-cycle circuits, with gmin
/// across it.
fn cycle_block() -> Polynomial {
    Polynomial::new(-2.0, 1.0).with_gmin()
}

fn cycle_circuit() -> Assembly {
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "a", "0", 2.0)
        .nonlinear("n1", ["a", "0"]);
    circuit.assemble().unwrap()
}

#[test]
fn a_newton_cycle_is_broken_by_source_stepping() {
    let assembly = cycle_circuit();
    let block = cycle_block();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    place(&mut op, &assembly, "n1", &block);

    // From zero the tangent has slope -2, the next iterate is 1 V, whose
    // tangent sends it back to zero: a cycle of period two.
    let reason = op.iterate(1e-12, 1.0).unwrap_err();
    assert_eq!(reason, Reason::IterationLimit);

    // gmin stepping starts at 1e-2 S, where the cycle persists.
    let failure = op.gmin_stepping().unwrap_err();
    assert_eq!(failure.attempts.len(), 1);
    assert_eq!(failure.attempts[0].reason, Reason::IterationLimit);

    // Source stepping ramps the 2 A source: the branch from zero survives
    // to 0.544 of it, and beyond that the iteration lands on the other
    // branch and follows it to full scale.
    let converged = op.source_stepping().unwrap();
    assert_eq!(converged.path, Path::SourceStepping);
    let root = cubic_root(-2.0, 2.0);
    assert!(root < -1.7 && root > -1.8, "{root}");
    near(op.node_voltage("a").unwrap(), root, 1e-9, "v(a)");

    // The whole sequence, as `solve` runs it.
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    place(&mut op, &assembly, "n1", &block);
    let converged = op.solve().unwrap();
    assert_eq!(converged.path, Path::SourceStepping);
    near(op.node_voltage("a").unwrap(), root, 1e-9, "v(a)");
}

#[test]
fn source_stepping_can_be_switched_off() {
    let assembly = cycle_circuit();
    let options = Options {
        source_steps: 0,
        ..Options::default()
    };
    let block = cycle_block();
    let mut op = OperatingPoint::new(&assembly, &options);
    place(&mut op, &assembly, "n1", &block);
    let failure = match op.solve() {
        Err(SolveError::NonConvergence(failure)) => failure,
        _ => unreachable!(),
    };
    assert_eq!(failure.attempts.len(), 2);
}

/// A latch of two behavioural inverters on a 1.8 V supply: the exact
/// symmetric solution has both nodes at the inverter's centre, 0.9 V.
fn latch() -> (Assembly, InverterHalf, InverterHalf) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("vdd", "vdd", "0", 1.8)
        .nonlinear("b1", ["q", "vdd", "qb"])
        .nonlinear("b2", ["q", "0", "qb"])
        .nonlinear("b3", ["qb", "vdd", "q"])
        .nonlinear("b4", ["qb", "0", "q"]);
    let assembly = circuit.assemble().unwrap();
    let half = |pull_up| InverterHalf {
        pull_up,
        k: 1e-3,
        center: 0.9,
        width: 0.1,
    };
    (assembly, half(true), half(false))
}

fn place_latch<'a, S: LinearSolver>(
    op: &mut OperatingPoint<'a, S>,
    assembly: &Assembly,
    pull_up: &'a InverterHalf,
    pull_down: &'a InverterHalf,
) {
    let ups: Vec<usize> = ["b1", "b3"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    let downs: Vec<usize> = ["b2", "b4"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    op.block(pull_up, &ups).unwrap();
    op.block(pull_down, &downs).unwrap();
}

#[test]
fn a_latch_is_solved_by_gmin_stepping() {
    let (assembly, pull_up, pull_down) = latch();
    let mut op = OperatingPoint::new(&assembly, &exact());
    place_latch(&mut op, &assembly, &pull_up, &pull_down);

    // From zero both inverters see a low input, both outputs rise to the
    // supply, and both fall back: a cycle.
    assert_eq!(op.iterate(1e-12, 1.0).unwrap_err(), Reason::IterationLimit);

    // At 1e-2 S each node is a divider between the supply and the ground,
    // and the symmetric solution found there survives every reduction.
    let converged = op.gmin_stepping().unwrap();
    assert_eq!(converged.path, Path::GminStepping);
    assert_eq!(converged.steps, 10);
    near(op.node_voltage("q").unwrap(), 0.9, 1e-9, "v(q)");
    near(op.node_voltage("qb").unwrap(), 0.9, 1e-9, "v(qb)");
}

#[test]
fn a_latch_is_solved_by_source_stepping() {
    let (assembly, pull_up, pull_down) = latch();
    let mut op = OperatingPoint::new(&assembly, &exact());
    place_latch(&mut op, &assembly, &pull_up, &pull_down);
    let converged = op.source_stepping().unwrap();
    assert_eq!(converged.path, Path::SourceStepping);
    assert_eq!(converged.steps, 10);
    near(op.node_voltage("q").unwrap(), 0.9, 1e-9, "v(q)");
    near(op.node_voltage("qb").unwrap(), 0.9, 1e-9, "v(qb)");
}

#[test]
fn gmin_stepping_rescues_a_slow_start() {
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "a", 1e-3)
        .nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    // 1 mA into v^3: the root is 0.1 V, but from zero the tangent is
    // gmin alone, the first step is 1e9 V, and Newton on a cubic comes
    // back by a third of the voltage per iteration: about fifty.
    let options = Options {
        max_iterations: 10,
        ..Options::default()
    };
    let block = Polynomial::new(0.0, 1.0).with_gmin();
    let mut op = OperatingPoint::new(&assembly, &options);
    place(&mut op, &assembly, "n1", &block);
    assert_eq!(op.iterate(1e-12, 1.0).unwrap_err(), Reason::IterationLimit);
    let converged = op.gmin_stepping().unwrap();
    assert_eq!(converged.steps, 10);
    near(op.node_voltage("a").unwrap(), 0.1, 1e-9, "v(a)");
}

#[test]
fn a_singular_jacobian_is_reported() {
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "a", 1e-3)
        .nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let options = Options {
        gmin: 0.0,
        gmin_steps: 0,
        source_steps: 0,
        ..Options::default()
    };
    let block = Polynomial::new(0.0, 1.0).with_gmin();
    let mut op = OperatingPoint::new(&assembly, &options);
    place(&mut op, &assembly, "n1", &block);
    // v^3 has zero slope at zero and nothing else touches the node.
    assert_eq!(
        op.iterate(0.0, 1.0).unwrap_err(),
        Reason::Singular { unknown: 0 }
    );
    let failure = match op.solve() {
        Err(SolveError::NonConvergence(failure)) => failure,
        _ => unreachable!(),
    };
    assert_eq!(
        failure.attempts,
        vec![capsaicin::newton::Attempt {
            path: Path::Direct,
            reason: Reason::Singular { unknown: 0 }
        }]
    );
}

#[test]
fn an_instance_without_a_block_refuses_to_solve() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .nonlinear("n1", ["in", "0"])
        .nonlinear("d1", ["in", "0"]);
    let assembly = circuit.assemble().unwrap();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    let error = op.solve().unwrap_err();
    assert_eq!(
        error,
        SolveError::Setup(SetupError::UnplacedInstances(vec![
            "n1".to_owned(),
            "d1".to_owned()
        ]))
    );
    assert!(!format!("{error}").is_empty());
    assert_eq!(op.iterate(1e-12, 1.0), Err(Reason::UnplacedInstance(0)));
    for failure in [op.gmin_stepping(), op.source_stepping()] {
        assert_eq!(
            failure.unwrap_err().attempts[0].reason,
            Reason::UnplacedInstance(0)
        );
    }

    let block = Polynomial::new(1e-3, 0.0);
    assert_eq!(
        op.block(&block, &[0, 7]),
        Err(SetupError::UnknownInstance(7))
    );
    assert_eq!(
        op.block(&block, &[0, 0]),
        Err(SetupError::InstancePlacedTwice(0))
    );
    let fet = SquareLawFet::new(vec![1.0], vec![0.0], false);
    assert_eq!(
        op.block(&fet, &[0]),
        Err(SetupError::TerminalCount {
            instance: 0,
            block: 3
        })
    );
    assert_eq!(op.block(&block, &[5]), Err(SetupError::UnknownInstance(5)));
    let diode = diode(1e-14, 1.0, true);
    assert_eq!(
        op.block(&diode, &[0, 1]),
        Err(SetupError::LimiterLength {
            limiter: 0,
            expected: 2,
            got: 1
        })
    );
    assert!(op.block(&block, &[0]).is_ok());
    assert!(op.block(&block, &[1]).is_ok());
    assert!(op.solve().is_ok());
}

#[test]
fn the_direct_path_is_the_first_tried() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(1e-3, 1e-4);
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    place(&mut op, &assembly, "n1", &block);
    let converged = op.solve().unwrap();
    // Newton's second-order convergence. From zero the tangent of the
    // linear part gives 2.5 V; the errors then 0.036 V, 0.25 mV and
    // 12 nV. The third update is within 0.1 % of 2.06 V, so the fourth
    // iterate is the first that passes.
    assert_eq!(converged.path, Path::Direct);
    assert_eq!(converged.steps, 0);
    assert_eq!(converged.iterations, 4);
    let root = cubic_root(20.0, -50.0);
    near(op.node_voltage("a").unwrap(), root, 1e-6, "v(a)");
}

#[test]
fn an_initial_guess_selects_the_state_of_a_latch() {
    // Unknowns: 0 v(vdd), 1 v(q), 2 v(qb), 3 i(vdd). A guess near one
    // stable state settles into it: that node at the supply, the other
    // at the ground.
    for (guess, high, low) in [
        (vec![1.8, 1.7, 0.1, 0.0], "q", "qb"),
        (vec![1.8, 0.1, 1.7, 0.0], "qb", "q"),
    ] {
        let (assembly, pull_up, pull_down) = latch();
        let mut op = OperatingPoint::new(&assembly, &exact())
            .with_initial_guess(guess)
            .unwrap();
        place_latch(&mut op, &assembly, &pull_up, &pull_down);
        let converged = op.solve().unwrap();
        assert_eq!(converged.path, Path::Direct);
        assert!(
            (op.node_voltage(high).unwrap() - 1.8).abs() < 1e-5,
            "v({high}) = {:?}",
            op.node_voltage(high)
        );
        assert!(
            op.node_voltage(low).unwrap().abs() < 1e-5,
            "v({low}) = {:?}",
            op.node_voltage(low)
        );
    }

    // A guess of the wrong length is refused.
    let (assembly, _pull_up, _pull_down) = latch();
    let error = OperatingPoint::new(&assembly, &exact())
        .with_initial_guess(vec![0.0; 3])
        .unwrap_err();
    assert_eq!(
        error,
        SetupError::InitialGuess {
            expected: 4,
            got: 3
        }
    );
    assert!(!error.to_string().is_empty());
}

#[test]
fn a_solver_of_the_callers_choice_solves_once_per_iteration() {
    use std::cell::Cell;

    use capsaicin::newton::{DenseLu, Singular};

    /// Counts the systems it is given.
    struct Counting<'a> {
        solves: &'a Cell<usize>,
        fail_on: Option<usize>,
        inner: DenseLu,
    }

    impl LinearSolver for Counting<'_> {
        fn solve(
            &mut self,
            matrix: &capsaicin::mna::Matrix<f64>,
            rhs: &[f64],
            out: &mut [f64],
        ) -> Result<(), Singular> {
            self.solves.set(self.solves.get() + 1);
            if Some(self.solves.get()) == self.fail_on {
                return Err(Singular { unknown: 0 });
            }
            self.inner.solve(matrix, rhs, out)
        }
    }

    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(1e-3, 1e-4);
    let solves = Cell::new(0);
    let mut op = OperatingPoint::with_solver(
        &assembly,
        &exact(),
        Counting {
            solves: &solves,
            fail_on: None,
            inner: DenseLu::new(assembly.dimension()),
        },
    );
    place(&mut op, &assembly, "n1", &block);
    let converged = op.solve().unwrap();
    assert_eq!(converged.iterations, solves.get());
    near(
        op.node_voltage("a").unwrap(),
        cubic_root(20.0, -50.0),
        1e-12,
        "v(a)",
    );

    // Fail during a later step, after the path has a solution to retreat to.
    for path in [Path::SourceStepping, Path::GminStepping] {
        solves.set(0);
        let mut op = OperatingPoint::with_solver(
            &assembly,
            &exact(),
            Counting {
                solves: &solves,
                fail_on: Some(if path == Path::SourceStepping { 3 } else { 8 }),
                inner: DenseLu::new(assembly.dimension()),
            },
        );
        place(&mut op, &assembly, "n1", &block);
        let converged = match path {
            Path::SourceStepping => op.source_stepping(),
            Path::GminStepping => op.gmin_stepping(),
            Path::Direct => unreachable!(),
        }
        .unwrap();
        assert_eq!(converged.iterations, solves.get());
    }
}

#[test]
fn a_limiter_with_a_missing_terminal_or_wrong_parameter_count_is_refused() {
    use capsaicin::newton::{Limiter, Linearized};

    struct Stray {
        limiters: Vec<Limiter>,
    }

    impl Block for Stray {
        fn terminals(&self) -> usize {
            2
        }

        fn limiters(&self) -> &[Limiter] {
            &self.limiters
        }

        fn evaluate(&self, _v: &[f64], _gmin: f64, _out: &mut Linearized) {}
    }

    let mut circuit = Circuit::new();
    circuit.nonlinear("n1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let stray = Stray {
        limiters: vec![Limiter::fet(5, 0, vec![0.0])],
    };
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    assert_eq!(
        op.block(&stray, &[0]),
        Err(SetupError::LimiterTerminal {
            limiter: 0,
            terminal: 5
        })
    );
    for vcrit in [vec![], vec![0.7, 0.7]] {
        let got = vcrit.len();
        let malformed = Stray {
            limiters: vec![Limiter::junction(0, 1, vec![0.026], vcrit)],
        };
        let mut op = OperatingPoint::new(&assembly, &Options::default());
        assert_eq!(
            op.block(&malformed, &[0]),
            Err(SetupError::LimiterLength {
                limiter: 0,
                expected: 1,
                got
            })
        );
    }
}

#[test]
fn a_failure_names_the_paths_and_why_they_stopped() {
    let assembly = cycle_circuit();
    let block = cycle_block();
    let options = Options {
        source_steps: 0,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    place(&mut op, &assembly, "n1", &block);
    let error = op.solve().unwrap_err();
    let text = error.to_string();
    assert!(text.contains("the direct iteration"), "{text}");
    assert!(text.contains("gmin stepping"), "{text}");
    assert_eq!(
        text.matches("the iteration limit was reached").count(),
        2,
        "{text}"
    );
    assert_eq!(
        Reason::Singular { unknown: 3 }.to_string(),
        "the Jacobian is singular at unknown 3"
    );
    assert_eq!(
        Reason::NonFinite { instance: Some(1) }.to_string(),
        "the current of nonlinear instance 1 is not finite"
    );
}

#[test]
fn a_linear_circuit_solves_without_a_block() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "a", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    let converged = op.solve().unwrap();
    assert_eq!(converged.path, Path::Direct);
    assert_eq!(converged.iterations, 2);
    near(op.node_voltage("a").unwrap(), 2.5, 1e-15, "v(a)");
    near(op.branch_current("v1").unwrap(), -2.5e-3, 1e-18, "i(v1)");

    let options = Options {
        gmin_steps: 310,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    assert_eq!(op.gmin_stepping().unwrap().steps, 310);
    near(op.node_voltage("a").unwrap(), 2.5, 1e-15, "v(a)");

    let options = Options {
        gmin: 1.0,
        ..options
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    assert_eq!(
        op.gmin_stepping().unwrap_err().attempts[0].reason,
        Reason::InvalidGminSchedule
    );
}

#[test]
fn source_stepping_with_zero_steps_is_refused_not_looped() {
    // The cubic i = v^3 - 2v fed 2 A: with no raise to take, the schedule
    // must be refused instead of asking for the full scale forever.
    let mut circuit = Circuit::new();
    circuit
        .current_source("i1", "0", "a", 2.0)
        .nonlinear("b1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Polynomial::new(-2.0, 1.0);
    let options = Options {
        source_steps: 0,
        max_iterations: 20,
        ..Options::default()
    };
    let mut op = OperatingPoint::new(&assembly, &options);
    op.block(&block, &[0]).unwrap();
    assert_eq!(
        op.source_stepping().unwrap_err().attempts[0].reason,
        Reason::InvalidSourceSchedule
    );
}

#[test]
fn the_linear_elements_keep_their_dc_stamps_beside_a_block() {
    // A diode fed through a resistor and an inductor, which is a short at
    // DC, with a capacitor across it, which is open at DC; and a
    // voltage-controlled current source drawing 1e-3 v(a) out of a node
    // held up through 2 kOhm, so v(c) = 5 - 2 v(a).
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "b", 1e3)
        .inductor("l1", "b", "a", 1e-3)
        .capacitor("c1", "a", "0", 1e-6)
        .resistor("r3", "in", "c", 2e3)
        .vccs("g1", "c", "0", "a", "0", 1e-3)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = diode(1e-14, 1.0, true);
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "d1", &block);
    op.solve().unwrap();

    let a = diode_voltage(1e-14, 1.0, 5.0, 1e3);
    let through = (5.0 - a) / 1e3;
    near(op.node_voltage("a").unwrap(), a, 1e-12, "v(a)");
    near(op.node_voltage("c").unwrap(), 5.0 - 2.0 * a, 1e-12, "v(c)");
    near(op.branch_current("l1").unwrap(), through, 1e-15, "i(l1)");
    // The source supplies the diode branch and the controlled source.
    near(
        op.branch_current("v1").unwrap(),
        -(through + 1e-3 * a),
        1e-15,
        "i(v1)",
    );
    assert_eq!(op.branch_current("c1"), None);
}

/// Every linear element kind, with at least one instance on the ground
/// node. `v`, `f2` and `f3` overlap: the two current-controlled sources of
/// gains `1e16` and `-1e16` write the entry `A[x][i(v)]` that the
/// incidence of `v` writes.
fn every_linear_kind() -> Assembly {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "a", "0", 2e3)
        .capacitor("c1", "a", "0", 1e-6)
        .inductor("l1", "a", "b", 1e-3)
        .resistor("r3", "b", "0", 4e3)
        .inductor("l2", "0", "c", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .current_source("i1", "0", "c", 1e-3)
        .vcvs("e1", "e", "0", "a", "0", 3.0)
        .resistor("re", "e", "0", 1.0)
        .vccs("g1", "g", "0", "a", "0", 2e-3)
        .resistor("rg", "g", "0", 10.0)
        .ccvs("h1", "h", "0", "v1", 10.0)
        .resistor("rh", "h", "0", 5.0)
        .cccs("f1", "f", "0", "v1", 5.0)
        .resistor("rf", "f", "0", 2.0)
        .voltage_source("v", "x", "0", 3.0)
        .cccs("f2", "x", "0", "v", 1e16)
        .cccs("f3", "x", "0", "v", -1e16)
        .resistor("rx", "x", "0", 1e3);
    circuit.assemble().unwrap()
}

/// The linear stamps written kind by kind in the order the iteration
/// loads them: the passives, the controlled sources, then every
/// independent source with its value scaled.
fn loaded_kind_by_kind(assembly: &Assembly, source_scale: f64, m: &mut Matrix<f64>) {
    assembly.resistors.stamp_dc(m);
    assembly.capacitors.stamp_dc(m);
    assembly.inductors.stamp_dc(m);
    assembly.vcvss.stamp(m);
    assembly.vccss.stamp(m);
    assembly.ccvss.stamp(m);
    assembly.cccss.stamp(m);
    for (slots, &dc) in assembly
        .voltage_sources
        .slots
        .iter()
        .zip(&assembly.voltage_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
    for (slots, &dc) in assembly
        .current_sources
        .slots
        .iter()
        .zip(&assembly.current_sources.dc)
    {
        slots.stamp(source_scale * dc, m);
    }
}

#[test]
fn the_iteration_loads_the_controlled_sources_before_the_independent_ones() {
    use std::cell::RefCell;

    use capsaicin::newton::{DenseLu, Singular};

    /// The first system the iteration hands its solver: the matrix, dense,
    /// and the right-hand side it was loaded with.
    type Captured = (Vec<Vec<f64>>, Vec<f64>);

    /// A dense LU that keeps the first system the iteration hands it.
    struct Recorder<'a> {
        first: &'a RefCell<Option<Captured>>,
        inner: DenseLu,
    }

    impl LinearSolver for Recorder<'_> {
        fn solve(
            &mut self,
            matrix: &Matrix<f64>,
            rhs: &[f64],
            out: &mut [f64],
        ) -> Result<(), Singular> {
            if self.first.borrow().is_none() {
                *self.first.borrow_mut() = Some((matrix.to_dense(), matrix.rhs_values().to_vec()));
            }
            self.inner.solve(matrix, rhs, out)
        }
    }

    let assembly = every_linear_kind();
    let x = assembly.node_unknown("x").unwrap() as usize;
    let i_v = assembly.branch_unknown("v").unwrap() as usize;
    let i_v1 = assembly.branch_unknown("v1").unwrap() as usize;
    let c = assembly.node_unknown("c").unwrap() as usize;

    for scale in [0.0, 0.37, 1.0] {
        let first = RefCell::new(None);
        let mut op = OperatingPoint::with_solver(
            &assembly,
            &exact(),
            Recorder {
                first: &first,
                inner: DenseLu::new(assembly.dimension()),
            },
        );
        op.iterate(1e-12, scale).unwrap();
        let (loaded, rhs) = first.borrow().clone().expect("a solve");

        let mut expected = assembly.matrix();
        loaded_kind_by_kind(&assembly, scale, &mut expected);
        assert_eq!(loaded, expected.to_dense(), "scale {scale}");
        assert_eq!(rhs, expected.rhs_values(), "scale {scale}");

        // f2 and f3 are written before v. Their gains cancel exactly, and
        // the incidence of v is left in the entry alone, at every scale.
        assert_eq!(loaded[x][i_v], 1.0);
        assert_eq!(loaded[i_v][x], 1.0);
        // Every independent source is scaled before it is stamped.
        assert_eq!(rhs[i_v], scale * 3.0);
        assert_eq!(rhs[i_v1], scale * 5.0);
        assert_eq!(rhs[c], scale * 1e-3);

        // The gains cancel, so v feeds rx alone: v(x) = 3 scale volts and
        // i(v) = -3 scale milliamps.
        near(op.node_voltage("x").unwrap(), 3.0 * scale, 1e-12, "v(x)");
        near(
            op.branch_current("v").unwrap(),
            -3e-3 * scale,
            1e-15,
            "i(v)",
        );
    }
}
