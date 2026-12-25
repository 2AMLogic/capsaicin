//! The AC analysis against closed forms, the solver calls a sweep makes, and
//! the errors of circuits that cannot be solved.

use capsaicin::ac::{AcAnalysis, AcError, FrequencyGrid, GridError, Spacing};
use capsaicin::mna::{Ac, Assembly, Circuit, Complex};
use capsaicin::solver::left_looking::{ComplexLeftLooking, Numeric};
use capsaicin::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};
use std::cell::Cell;
use std::f64::consts::TAU;
use std::sync::Arc;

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
fn nonlinear_circuits_are_refused() {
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
