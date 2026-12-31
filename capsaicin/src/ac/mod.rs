//! AC small-signal analysis: the complex system of [`Assembly::stamp_ac`],
//! with the small-signal model of every nonlinear device where the circuit
//! has one, solved at every frequency of a grid.
//!
//! The pattern is analysed once, in [`AcAnalysis::new`]. Each frequency
//! restamps the values and refactors them into the stored factors, which
//! allocates nothing. A new [`SparseLu::factor`] chooses new pivots when the
//! solver reports that the kept ones have become unacceptable
//! ([`SparseLu::needs_new_pivots`]), or when one of them is exactly zero at
//! the new frequency.
//!
//! [`AcAnalysis::refined`] follows each solve with one step of iterative
//! refinement, off by default. Factors chosen by threshold pivoting can lose
//! digits in the small parts of a badly scaled solution, such as the real
//! part of a gate admittance beside a much larger imaginary one with the
//! non-quasi-static PSP model; the step recovers them there. It does not
//! lower the roundoff floor of an ill-conditioned system.
//!
//! A linear circuit needs no operating point first. A circuit with
//! nonlinear instances is analysed around one it has converged to
//! ([`AcAnalysis::around`]): every block is evaluated once, at the
//! solution voltages and with the options' gmin, into the conductances
//! `dI_i/dV_j` and the capacitances `dQ_i/dV_j` of its instances, and each
//! frequency stamps those as `G + j omega C` on top of the linear stamps.
//! A block can also identify a component of `G` with a transport delay,
//! which the sweep rotates by its phase at each frequency. A nonlinear
//! circuit requires an operating point.
//!
//! ```
//! use capsaicin::ac::{AcAnalysis, FrequencyGrid, Spacing};
//! use capsaicin::mna::{Ac, Circuit};
//!
//! let mut circuit = Circuit::new();
//! circuit
//!     .voltage_source_ac("v1", "in", "0", 0.0, Ac::ONE)
//!     .resistor("r1", "in", "out", 1e3)
//!     .capacitor("c1", "out", "0", 1e-6);
//! let assembly = circuit.assemble()?;
//!
//! let grid = FrequencyGrid {
//!     spacing: Spacing::Decade,
//!     points: 10,
//!     start: 1.0,
//!     stop: 1e4,
//! };
//! let result = AcAnalysis::new(&assembly)?.sweep(&grid.frequencies()?)?;
//! assert_eq!(result.frequencies().len(), 41);
//! let out = result.signal("v(out)").unwrap();
//! assert!(out[0].magnitude() > 0.999 && out[40].magnitude() < 0.02);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Around the operating point of a nonlinear circuit:
//!
//! ```
//! use capsaicin::ac::AcAnalysis;
//! use capsaicin::mna::{Ac, Circuit, Complex};
//! use capsaicin::newton::{Block, Linearized, OperatingPoint, Options};
//! # use std::f64::consts::TAU;
//! # /// A resistor of `g v + b v^3`.
//! # struct Cubic { g: f64, b: f64 }
//! # impl Block for Cubic {
//! #     fn terminals(&self) -> usize { 2 }
//! #     fn evaluate(&self, v: &[f64], _: f64, out: &mut Linearized) {
//! #         for lane in 0..out.lanes() {
//! #             let voltage = v[lane] - v[out.lanes() + lane];
//! #             let current = self.g * voltage + self.b * voltage.powi(3);
//! #             let conductance = self.g + 3.0 * self.b * voltage * voltage;
//! #             out.set_current(0, lane, current);
//! #             out.set_current(1, lane, -current);
//! #             out.set_conductance(0, 0, lane, conductance);
//! #             out.set_conductance(0, 1, lane, -conductance);
//! #             out.set_conductance(1, 0, lane, -conductance);
//! #             out.set_conductance(1, 1, lane, conductance);
//! #         }
//! #     }
//! # }
//! let mut circuit = Circuit::new();
//! circuit
//!     .voltage_source_ac("v1", "in", "0", 5.0, Ac::ONE)
//!     .resistor("r1", "in", "out", 1e3)
//!     .capacitor("c1", "out", "0", 1e-6)
//!     .nonlinear("n1", ["out", "0"]);
//! let assembly = circuit.assemble()?;
//! let block = Cubic { g: 1e-3, b: 1e-4 };
//!
//! let mut op = OperatingPoint::new(&assembly, &Options::default());
//! op.block(&block, &[0])?;
//! op.solve()?;
//! // (5 - v) / 1k = 1e-3 v + 1e-4 v^3.
//! let voltage = op.node_voltage("out").unwrap();
//! assert!((voltage - 2.0617770665).abs() < 1e-6);
//!
//! let result = AcAnalysis::around(&op)?.sweep(&[1.0, 1e6])?;
//! // The device is its slope at the operating point, 1e-3 + 3e-4 v^2, in
//! // parallel with the capacitor.
//! let slope = 1e-3 + 3.0 * 1e-4 * voltage * voltage;
//! for (k, &frequency) in [1.0, 1e6].iter().enumerate() {
//!     let expected = Complex::ONE / Complex::new(1.0 + 1e3 * slope, 1e3 * TAU * frequency * 1e-6);
//!     let actual = result.signal("v(out)").unwrap()[k];
//!     assert!((actual - expected).magnitude() < 1e-12, "{actual:?} vs {expected:?}");
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod grid;

