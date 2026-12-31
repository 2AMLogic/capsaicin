//! The AC analysis against closed forms, the solver calls a sweep makes, and
//! the errors of circuits that cannot be solved.
//!
//! The circuits with nonlinear instances are solved at their operating
//! point first and swept around it; every small-signal value below was
//! worked out by hand from the operating point the analysis reports.

use capsaicin::ac::{AcAnalysis, AcError, FrequencyGrid, GridError, Spacing};
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::newton::limiting::thermal_voltage;
use capsaicin::newton::{Block, Charges, Linearized, OperatingPoint, Options, Path, SolveError};
use capsaicin::solver::left_looking::{ComplexLeftLooking, Numeric};
use capsaicin::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};
use std::cell::Cell;
use std::f64::consts::TAU;
use std::sync::Arc;

mod common;
use common::{Diode, Polynomial, KELVIN};

mod counting;
use counting::counted;

/// The series RLC of `corpus/decks/generic/rlc-resonance-ac.spice`, without
/// its 1 MOhm load, driven by a source of magnitude 2 at 30 degrees.
#[test]
fn series_rlc_below_at_and_above_resonance() {
    let (r, l, c) = (10.0, 100e-6, 100e-9);
    let source = Ac::new(2.0, 30.0);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, source)
        .resistor("r1", "in", "n1", r)
        .inductor("l1", "n1", "out", l)
        .capacitor("c1", "out", "0", c);
    let assembly = circuit.assemble().unwrap();
    let resonance = 1.0 / (TAU * f64::sqrt(l * c));
    let frequencies = [resonance / 10.0, resonance, resonance * 10.0];
    let result = AcAnalysis::new(&assembly)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    let drive = Complex::from_polar(source.magnitude, source.phase_deg.to_radians());
    for (k, &f) in frequencies.iter().enumerate() {
        let omega = TAU * f;
        let reactance = omega * l - 1.0 / (omega * c);
        let current = drive / Complex::new(r, reactance);
        let capacitor = current / Complex::new(0.0, omega * c);
        for (name, expected) in [
            ("v(out)", capacitor),
            ("i(l1)", current),
            // The current through a source runs from its `+` node to `-`.
            ("i(v1)", -current),
        ] {
            let actual = result.signal(name).unwrap()[k];
            let magnitude = actual.magnitude() / expected.magnitude() - 1.0;
            let phase = (actual / expected).im.atan2((actual / expected).re);
            assert!(
                magnitude.abs() < 1e-12 && phase.abs() < 1e-12,
                "{name} at {f} Hz: {actual:?}, expected {expected:?}"
            );
        }
    }
    // The phases themselves: at resonance the current is in phase with the
    // source, below it leads and above it lags by nearly a quarter turn.
    let current = result.signal("i(l1)").unwrap();
    let degrees = |z: Complex| z.im.atan2(z.re).to_degrees();
    assert!((degrees(current[1]) - 30.0).abs() < 1e-9);
    assert!(degrees(current[0]) > 110.0 && degrees(current[2]) < -50.0);
    assert!((current[1].magnitude() - 2.0 / r).abs() < 1e-12);
}

#[test]
fn current_source_phase() {
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "a", 0.0, Ac::new(1e-3, -90.0))
        .resistor("r1", "a", "0", 2e3);
    let assembly = circuit.assemble().unwrap();
    let result = AcAnalysis::new(&assembly).unwrap().sweep(&[50.0]).unwrap();
    let v = result.point(0)[0];
    assert!((v - Complex::new(0.0, -2.0)).magnitude() < 1e-12, "{v:?}");
}

thread_local! {
    static ANALYSES: Cell<usize> = const { Cell::new(0) };
    static FACTORIZATIONS: Cell<usize> = const { Cell::new(0) };
    static REFACTORIZATIONS: Cell<usize> = const { Cell::new(0) };
}

fn count(counter: &'static std::thread::LocalKey<Cell<usize>>) {
    counter.with(|c| c.set(c.get() + 1));
}

/// The in-house solver, counting its calls on the calling thread.
struct Counting;

