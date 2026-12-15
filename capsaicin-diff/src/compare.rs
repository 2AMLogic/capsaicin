//! Waveform comparison against tolerances.
//!
//! Two plots are aligned on their independent variable and every common
//! signal is compared sample by sample. A signal passes when each aligned
//! sample `a` of the actual run and `b` of the reference satisfies
//!
//! ```text
//! |a - b| <= atol + rtol * |b|
//! ```
//!
//! with `atol` and `rtol` taken from the signal's tolerance. This is the
//! form SPICE itself tests convergence with: the relative term scales with
//! the signal and the absolute term keeps a zero crossing from failing on
//! rounding noise. The largest absolute and relative errors are reported for
//! diagnosis; the verdict comes from the inequality.

use std::fmt;

use crate::raw::{Plot, Signal};
use crate::Complex;

/// The absolute and relative tolerance of one signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    /// Allowed error independent of the signal's magnitude.
    pub atol: f64,
    /// Allowed error relative to the reference magnitude.
    pub rtol: f64,
}

impl Tolerance {
    /// A tolerance of `atol + rtol * |reference|`.
    pub const fn new(atol: f64, rtol: f64) -> Self {
        Self { atol, rtol }
    }

    fn validate(&self) -> Result<(), CompareError> {
        if self.atol.is_finite() && self.rtol.is_finite() && self.atol >= 0.0 && self.rtol >= 0.0 {
            Ok(())
        } else {
            Err(CompareError::BadTolerance {
                message: format!(
                    "atol {} and rtol {} must be finite and non-negative",
                    self.atol, self.rtol
                ),
            })
        }
    }
}

/// How the independent variable is spaced for interpolation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum XScale {
    /// Straight-line interpolation in the variable itself.
    #[default]
    Linear,
    /// Straight-line interpolation in its logarithm; the variable must be positive.
    Log,
}

/// What to compare and against which tolerances.
#[derive(Clone, Debug, PartialEq)]
pub struct CompareOptions {
    /// The independent variable; the first variable of each plot when `None`.
    pub x: Option<String>,
    /// The signals to compare; every signal present in both plots when `None`.
    pub signals: Option<Vec<String>>,
    /// The tolerance of every signal without an entry in [`Self::per_signal`].
    pub default: Tolerance,
    /// Per-signal tolerances, by name.
    pub per_signal: Vec<(String, Tolerance)>,
    /// The spacing of the independent variable.
    pub xscale: XScale,
}

impl Default for CompareOptions {
    fn default() -> Self {
        Self {
            x: None,
            signals: None,
            default: Tolerance::new(1.0e-6, 1.0e-3),
            per_signal: Vec::new(),
            xscale: XScale::Linear,
        }
    }
}