pub use grid::{FrequencyGrid, GridError, Spacing, MAX_POINTS};

use crate::mna::{Assembly, Complex, Matrix};
use crate::newton::{LinearSolver, OperatingPoint, SmallSignal};
use crate::solver::left_looking::ComplexLeftLooking;
use crate::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};
use std::f64::consts::TAU;
use std::fmt;

/// The AC analysis of one assembled circuit, with the symbolic analysis of
/// its pattern and the storage that the frequencies reuse.
pub struct AcAnalysis<'a, S: SparseLu<Value = Complex> = ComplexLeftLooking> {
    assembly: &'a Assembly,
    /// The small-signal model of the nonlinear instances at the operating
    /// point, which each frequency stamps; empty for a linear circuit.
    small_signal: SmallSignal,
    matrix: Matrix<Complex>,
    /// For [`AcAnalysis::refined`], the residual of the first solution and
    /// the correction it gives.
    refinement: Option<[Vec<Complex>; 2]>,
    symbolic: S::Symbolic,
    numeric: Option<S::Numeric>,
}

impl<'a> AcAnalysis<'a> {
    /// Analyses the pattern of `assembly` with the in-house solver.
    ///
    /// # Errors
    ///
    /// As [`AcAnalysis::with_solver`].
    pub fn new(assembly: &'a Assembly) -> Result<Self, AcError> {
        Self::with_solver(assembly)
    }

    /// Analyses the pattern of the circuit of `operating_point` with the
    /// in-house solver, and keeps the small-signal model of its nonlinear
    /// instances at the operating point.
    ///
    /// # Errors
    ///
    /// As [`AcAnalysis::around_with_solver`].
    pub fn around<N: LinearSolver>(
        operating_point: &'a OperatingPoint<'a, N>,
    ) -> Result<Self, AcError> {
        Self::around_with_solver(operating_point)
    }
}

impl<'a, S: SparseLu<Value = Complex>> AcAnalysis<'a, S> {
    /// Analyses the pattern of `assembly` with the solver `S`, once for all
    /// the frequencies that follow.
    ///
    /// # Errors
    ///
    /// [`AcError::Nonlinear`] for a circuit with nonlinear instances, which
    /// [`AcAnalysis::around_with_solver`] analyses around their operating
    /// point instead; [`AcError::Structure`] for a pattern that is singular
    /// whatever its values.
    pub fn with_solver(assembly: &'a Assembly) -> Result<Self, AcError> {
        if !assembly.nonlinear.is_empty() {
            return Err(AcError::Nonlinear);
        }
        Self::analysed(assembly, SmallSignal::default())
    }