impl SparseLu for Counting {
    type Value = Complex;
    type Symbolic = <ComplexLeftLooking as SparseLu>::Symbolic;
    type Numeric = Numeric<Complex>;

    fn analyze(pattern: &Pattern) -> Result<Self::Symbolic, AnalyzeError> {
        count(&ANALYSES);
        ComplexLeftLooking::analyze(pattern)
    }

    fn factor(s: &Self::Symbolic, values: &[Complex]) -> Result<Self::Numeric, FactorizeError> {
        count(&FACTORIZATIONS);
        ComplexLeftLooking::factor(s, values)
    }

    fn refactor(
        s: &Arc<capsaicin::solver::left_looking::Symbolic>,
        numeric: &mut Self::Numeric,
        values: &[Complex],
    ) -> Result<(), FactorizeError> {
        count(&REFACTORIZATIONS);
        ComplexLeftLooking::refactor(s, numeric, values)
    }

    fn needs_new_pivots(numeric: &Self::Numeric) -> bool {
        ComplexLeftLooking::needs_new_pivots(numeric)
    }

    fn solve(numeric: &mut Self::Numeric, rhs: &[Complex], out: &mut [Complex]) {
        ComplexLeftLooking::solve(numeric, rhs, out);
    }
}

fn counts() -> (usize, usize, usize) {
    (ANALYSES.get(), FACTORIZATIONS.get(), REFACTORIZATIONS.get())
}

fn reset() {
    ANALYSES.set(0);
    FACTORIZATIONS.set(0);
    REFACTORIZATIONS.set(0);
}

/// `‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)` of `x` for the system at `frequency`.
fn relative_residual(assembly: &Assembly, frequency: f64, x: &[Complex]) -> f64 {
    let mut system = assembly.matrix::<Complex>();
    assembly.stamp_ac(TAU * frequency, &mut system);
    let a = system.to_dense();
    let mut residual: f64 = 0.0;
    let mut a_norm: f64 = 0.0;
    for (row, entries) in a.iter().enumerate() {
        let mut r = system.rhs(row);
        for (&value, &xj) in entries.iter().zip(x) {
            r -= value * xj;
        }
        residual = residual.max(r.magnitude());
        a_norm = a_norm.max(entries.iter().map(|v| v.magnitude()).sum());
    }
    let max = |v: &[Complex]| v.iter().fold(0.0, |m, z| f64::max(m, z.magnitude()));
    residual / (a_norm * max(x) + max(system.rhs_values()))
}

fn decades(start: f64, stop: f64) -> Vec<f64> {
    FrequencyGrid {
        spacing: Spacing::Decade,
        points: 20,
        start,
        stop,
    }
    .frequencies()
    .unwrap()
}

#[test]
fn a_sweep_analyses_once_and_refactors_at_every_frequency() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, Ac::ONE)
        .resistor("r1", "in", "out", 1e3)
        .capacitor("c1", "out", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let frequencies = decades(1.0, 1e9);
    reset();
    AcAnalysis::<Counting>::with_solver(&assembly)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    assert_eq!(counts(), (1, 1, frequencies.len() - 1));
}

/// A node whose own admittance `1 uS + j omega C` crosses the 10 mS that a
/// controlled source takes out of the same column, so the pivots that suit
/// one end of the sweep do not suit the other.
#[test]
fn a_sweep_chooses_new_pivots_when_the_old_ones_become_unacceptable() {
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "a", 0.0, Ac::ONE)
        .capacitor("c1", "a", "0", 1e-9)
        .resistor("rf", "a", "b", 1e6)
        .vccs("g1", "b", "0", "a", "0", 1e-2)
        .resistor("rb", "b", "0", 1e3);
    let assembly = circuit.assemble().unwrap();
    for frequencies in [decades(1.0, 1e11), {
        let mut down = decades(1.0, 1e11);
        down.reverse();
        down
    }] {
        reset();
        let result = AcAnalysis::<Counting>::with_solver(&assembly)
            .unwrap()
            .sweep(&frequencies)
            .unwrap();
        let (analyses, factorizations, refactorizations) = counts();
        assert_eq!(analyses, 1);
        assert!(factorizations > 1, "no new pivots were chosen");
        assert!(factorizations < 5, "{factorizations} factorizations");
        assert_eq!(refactorizations, frequencies.len() - 1);
        for (k, &f) in frequencies.iter().enumerate() {
            let residual = relative_residual(&assembly, f, result.point(k));
            assert!(residual < 1e-13, "{f} Hz: residual {residual:e}");
        }
    }
}

