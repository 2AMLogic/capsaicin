//! AC small-signal analysis of a linear circuit: the complex system of
//! [`Assembly::stamp_ac`], solved at every frequency of a grid.
//!
//! The pattern is analysed once, in [`AcAnalysis::new`]. Each frequency
//! restamps the values and refactors them into the stored factors, which
//! allocates nothing. A new [`SparseLu::factor`] chooses new pivots when the
//! solver reports that the kept ones have become unacceptable
//! ([`SparseLu::needs_new_pivots`]), or when one of them is exactly zero at
//! the new frequency.
//!
//! A linear circuit needs no operating point first. A circuit with nonlinear
//! instances is refused: their small-signal values come from an operating
//! point, which this analysis does not compute.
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

mod grid;

pub use grid::{FrequencyGrid, GridError, Spacing, MAX_POINTS};

use crate::mna::{Assembly, Complex, Matrix};
use crate::solver::left_looking::ComplexLeftLooking;
use crate::solver::{AnalyzeError, FactorizeError, Pattern, SparseLu};
use std::f64::consts::TAU;
use std::fmt;

/// The AC analysis of one assembled circuit, with the symbolic analysis of
/// its pattern and the storage that the frequencies reuse.
pub struct AcAnalysis<'a, S: SparseLu<Value = Complex> = ComplexLeftLooking> {
    assembly: &'a Assembly,
    matrix: Matrix<Complex>,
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
}

impl<'a, S: SparseLu<Value = Complex>> AcAnalysis<'a, S> {
    /// Analyses the pattern of `assembly` with the solver `S`, once for all
    /// the frequencies that follow.
    ///
    /// # Errors
    ///
    /// [`AcError::Nonlinear`] for a circuit with nonlinear instances,
    /// [`AcError::Structure`] for a pattern that is singular whatever its
    /// values.
    pub fn with_solver(assembly: &'a Assembly) -> Result<Self, AcError> {
        if !assembly.nonlinear.is_empty() {
            return Err(AcError::Nonlinear);
        }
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
            matrix: assembly.matrix(),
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
        self.matrix.clear();
        self.assembly.stamp_ac(TAU * frequency, &mut self.matrix);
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
    /// The circuit has nonlinear instances.
    Nonlinear,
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
            Self::Nonlinear => write!(f, "AC analysis of nonlinear devices is not supported"),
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