    /// Analyses the pattern of the circuit of `operating_point` with the
    /// solver `S`, once for all the frequencies that follow, and keeps the
    /// small-signal model of its nonlinear instances: every block is
    /// evaluated once, at the solution voltages and with the options' gmin,
    /// into the conductances and the capacitances each frequency then stamps
    /// as `G + j omega C`, with a phase rotation for any delayed gain.
    /// A linear circuit's
    /// operating point is accepted too, and adds nothing.
    ///
    /// # Errors
    ///
    /// [`AcError::NotConverged`] unless the operating point
    /// [converged](OperatingPoint::is_converged) at the options' gmin with
    /// unscaled sources; [`AcError::DelayedTerminal`] for a block whose
    /// [delayed gain](crate::newton::Block::delayed_gain) names a missing
    /// terminal; [`AcError::Structure`] as for
    /// [`AcAnalysis::with_solver`].
    pub fn around_with_solver<N: LinearSolver>(
        operating_point: &'a OperatingPoint<'a, N>,
    ) -> Result<Self, AcError> {
        let small_signal = operating_point.small_signal()?;
        Self::analysed(operating_point.assembly(), small_signal)
    }

    /// Follows every solve with one step of iterative refinement: the
    /// residual of the solution is solved with the same factors and added to
    /// it. The buffers are allocated here, so the solves still allocate
    /// nothing.
    #[must_use]
    pub fn refined(mut self) -> Self {
        let zeros = vec![Complex::ZERO; self.assembly.dimension()];
        self.refinement = Some([zeros.clone(), zeros]);
        self
    }

    fn analysed(assembly: &'a Assembly, small_signal: SmallSignal) -> Result<Self, AcError> {
        let mna = assembly.pattern();
        let pattern = Pattern::new(
            mna.dimension(),
            mna.column_ptr().to_vec(),
            mna.rows().to_vec(),
        )
        .expect("the pattern of an assembly is a valid pattern");
        let symbolic = S::analyze(&pattern).map_err(|error: AnalyzeError| AcError::Structure {
            unknown: assembly.unknown_name(error.index),
        })?;
        Ok(Self {
            assembly,
            small_signal,
            matrix: assembly.matrix(),
            refinement: None,
            symbolic,
            numeric: None,
        })
    }

    /// Solves the circuit at `frequency`, in hertz, into `out`, one entry per
    /// unknown in the order of [`Assembly::unknown_name`].
    ///
    /// Allocates nothing while the pivots of the last factorization stay
    /// acceptable.
    ///
    /// # Errors
    ///
    /// [`AcError::Singular`] when the matrix is singular at this frequency,
    /// and [`AcError::NotFinite`] when a value of the system or of its
    /// solution is not finite. `out` holds no result then.
    ///
    /// # Panics
    ///
    /// When the length of `out` differs from [`Assembly::dimension`].
    pub fn solve_at(&mut self, frequency: f64, out: &mut [Complex]) -> Result<(), AcError> {
        assert_eq!(
            out.len(),
            self.assembly.dimension(),
            "output length differs from the dimension"
        );
        let not_finite = AcError::NotFinite { frequency };
        let omega = TAU * frequency;
        self.matrix.clear();
        self.assembly.stamp_ac(omega, &mut self.matrix);
        self.small_signal.stamp_ac(omega, &mut self.matrix);
        let finite = |values: &[Complex]| values.iter().all(|v| v.is_finite());
        if !finite(self.matrix.values()) || !finite(self.matrix.rhs_values()) {
            return Err(not_finite);
        }

        let values = self.matrix.values();
        let reused = self.numeric.as_mut().is_some_and(|numeric| {
            S::refactor(&self.symbolic, numeric, values).is_ok() && !S::needs_new_pivots(numeric)
        });
        if !reused {
            // Factors that a failed refactorization left half written are
            // dropped before the new ones are chosen.
            self.numeric = None;
        }
        let numeric = match &mut self.numeric {
            Some(numeric) => numeric,
            empty => empty.insert(
                S::factor(&self.symbolic, values)
                    .map_err(|source| AcError::Singular { frequency, source })?,
            ),
        };
        S::solve(numeric, self.matrix.rhs_values(), out);
        if let Some([residual, correction]) = &mut self.refinement {
            let pattern = self.assembly.pattern();
            residual.copy_from_slice(self.matrix.rhs_values());
            for (column, &x) in pattern.column_ptr().windows(2).zip(out.iter()) {
                let entries = column[0] as usize..column[1] as usize;
                for (&row, &value) in pattern.rows()[entries.clone()].iter().zip(&values[entries]) {
                    residual[row as usize] -= value * x;
                }
            }
            S::solve(numeric, residual, correction);
            for (x, &correction) in out.iter_mut().zip(correction.iter()) {
                *x += correction;
            }
        }
        if !finite(out) {
            return Err(not_finite);
        }
        Ok(())
    }