/// An ideal parallel LC fed by a current source, resonant at exactly
/// `omega = 1`.
fn lossless_tank() -> Assembly {
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "a", 0.0, Ac::ONE)
        .inductor("l1", "a", "0", 1.0)
        .capacitor("c1", "a", "0", 1.0);
    circuit.assemble().unwrap()
}

#[test]
fn singular_at_a_swept_frequency_is_a_typed_error() {
    let assembly = lossless_tank();
    let resonance = 1.0 / TAU;
    assert_eq!(TAU * resonance, 1.0);
    let mut analysis = AcAnalysis::new(&assembly).unwrap();
    // Reached by a refactorization, after a frequency that solves.
    let error = analysis.sweep(&[1.0, resonance, 2.0]).unwrap_err();
    assert!(
        matches!(error, AcError::Singular { frequency, .. } if frequency == resonance),
        "{error:?}"
    );
    // The analysis stays usable.
    assert!(analysis.sweep(&[1.0]).is_ok());
    // Reached by the first factorization.
    let first = AcAnalysis::new(&assembly).unwrap().sweep(&[resonance]);
    assert!(matches!(first, Err(AcError::Singular { .. })), "{first:?}");

    // A node that only capacitors reach floats at 0 Hz.
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "a", 0.0, Ac::ONE)
        .capacitor("c1", "a", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let error = AcAnalysis::new(&assembly).unwrap().sweep(&[0.0]);
    assert!(matches!(error, Err(AcError::Singular { .. })), "{error:?}");
}

#[test]
fn values_that_overflow_are_a_typed_error() {
    let assembly = lossless_tank();
    let result = AcAnalysis::new(&assembly).unwrap().sweep(&[1e308]);
    assert_eq!(result.unwrap_err(), AcError::NotFinite { frequency: 1e308 });
}

#[test]
fn nonlinear_circuits_are_refused_without_an_operating_point() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "a", "0", 0.0, Ac::ONE)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    assert!(matches!(
        AcAnalysis::new(&assembly),
        Err(AcError::Nonlinear)
    ));
}

/// Tolerances tight enough that the operating point is at the root to
/// round-off, so a small-signal value can be held to its closed form.
fn exact() -> Options {
    Options {
        reltol: 1e-12,
        abstol: 1e-15,
        vntol: 1e-15,
        ..Options::default()
    }
}

fn place<'a>(op: &mut OperatingPoint<'a>, assembly: &Assembly, name: &str, block: &'a dyn Block) {
    let instance = assembly.nonlinear.find(name).expect("the instance exists");
    op.block(block, &[instance]).unwrap();
}

/// The error of analysing `op`, which must be refused.
fn refused(op: &OperatingPoint) -> AcError {
    AcAnalysis::around(op)
        .err()
        .expect("the operating point is refused")
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: got {actual:e}, want {expected:e}"
    );
}

/// A two-terminal block whose current and charge both follow the voltage,
/// `i = g1 v + g3 v^3` and `q = c0 v + a v^3`: its conductance is
/// `g1 + 3 g3 v^2` and its capacitance `c0 + 3 a v^2`.
#[derive(Debug, Clone, Copy)]
struct Varactor {
    g1: f64,
    g3: f64,
    c0: f64,
    a: f64,
}

impl Block for Varactor {
    fn terminals(&self) -> usize {
        2
    }