/// Why two plots could not be compared.
#[derive(Clone, Debug, PartialEq)]
pub enum CompareError {
    /// A named signal, or the independent variable, is missing from a plot.
    MissingSignal {
        /// The variable's name.
        name: String,
    },
    /// The two plots name their independent variable differently.
    ScaleMismatch {
        /// The reference's name.
        reference: String,
        /// The actual run's name.
        actual: String,
    },
    /// The independent variable is empty, not finite, not strictly monotonic,
    /// or not positive on a logarithmic axis.
    InvalidScale {
        /// Which plot: `reference` or `actual`.
        plot: &'static str,
        /// What is wrong.
        reason: String,
    },
    /// The ranges of the independent variable do not touch.
    NoOverlap {
        /// The reference's first and last value.
        reference: (f64, f64),
        /// The actual run's first and last value.
        actual: (f64, f64),
    },
    /// One plot has a single point and the other has several.
    CannotAlign {
        /// Points in the reference.
        reference_points: usize,
        /// Points in the actual run.
        actual_points: usize,
    },
    /// A signal is real in one plot and complex in the other.
    KindMismatch {
        /// The signal's name.
        name: String,
    },
    /// A tolerance is negative or not finite.
    BadTolerance {
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for CompareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSignal { name } => write!(f, "signal {name:?} is missing from a plot"),
            Self::ScaleMismatch { reference, actual } => write!(
                f,
                "the independent variable is {reference:?} in the reference and {actual:?} in the actual run"
            ),
            Self::InvalidScale { plot, reason } => {
                write!(f, "the independent variable of the {plot} is {reason}")
            }
            Self::NoOverlap { reference, actual } => write!(
                f,
                "the independent variable ranges {reference:?} and {actual:?} do not overlap"
            ),
            Self::CannotAlign {
                reference_points,
                actual_points,
            } => write!(
                f,
                "a single-point run cannot be aligned with one of {reference_points} and {actual_points} points"
            ),
            Self::KindMismatch { name } => {
                write!(f, "signal {name:?} is real in one plot and complex in the other")
            }
            Self::BadTolerance { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CompareError {}

/// The aligned sample where a signal exceeds its tolerance by the largest factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Worst {
    /// The independent variable at that sample.
    pub x: f64,
    /// The error `|a - b|` there.
    pub abs: f64,
    /// What the error had to stay below: `atol + rtol * |b|`.
    pub limit: f64,
}

/// The outcome for one signal.
#[derive(Clone, Debug, PartialEq)]
pub struct SignalResult {
    /// The signal's name.
    pub name: String,
    /// The tolerance it was judged against.
    pub tol: Tolerance,
    /// The largest `|a - b|` over the aligned samples; `NaN` if any sample is `NaN`.
    pub max_abs: f64,
    /// The largest `|a - b| / |b|` over the samples with `b != 0`; infinite
    /// where `b` is zero and `a` is not.
    pub max_rel: f64,
    /// How many aligned samples exceed the tolerance.
    pub n_failed: usize,
    /// The exceeding sample with the largest ratio of error to limit.
    pub worst: Option<Worst>,
}

impl SignalResult {
    /// Whether no sample exceeds the tolerance.
    pub fn passed(&self) -> bool {
        self.n_failed == 0
    }
}

/// The outcome of a comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    /// The independent variable both plots were aligned on.
    pub x_name: String,
    /// The first and last value of the independent variable that was compared.
    pub range: (f64, f64),
    /// How many aligned samples each signal was judged on.
    pub n_samples: usize,
    /// One entry per compared signal, in the reference's order.
    pub signals: Vec<SignalResult>,
    /// Signals present only in the reference, which fail the comparison.
    pub only_in_reference: Vec<String>,
    /// Signals present only in the actual run, which fail the comparison.
    pub only_in_actual: Vec<String>,
}

impl Comparison {
    /// Whether every compared signal passed and no signal is unmatched.
    pub fn passed(&self) -> bool {
        self.only_in_reference.is_empty()
            && self.only_in_actual.is_empty()
            && self.signals.iter().all(SignalResult::passed)
    }