    /// Solves the circuit at every frequency of `frequencies`, in hertz, in
    /// the order given.
    ///
    /// # Errors
    ///
    /// The error of [`AcAnalysis::solve_at`] at the first frequency that
    /// fails; no partial result is returned.
    pub fn sweep(&mut self, frequencies: &[f64]) -> Result<AcResult, AcError> {
        let n = self.assembly.dimension();
        let mut values = vec![Complex::ZERO; n * frequencies.len()];
        if n > 0 {
            for (&frequency, out) in frequencies.iter().zip(values.chunks_exact_mut(n)) {
                self.solve_at(frequency, out)?;
            }
        }
        Ok(AcResult {
            frequencies: frequencies.to_vec(),
            names: (0..n).map(|k| self.assembly.unknown_name(k)).collect(),
            values,
        })
    }
}

/// The node voltages and branch currents of a sweep, by the oracle's names:
/// `v(node)` and `i(element)`. The ground is not listed.
#[derive(Clone, Debug, PartialEq)]
pub struct AcResult {
    frequencies: Vec<f64>,
    names: Vec<String>,
    values: Vec<Complex>,
}

impl AcResult {
    /// The frequencies, in hertz.
    pub fn frequencies(&self) -> &[f64] {
        &self.frequencies
    }

    /// The names of the unknowns: node voltages, then branch currents.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Every unknown at frequency `point`, in the order of
    /// [`AcResult::names`].
    ///
    /// # Panics
    ///
    /// When `point` is not below the number of frequencies.
    pub fn point(&self, point: usize) -> &[Complex] {
        assert!(point < self.frequencies.len(), "no such frequency point");
        let n = self.names.len();
        &self.values[point * n..(point + 1) * n]
    }

    /// The unknown called `name` at every frequency.
    pub fn signal(&self, name: &str) -> Option<Vec<Complex>> {
        let k = self.names.iter().position(|n| n == name)?;
        Some(
            (0..self.frequencies.len())
                .map(|point| self.point(point)[k])
                .collect(),
        )
    }
}

/// An AC analysis that could not be completed.
#[derive(Clone, Debug, PartialEq)]
pub enum AcError {
    /// The circuit has nonlinear instances and no operating point was
    /// given for them.
    Nonlinear,
    /// The operating point given did not converge at the options' gmin
    /// with unscaled sources.
    NotConverged,
    /// A block's delayed gain names a terminal outside the instance.
    DelayedTerminal {
        /// The instance, by name.
        instance: String,
        /// The out-of-range terminal.
        terminal: usize,
    },
    /// The pattern of the matrix is structurally singular.
    Structure {
        /// The unknown at which the structural rank fell short.
        unknown: String,
    },
    /// The matrix is singular at a swept frequency.
    Singular {
        /// The frequency, in hertz.
        frequency: f64,
        /// The failure of the factorization.
        source: FactorizeError,
    },
    /// A value of the system or of its solution is not finite.
    NotFinite {
        /// The frequency, in hertz.
        frequency: f64,
    },
}

impl fmt::Display for AcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nonlinear => write!(
                f,
                "the circuit has nonlinear instances: analyse it around its operating point"
            ),
            Self::NotConverged => write!(f, "the operating point has not converged"),
            Self::DelayedTerminal { instance, terminal } => write!(
                f,
                "the delayed gain of nonlinear instance {instance} names missing terminal {terminal}"
            ),
            Self::Structure { unknown } => {
                write!(f, "the circuit is structurally singular at {unknown}")
            }
            Self::Singular { frequency, source } => {
                write!(f, "the circuit is {source} at {frequency} Hz")
            }
            Self::NotFinite { frequency } => {
                write!(f, "a value is not finite at {frequency} Hz")
            }
        }
    }
}

impl std::error::Error for AcError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Singular { source, .. } => Some(source),
            _ => None,
        }
    }
}