    fn evaluate(&self, v: &[f64], _gmin: f64, out: &mut Linearized) {
        for lane in 0..out.lanes() {
            let voltage = v[lane] - v[out.lanes() + lane];
            let current = self.g1 * voltage + self.g3 * voltage.powi(3);
            let conductance = self.g1 + 3.0 * self.g3 * voltage * voltage;
            out.set_current(0, lane, current);
            out.set_current(1, lane, -current);
            for (into, with_respect_to, sign) in
                [(0, 0, 1.0), (0, 1, -1.0), (1, 0, -1.0), (1, 1, 1.0)]
            {
                out.set_conductance(into, with_respect_to, lane, sign * conductance);
            }
        }
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        for lane in 0..out.lanes() {
            let voltage = v[lane] - v[out.lanes() + lane];
            let charge = self.c0 * voltage + self.a * voltage.powi(3);
            let capacitance = self.c0 + 3.0 * self.a * voltage * voltage;
            out.set_charge(0, lane, charge);
            out.set_charge(1, lane, -charge);
            for (into, with_respect_to, sign) in
                [(0, 0, 1.0), (0, 1, -1.0), (1, 0, -1.0), (1, 1, 1.0)]
            {
                out.set_capacitance(into, with_respect_to, lane, sign * capacitance);
            }
        }
    }
}

/// A three-terminal block, `a`, `b` and the ground, whose charge into `a`
/// follows the voltage of `b` alone, `q_a = c_m v_b`: a transcapacitance
/// whose matrix `dQ_i/dV_j` holds `c_m` at `(a, b)` and nothing else, so
/// it is not symmetric.
struct Transcapacitance {
    cm: f64,
}

impl Block for Transcapacitance {
    fn terminals(&self) -> usize {
        3
    }

    fn evaluate(&self, _v: &[f64], _gmin: f64, out: &mut Linearized) {
        out.clear();
    }

    fn has_charge(&self) -> bool {
        true
    }

    fn evaluate_charge(&self, v: &[f64], out: &mut Charges) {
        for lane in 0..out.lanes() {
            out.set_charge(0, lane, self.cm * v[out.lanes() + lane]);
            out.set_capacitance(0, 1, lane, self.cm);
        }
    }
}

/// A limited diode and a voltage-dependent charge, each behind a resistor
/// from the same source, with a capacitor across the charge: two blocks,
/// one of them with a charge.
fn nonlinear_circuit() -> (Assembly, Diode, Varactor) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 5.0, Ac::ONE)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "a", "b", 2e3)
        .capacitor("c1", "b", "0", 1e-9)
        .nonlinear("d1", ["a", "0"])
        .nonlinear("x1", ["b", "0"]);
    (
        circuit.assemble().unwrap(),
        Diode::new(vec![1e-14], vec![1.0], KELVIN, true),
        Varactor {
            g1: 1e-3,
            g3: 1e-4,
            c0: 1e-9,
            a: 0.5e-9,
        },
    )
}

fn solved<'a>(
    assembly: &'a Assembly,
    diode: &'a Diode,
    varactor: &'a Varactor,
    options: &Options,
) -> OperatingPoint<'a> {
    let mut op = OperatingPoint::new(assembly, options);
    place(&mut op, assembly, "d1", diode);
    place(&mut op, assembly, "x1", varactor);
    op.solve().unwrap();
    op
}

#[test]
fn an_operating_point_that_never_converged_is_refused() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 5.0, Ac::ONE)
        .resistor("r1", "in", "a", 1e3)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Diode::new(vec![1e-14], vec![1.0], KELVIN, true);

    // Not solved yet.
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    place(&mut op, &assembly, "d1", &diode);
    assert!(!op.is_converged());
    assert_eq!(refused(&op), AcError::NotConverged);

    // A solve that failed on every path leaves its last iterate in place,
    // which is no operating point.
    let mut cycle = Circuit::new();
    cycle
        .current_source_ac("i1", "a", "0", 2.0, Ac::ONE)
        .nonlinear("n1", ["a", "0"]);
    let cycle = cycle.assemble().unwrap();
    let block = Polynomial::new(-2.0, 1.0).with_gmin();
    let mut op = OperatingPoint::new(
        &cycle,
        &Options {
            gmin_steps: 0,
            source_steps: 0,
            ..Options::default()
        },
    );
    place(&mut op, &cycle, "n1", &block);
    assert!(matches!(op.solve(), Err(SolveError::NonConvergence(_))));
    assert!(!op.is_converged());
    assert_eq!(refused(&op), AcError::NotConverged);

    // Solved, the diode circuit is accepted.
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    place(&mut op, &assembly, "d1", &diode);
    op.solve().unwrap();
    assert!(op.is_converged());
    assert!(AcAnalysis::around(&op).is_ok());

    // A new initial guess replaces the solution, so it is refused again
    // until the next solve.
    let guess = vec![0.0; assembly.dimension()];
    let mut op = op.with_initial_guess(guess).unwrap();
    assert!(!op.is_converged());
    assert_eq!(refused(&op), AcError::NotConverged);
    op.solve().unwrap();
    assert!(AcAnalysis::around(&op).is_ok());
}