    /// The signals that exceeded their tolerance.
    pub fn failed(&self) -> impl Iterator<Item = &SignalResult> {
        self.signals.iter().filter(|s| !s.passed())
    }
}

/// Compares `actual` against `reference`.
pub fn compare(
    reference: &Plot,
    actual: &Plot,
    options: &CompareOptions,
) -> Result<Comparison, CompareError> {
    options.default.validate()?;
    for (_, tolerance) in &options.per_signal {
        tolerance.validate()?;
    }

    let x_name = options
        .x
        .clone()
        .unwrap_or_else(|| reference.variables[0].name.clone());
    let actual_x_name = options
        .x
        .clone()
        .unwrap_or_else(|| actual.variables[0].name.clone());
    if x_name != actual_x_name {
        return Err(CompareError::ScaleMismatch {
            reference: x_name,
            actual: actual_x_name,
        });
    }
    let reference_axis = Axis::from_signal(
        reference
            .signal(&x_name)
            .ok_or_else(|| CompareError::MissingSignal {
                name: x_name.clone(),
            })?,
        options.xscale,
        "reference",
    )?;
    let actual_axis = Axis::from_signal(
        actual
            .signal(&x_name)
            .ok_or_else(|| CompareError::MissingSignal {
                name: x_name.clone(),
            })?,
        options.xscale,
        "actual",
    )?;

    // With a single point the first variable is a signal like any other.
    let single_point = reference_axis.len() == 1 && actual_axis.len() == 1;
    let comparable = |name: &str| single_point || name != x_name;
    let mut names: Vec<String> = Vec::new();
    let mut only_in_reference = Vec::new();
    let mut only_in_actual = Vec::new();
    match &options.signals {
        Some(list) => {
            for name in list {
                if reference.index_of(name).is_none() || actual.index_of(name).is_none() {
                    return Err(CompareError::MissingSignal { name: name.clone() });
                }
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
        None => {
            for variable in &reference.variables {
                if comparable(&variable.name) {
                    if actual.index_of(&variable.name).is_some() {
                        names.push(variable.name.clone());
                    } else {
                        only_in_reference.push(variable.name.clone());
                    }
                }
            }
            for variable in &actual.variables {
                if comparable(&variable.name) && reference.index_of(&variable.name).is_none() {
                    only_in_actual.push(variable.name.clone());
                }
            }
        }
    }

    let (grid, range) = aligned_samples(&reference_axis, &actual_axis)?;

    let mut signals = Vec::with_capacity(names.len());
    for name in &names {
        let reference_signal = reference
            .signal(name)
            .expect("listed signals exist in the reference");
        let actual_signal = actual
            .signal(name)
            .expect("listed signals exist in the actual run");
        if reference_signal.is_complex() != actual_signal.is_complex() {
            return Err(CompareError::KindMismatch { name: name.clone() });
        }
        let tolerance = options
            .per_signal
            .iter()
            .find(|(n, _)| n == name)
            .map_or(options.default, |(_, t)| *t);
        signals.push(compare_signal(
            &grid,
            &Samples::new(reference_signal, &reference_axis),
            &Samples::new(actual_signal, &actual_axis),
            name,
            tolerance,
        ));
    }

    Ok(Comparison {
        x_name,
        range,
        n_samples: grid.len().max(1),
        signals,
        only_in_reference,
        only_in_actual,
    })
}

/// The samples of the independent variable, ascending. `u` is the coordinate
/// interpolation works in (the variable itself or its logarithm) and `x`
/// the value as reported.
struct Axis {
    u: Vec<f64>,
    x: Vec<f64>,
    /// Whether the file wrote the variable descending, so that every signal
    /// of the plot has to be reversed to match.
    reversed: bool,
}

impl Axis {
    fn from_signal(
        signal: Signal<'_>,
        scale: XScale,
        which: &'static str,
    ) -> Result<Self, CompareError> {
        let invalid = |reason: String| CompareError::InvalidScale {
            plot: which,
            reason,
        };
        if signal.is_empty() {
            return Err(invalid("empty".to_string()));
        }
        let mut u = Vec::with_capacity(signal.len());
        let mut x = Vec::with_capacity(signal.len());
        for index in 0..signal.len() {
            let value = signal.get(index).re;
            if !value.is_finite() {
                return Err(invalid(format!("not finite at sample {index}")));
            }
            let coordinate = match scale {
                XScale::Linear => value,
                XScale::Log => {
                    if value <= 0.0 {
                        return Err(invalid(format!(
                            "{value} at sample {index}, which a logarithmic axis cannot place"
                        )));
                    }
                    value.ln()
                }
            };
            u.push(coordinate);
            x.push(value);
        }
        let reversed = u[0] > u[u.len() - 1];
        if reversed {
            u.reverse();
            x.reverse();
        }
        if u.windows(2).any(|w| w[0] >= w[1]) {
            return Err(invalid("not strictly monotonic".to_string()));
        }
        Ok(Self { u, x, reversed })
    }

    fn len(&self) -> usize {
        self.u.len()
    }

    fn first(&self) -> (f64, f64) {
        (self.u[0], self.x[0])
    }

    fn last(&self) -> (f64, f64) {
        let i = self.u.len() - 1;
        (self.u[i], self.x[i])
    }
}

/// A signal on its plot's axis, in axis order.
struct Samples<'a> {
    axis: &'a Axis,
    y: Vec<Complex>,
}

impl<'a> Samples<'a> {
    fn new(signal: Signal<'_>, axis: &'a Axis) -> Self {
        let mut y: Vec<Complex> = (0..signal.len()).map(|i| signal.get(i)).collect();
        if axis.reversed {
            y.reverse();
        }
        Self { axis, y }
    }

    /// The value at `u`, which lies within the axis range: exact on one of
    /// the signal's own samples, a straight line in between.
    fn at(&self, u: f64) -> Complex {
        let i = self.axis.u.partition_point(|&v| v < u);
        if i == 0 {
            return self.y[0];
        }
        if i == self.y.len() {
            return self.y[i - 1];
        }
        if self.axis.u[i] == u {
            return self.y[i];
        }
        let (u0, u1) = (self.axis.u[i - 1], self.axis.u[i]);
        let t = (u - u0) / (u1 - u0);
        self.y[i - 1] + (self.y[i] - self.y[i - 1]) * t
    }
}

/// The `(u, x)` pairs both plots are compared at.
type Grid = Vec<(f64, f64)>;

///
/// Two single-point plots are compared as they are. Otherwise the samples
/// are the union of both axes over their overlap, so each plot is exact on
/// its own samples and interpolated onto the other's.
fn aligned_samples(reference: &Axis, actual: &Axis) -> Result<(Grid, (f64, f64)), CompareError> {
    let range = |axis: &Axis| (axis.x[0], axis.x[axis.x.len() - 1]);
    if reference.len() == 1 && actual.len() == 1 {
        return Ok((Vec::new(), range(reference)));
    }
    if reference.len() == 1 || actual.len() == 1 {
        return Err(CompareError::CannotAlign {
            reference_points: reference.len(),
            actual_points: actual.len(),
        });
    }
    let lo = reference.first().0.max(actual.first().0);
    let hi = reference.last().0.min(actual.last().0);
    if lo > hi {
        return Err(CompareError::NoOverlap {
            reference: range(reference),
            actual: range(actual),
        });
    }
    let mut grid: Vec<(f64, f64)> = reference
        .u
        .iter()
        .zip(&reference.x)
        .chain(actual.u.iter().zip(&actual.x))
        .filter(|&(u, _)| lo <= *u && *u <= hi)
        .map(|(u, x)| (*u, *x))
        .collect();
    grid.sort_by(|p, q| p.0.total_cmp(&q.0));
    grid.dedup_by(|a, b| a.0 == b.0);
    let first = grid[0].1;
    let last = grid[grid.len() - 1].1;
    Ok((grid, (first, last)))
}

/// Per-signal statistics while the samples are folded in.
struct Stats {
    max_abs: f64,
    max_rel: f64,
    n_failed: usize,
    worst: Option<Worst>,
    /// The ratio of error to limit at `worst`.
    worst_ratio: f64,
}

fn compare_signal(
    grid: &Grid,
    reference: &Samples<'_>,
    actual: &Samples<'_>,
    name: &str,
    tol: Tolerance,
) -> SignalResult {
    let mut stats = Stats {
        max_abs: 0.0,
        max_rel: 0.0,
        n_failed: 0,
        worst: None,
        worst_ratio: 0.0,
    };
    if grid.is_empty() {
        let (u, x) = reference.axis.first();
        judge(&mut stats, tol, reference, actual, u, x);
    } else {
        for &(u, x) in grid {
            judge(&mut stats, tol, reference, actual, u, x);
        }
    }
    SignalResult {
        name: name.to_string(),
        tol,
        max_abs: stats.max_abs,
        max_rel: stats.max_rel,
        n_failed: stats.n_failed,
        worst: stats.worst,
    }
}

/// Folds one aligned sample into `stats`.
fn judge(
    stats: &mut Stats,
    tol: Tolerance,
    reference: &Samples<'_>,
    actual: &Samples<'_>,
    u: f64,
    x: f64,
) {
    let b = reference.at(u);
    let a = actual.at(u);
    let diff = (a - b).magnitude();
    let magnitude = b.magnitude();
    let limit = tol.atol + tol.rtol * magnitude;
    if !(diff.is_finite() && diff <= limit) {
        stats.n_failed += 1;
        let ratio = if diff.is_finite() && limit > 0.0 {
            diff / limit
        } else {
            f64::INFINITY
        };
        if stats.worst.is_none() || ratio > stats.worst_ratio {
            stats.worst = Some(Worst {
                x,
                abs: diff,
                limit,
            });
            stats.worst_ratio = ratio;
        }
    }
    if diff.is_nan() || diff > stats.max_abs {
        stats.max_abs = diff;
    }
    let rel = if diff.is_nan() {
        diff
    } else if magnitude > 0.0 {
        diff / magnitude
    } else if diff > 0.0 {
        f64::INFINITY
    } else {
        0.0
    };
    if rel.is_nan() || rel > stats.max_rel {
        stats.max_rel = rel;
    }
}
