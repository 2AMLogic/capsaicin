//! The frequency grids of an `.ac` card, as the oracle lays them out.
//!
//! The rules below were measured by running the pinned oracle (ngspice-47)
//! on cards with stop frequencies on and off the grid;
//! `tests/ac_decks/grid-*.sp` holds the cases and `tests/ac_oracle.rs`
//! compares every one.

use std::fmt;

/// The relative tolerance of the oracle's default options, which an `oct`
/// grid applies to its stop frequency.
const RELTOL: f64 = 1e-3;

/// The most points a grid may have.
pub const MAX_POINTS: usize = 10_000_000;

/// How the points of a grid are spaced.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Spacing {
    /// `points` per decade, logarithmically.
    Decade,
    /// `points` per octave, logarithmically.
    Octave,
    /// `points` in all, linearly.
    Linear,
}

/// The frequencies of one AC sweep: `.ac dec|oct|lin points start stop`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrequencyGrid {
    /// The spacing.
    pub spacing: Spacing,
    /// Points per decade or per octave, or the number of points of a linear
    /// grid.
    pub points: usize,
    /// The first frequency, in hertz.
    pub start: f64,
    /// The stop frequency, in hertz.
    pub stop: f64,
}

impl FrequencyGrid {
    /// The frequencies, in hertz, ascending. The first is always `start`.
    ///
    /// - `dec`: `floor(points * log10(stop / start))` equal ratios that end
    ///   on `stop`, so the spacing is wider than asked when `stop` is not on
    ///   the grid.
    /// - `oct`: the ratio `r = 2^(1 / points)` is kept, and a point is taken
    ///   while it is at most `stop * (1 + 1e-3 r)`, so the last point can
    ///   lie below `stop` or slightly above it.
    /// - `lin`: `points` equally spaced frequencies from `start` to `stop`.
    ///   As in the oracle, a grid of two points holds `start` alone.
    ///
    /// A `stop` equal to `start` gives one point, except on an `oct` grid of
    /// so many points that the tolerance above spans one step.
    ///
    /// # Errors
    ///
    /// [`GridError`] for no points, a frequency that is not finite, a `stop`
    /// below `start`, a logarithmic grid from zero or below, a linear grid
    /// from below zero, and a grid of more than [`MAX_POINTS`]. The oracle
    /// replaces several of these with defaults and a warning; here they are
    /// refused.
    pub fn frequencies(&self) -> Result<Vec<f64>, GridError> {
        let &Self {
            spacing,
            points,
            start,
            stop,
        } = self;
        if points == 0 {
            return Err(GridError::NoPoints);
        }
        if !start.is_finite() || !stop.is_finite() {
            return Err(GridError::NotFinite);
        }
        if stop < start {
            return Err(GridError::StopBelowStart);
        }
        let logarithmic = spacing != Spacing::Linear;
        if start < 0.0 || (logarithmic && start == 0.0) {
            return Err(GridError::StartNotPositive);
        }
        match spacing {
            Spacing::Linear => {
                if points <= 2 || stop == start {
                    return Ok(vec![start]);
                }
                check_count(points as f64)?;
                let step = (stop - start) / (points - 1) as f64;
                let mut all: Vec<f64> = (0..points).map(|i| start + step * i as f64).collect();
                all[points - 1] = stop;
                Ok(all)
            }
            Spacing::Decade => {
                let decades = stop.log10() - start.log10();
                let ratio = stop / start;
                // The quotient gives whole decades exactly; the difference of
                // logarithms covers a quotient beyond the range of `f64`.
                let decades = if ratio.is_finite() {
                    ratio.log10()
                } else {
                    decades
                };
                let intervals = (points as f64 * decades).floor();
                check_count(intervals + 1.0)?;
                let intervals = intervals as usize;
                if intervals == 0 {
                    return Ok(vec![start]);
                }
                let step = decades / intervals as f64;
                let mut all: Vec<f64> = (0..=intervals)
                    .map(|i| start * 10f64.powf(step * i as f64))
                    .collect();
                all[intervals] = stop;
                Ok(all)
            }
            Spacing::Octave => {
                let ratio = (1.0 / points as f64).exp2();
                let limit = stop + stop * RELTOL * ratio;
                check_count(points as f64 * (limit.log2() - start.log2()) + 1.0)?;
                let mut all = vec![start];
                loop {
                    let next = start * (all.len() as f64 / points as f64).exp2();
                    if next > limit || !next.is_finite() {
                        return Ok(all);
                    }
                    all.push(next);
                }
            }
        }
    }
}

fn check_count(points: f64) -> Result<(), GridError> {
    if points <= MAX_POINTS as f64 {
        Ok(())
    } else {
        Err(GridError::TooManyPoints)
    }
}

/// A frequency grid that cannot be laid out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GridError {
    /// The number of points is zero.
    NoPoints,
    /// The start or the stop frequency is not finite.
    NotFinite,
    /// The stop frequency is below the start frequency.
    StopBelowStart,
    /// The start frequency is negative, or zero on a logarithmic grid.
    StartNotPositive,
    /// The grid has more than [`MAX_POINTS`] points.
    TooManyPoints,
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPoints => write!(f, "a frequency grid needs at least one point"),
            Self::NotFinite => write!(f, "the start and stop frequencies must be finite"),
            Self::StopBelowStart => write!(f, "the stop frequency is below the start frequency"),
            Self::StartNotPositive => write!(
                f,
                "the start frequency must be above zero (at least zero on a linear grid)"
            ),
            Self::TooManyPoints => write!(f, "the grid has more than {MAX_POINTS} points"),
        }
    }
}

impl std::error::Error for GridError {}