#[test]
fn a_solution_left_at_another_gmin_or_source_scale_is_refused() {
    let (assembly, diode, varactor) = nonlinear_circuit();
    let mut op = solved(&assembly, &diode, &varactor, &Options::default());
    let gmin = op.options().gmin;

    // `iterate` converges at a raised gmin and at scaled sources, but to
    // the operating point of another circuit.
    op.iterate(1e-6, 1.0).unwrap();
    assert!(!op.is_converged());
    assert_eq!(refused(&op), AcError::NotConverged);
    op.iterate(gmin, 0.5).unwrap();
    assert!(!op.is_converged());
    assert_eq!(refused(&op), AcError::NotConverged);

    // Back at the options' own gmin and scale, it is the operating point.
    op.iterate(gmin, 1.0).unwrap();
    assert!(op.is_converged());
    assert!(AcAnalysis::around(&op).is_ok());
}

#[test]
fn a_diode_is_its_slope_at_the_operating_point_gmin_included() {
    let (saturation, emission, supply, ohms, gmin) = (1e-14, 1.0, 5.0, 1e3, 1e-3);
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", supply, Ac::ONE)
        .resistor("r1", "in", "a", ohms)
        .nonlinear("d1", ["a", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Diode::new(vec![saturation], vec![emission], KELVIN, true);
    let mut op = OperatingPoint::new(&assembly, &Options { gmin, ..exact() });
    place(&mut op, &assembly, "d1", &diode);
    assert_eq!(op.solve().unwrap().path, Path::Direct);
    // The first step would put the anode at half the supply; the limiter
    // kept it under 0.12 V instead, and every later expansion point
    // stayed below the unlimited step.
    let evaluated = diode.evaluated.borrow();
    assert!(evaluated[1] > 0.1 && evaluated[1] < 0.13, "{evaluated:?}");
    assert!(evaluated.iter().all(|v| *v < 1.0), "{evaluated:?}");
    drop(evaluated);

    // By hand: (supply - v) / ohms = i_s (exp(v / v_t) - 1) + gmin v by
    // bisection, and the slope i_s exp(v / v_t) / v_t + gmin there.
    let vt = emission * thermal_voltage(KELVIN);
    let current = |v: f64| saturation * (v / vt).exp() - saturation + gmin * v;
    let (mut low, mut high) = (-1.0, supply);
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if current(middle) > (supply - middle) / ohms {
            high = middle;
        } else {
            low = middle;
        }
    }
    let slope = saturation * (((low + high) / 2.0) / vt).exp() / vt + gmin;
    let result = AcAnalysis::around(&op).unwrap().sweep(&[1e3]).unwrap();
    // A divider of the resistor and the slope: v(a) = 1 / (1 + R slope).
    let a = result.signal("v(a)").unwrap()[0];
    let expected = 1.0 / (1.0 + ohms * slope);
    near(a.re, expected, 1e-9 * expected, "v(a)");
    assert_eq!(a.im, 0.0);
    let source = result.signal("i(v1)").unwrap()[0];
    near(
        -source.re,
        (1.0 - expected) / ohms,
        1e-9 * source.re.abs(),
        "i(v1)",
    );
    // The gmin is a visible part of the slope: left out, the answer would
    // be off by half a percent.
    let without = 1.0 / (1.0 + ohms * (slope - gmin));
    assert!(
        (without / expected - 1.0).abs() > 5e-3,
        "{without} vs {expected}"
    );
}

#[test]
fn a_voltage_dependent_charge_gives_its_hand_capacitance_at_two_biases() {
    let block = Varactor {
        g1: 1e-3,
        g3: 0.25e-3,
        c0: 1e-9,
        a: 0.5e-9,
    };
    let frequency = 1e6;
    let omega = TAU * frequency;
    for bias in [1.0, 2.0] {
        let mut circuit = Circuit::new();
        circuit
            .voltage_source_ac("v1", "a", "0", bias, Ac::ONE)
            .nonlinear("x1", ["a", "0"]);
        let assembly = circuit.assemble().unwrap();
        let mut op = OperatingPoint::new(&assembly, &exact());
        place(&mut op, &assembly, "x1", &block);
        op.solve().unwrap();
        near(op.node_voltage("a").unwrap(), bias, 1e-12, "v(a)");
        let result = AcAnalysis::around(&op)
            .unwrap()
            .sweep(&[frequency])
            .unwrap();
        // The source holds 1 V across the block, so its current is minus
        // the admittance `g + j omega c` of the block.
        let source = result.signal("i(v1)").unwrap()[0];
        let conductance = block.g1 + 3.0 * block.g3 * bias * bias;
        let capacitance = block.c0 + 3.0 * block.a * bias * bias;
        near(
            -source.re,
            conductance,
            1e-12 * conductance,
            "g at {bias} V",
        );
        near(
            -source.im / omega,
            capacitance,
            1e-12 * capacitance,
            "c at {bias} V",
        );
    }
}

#[test]
fn a_capacitance_is_stamped_in_the_row_of_its_charge_and_the_column_of_its_voltage() {
    // The current source drives `b` through `rb`; the block takes charge
    // into `a` with the voltage of `b` alone.
    let (cm, ra, rb) = (1e-9, 1e3, 2e3);
    let mut circuit = Circuit::new();
    circuit
        .current_source_ac("i1", "0", "b", 0.0, Ac::ONE)
        .resistor("rb", "b", "0", rb)
        .resistor("ra", "a", "0", ra)
        .nonlinear("x1", ["a", "b", "0"]);
    let assembly = circuit.assemble().unwrap();
    let block = Transcapacitance { cm };
    let mut op = OperatingPoint::new(&assembly, &exact());
    place(&mut op, &assembly, "x1", &block);
    op.solve().unwrap();
    let frequency = 1e3;
    let omega = TAU * frequency;
    let result = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&[frequency])
        .unwrap();
    // `b` draws no current from the block, so it sits at `i rb`; `a` sees
    // `v(a) / ra + j omega c_m v(b) = 0`.
    assert_eq!(result.signal("v(b)").unwrap()[0], Complex::new(rb, 0.0));
    let a = result.signal("v(a)").unwrap()[0];
    let expected = Complex::new(0.0, -omega * cm * ra * rb);
    near(
        (a - expected).magnitude(),
        0.0,
        1e-12 * expected.magnitude(),
        "v(a)",
    );
    assert!(a.re.abs() < 1e-12 * expected.magnitude(), "{a:?}");
}

#[test]
fn a_refined_sweep_solves_the_same_system() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, Ac::ONE)
        .resistor("r1", "in", "n1", 10.0)
        .inductor("l1", "n1", "out", 100e-6)
        .capacitor("c1", "out", "0", 100e-9);
    let assembly = circuit.assemble().unwrap();
    let frequencies = decades(1.0, 1e6);
    let sweep = |analysis: AcAnalysis| {
        let mut analysis = analysis;
        analysis.sweep(&frequencies).unwrap()
    };
    let plain = sweep(AcAnalysis::new(&assembly).unwrap());
    let refined = sweep(AcAnalysis::new(&assembly).unwrap().refined());
    for point in 0..frequencies.len() {
        for (a, b) in plain.point(point).iter().zip(refined.point(point)) {
            assert!(
                (*a - *b).magnitude() <= 1e-12 * (1.0 + a.magnitude()),
                "{a:?} {b:?}"
            );
        }
    }
}

#[test]
fn a_linear_circuit_sweeps_as_before_with_and_without_an_operating_point() {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 5.0, Ac::new(2.0, 30.0))
        .resistor("r1", "in", "n1", 10.0)
        .inductor("l1", "n1", "out", 100e-6)
        .capacitor("c1", "out", "0", 100e-9)
        .capacitor("c2", "out", "n1", 1e-9)
        .vcvs("e1", "e", "0", "out", "0", 3.0);
    let assembly = circuit.assemble().unwrap();
    let frequencies = decades(1.0, 1e6);
    let swept = AcAnalysis::new(&assembly)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();

    // One frequency at a time, each from a fresh analysis, against the
    // stamped system factored and solved outright: the analysis adds
    // nothing to `Assembly::stamp_ac`, to the bit.
    let mna = assembly.pattern();
    let pattern = Pattern::new(
        mna.dimension(),
        mna.column_ptr().to_vec(),
        mna.rows().to_vec(),
    )
    .unwrap();
    let symbolic = ComplexLeftLooking::analyze(&pattern).unwrap();
    for &frequency in &frequencies {
        let mut system = assembly.matrix::<Complex>();
        assembly.stamp_ac(TAU * frequency, &mut system);
        let mut numeric = ComplexLeftLooking::factor(&symbolic, system.values()).unwrap();
        let mut x = vec![Complex::ZERO; assembly.dimension()];
        ComplexLeftLooking::solve(&mut numeric, system.rhs_values(), &mut x);
        let single = AcAnalysis::new(&assembly)
            .unwrap()
            .sweep(&[frequency])
            .unwrap();
        assert_eq!(single.point(0), &x[..], "{frequency} Hz");
    }

    // Around the operating point of the same circuit, which has no
    // nonlinear instance to add anything: the same sweep, to the bit.
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.solve().unwrap();
    assert!(op.is_converged());
    let around = AcAnalysis::around(&op)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    assert_eq!(around, swept);
}

#[test]
fn a_nonlinear_sweep_after_the_first_point_allocates_nothing() {
    let (assembly, diode, varactor) = nonlinear_circuit();
    let op = solved(&assembly, &diode, &varactor, &Options::default());
    let frequencies = decades(1.0, 1e9);
    let mut analysis = AcAnalysis::around(&op).unwrap();
    let mut out = vec![Complex::ZERO; assembly.dimension()];
    // The first point chooses its pivots; the rest reuse them.
    analysis.solve_at(frequencies[0], &mut out).unwrap();
    let (result, count) = counted(|| {
        frequencies[1..]
            .iter()
            .try_for_each(|&f| analysis.solve_at(f, &mut out))
    });
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(count, 0, "the sweep allocated {count} times");
}

#[test]
fn a_nonlinear_sweep_analyses_once_and_refactors_at_every_frequency() {
    let (assembly, diode, varactor) = nonlinear_circuit();
    let op = solved(&assembly, &diode, &varactor, &Options::default());
    let frequencies = decades(1.0, 1e9);
    reset();
    AcAnalysis::<Counting>::around_with_solver(&op)
        .unwrap()
        .sweep(&frequencies)
        .unwrap();
    assert_eq!(counts(), (1, 1, frequencies.len() - 1));
}

#[test]
fn grids_that_cannot_be_laid_out_are_refused() {
    use Spacing::{Decade, Linear, Octave};
    let grid = |spacing, points, start, stop| {
        FrequencyGrid {
            spacing,
            points,
            start,
            stop,
        }
        .frequencies()
    };
    assert_eq!(grid(Decade, 0, 1.0, 2.0), Err(GridError::NoPoints));
    assert_eq!(
        grid(Decade, 1, 1.0, f64::INFINITY),
        Err(GridError::NotFinite)
    );
    assert_eq!(grid(Linear, 3, 2.0, 1.0), Err(GridError::StopBelowStart));
    assert_eq!(grid(Octave, 3, 0.0, 1.0), Err(GridError::StartNotPositive));
    assert_eq!(grid(Linear, 3, -1.0, 1.0), Err(GridError::StartNotPositive));
    for spacing in [Decade, Octave, Linear] {
        assert_eq!(
            grid(spacing, usize::MAX, 1.0, 1e9),
            Err(GridError::TooManyPoints)
        );
    }
}
