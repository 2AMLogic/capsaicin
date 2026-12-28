//! The transient waveforms of the independent sources, and the breakpoints
//! their corners report.
//!
//! A [`Waveform`] holds every parameter resolved to a number. The
//! constructors apply the oracle's rule for an omitted parameter, measured
//! on ngspice-47 for [`transient`](super) (see `docs/transient.md`): an
//! optional parameter that is omitted or zero takes its default, and the
//! defaults of `PULSE` and `EXP` depend on `tstep` and `tstop`. See the
//! ngspice user manual (independent sources) and `tests/transient_oracle.rs`.
//!
//! ```
//! use capsaicin::transient::Waveform;
//!
//! let step = Waveform::pulse(0.0, 1.0, None, None, None, Some(100e-9), Some(200e-9), 1e-9, 500e-9)?;
//! assert_eq!(step.value(0.0), 0.0);
//! assert_eq!(step.value(0.5e-9), 0.5);
//! assert_eq!(step.value(50e-9), 1.0);
//! assert_eq!(step.next_breakpoint(0.0), Some(1e-9));
//! # Ok::<(), capsaicin::transient::TranError>(())
//! ```

use super::TranError;

use std::f64::consts::{PI, TAU};

/// The relative difference within which a time is a `PULSE` corner: a
/// decimal period does not add up exactly to a decimal time.
pub(super) const ROUNDING: f64 = 4.0 * f64::EPSILON;

/// The transient waveform of an independent source, every parameter
/// resolved to a number.
#[derive(Debug, Clone, PartialEq)]
pub enum Waveform {
    /// `PULSE(v1 v2 td tr tf pw per)`.
    #[non_exhaustive]
    Pulse {
        /// The initial value.
        v1: f64,
        /// The pulsed value.
        v2: f64,
        /// The delay.
        td: f64,
        /// The rise time.
        tr: f64,
        /// The fall time.
        tf: f64,
        /// The pulse width.
        pw: f64,
        /// The period.
        per: f64,
    },
    /// `SIN(vo va freq td theta phase)`.
    #[non_exhaustive]
    Sin {
        /// The offset.
        vo: f64,
        /// The amplitude.
        va: f64,
        /// The frequency in hertz.
        freq: f64,
        /// The delay.
        td: f64,
        /// The damping factor.
        theta: f64,
        /// The phase in degrees.
        phase_deg: f64,
    },
    /// `PWL(t1 v1 t2 v2 ...)`.
    #[non_exhaustive]
    Pwl {
        /// The corners, `(time, value)`, with nondecreasing times.
        points: Vec<(f64, f64)>,
    },
    /// `EXP(v1 v2 td1 tau1 td2 tau2)`.
    #[non_exhaustive]
    Exp {
        /// The initial value.
        v1: f64,
        /// The pulsed value.
        v2: f64,
        /// The rise delay.
        td1: f64,
        /// The rise time constant.
        tau1: f64,
        /// The fall delay.
        td2: f64,
        /// The fall time constant.
        tau2: f64,
    },
}

impl Waveform {
    /// A `PULSE`. An omitted or zero delay is `0`; an omitted or zero rise
    /// time, fall time, pulse width or period is `tstep`, `tstep`, `tstop`
    /// and `tstop`.
    ///
    /// # Errors
    ///
    /// [`TranError::BadWaveform`] for a value that is not finite or for a
    /// non-positive `tstep` or `tstop`, or negative pulse durations.
    #[allow(clippy::too_many_arguments)]
    pub fn pulse(
        v1: f64,
        v2: f64,
        td: Option<f64>,
        tr: Option<f64>,
        tf: Option<f64>,
        pw: Option<f64>,
        per: Option<f64>,
        tstep: f64,
        tstop: f64,
    ) -> Result<Self, TranError> {
        let td = td.unwrap_or_default();
        check("PULSE", "finite levels and delay", finite(&[v1, v2, td]))?;
        let tr = or_default(tr, tstep);
        let tf = or_default(tf, tstep);
        let pw = or_default(pw, tstop);
        let per = or_default(per, tstop);
        check(
            "PULSE",
            "positive finite durations",
            positive(&[tstep, tstop, tr, tf, pw, per]),
        )?;
        Ok(Self::Pulse {
            v1,
            v2,
            td,
            tr,
            tf,
            pw,
            per,
        })
    }

    /// A `SIN`. An omitted or zero frequency is `1 / tstop`; an omitted or
    /// zero delay, damping factor or phase is zero.
    ///
    /// # Errors
    ///
    /// [`TranError::BadWaveform`] for a value that is not finite or for a
    /// non-positive `tstop`.
    #[allow(clippy::too_many_arguments)]
    pub fn sin(
        vo: f64,
        va: f64,
        freq: Option<f64>,
        td: Option<f64>,
        theta: Option<f64>,
        phase_deg: Option<f64>,
        tstop: f64,
    ) -> Result<Self, TranError> {
        check("SIN", "positive finite tstop", positive(&[tstop]))?;
        let freq = or_default(freq, 1.0 / tstop);
        let td = td.unwrap_or_default();
        let theta = theta.unwrap_or_default();
        let phase_deg = phase_deg.unwrap_or_default();
        check(
            "SIN",
            "finite parameters",
            finite(&[vo, va, freq, td, theta, phase_deg]),
        )?;
        Ok(Self::Sin {
            vo,
            va,
            freq,
            td,
            theta,
            phase_deg,
        })
    }

    /// A `PWL` through `points`, `(time, value)` pairs with times that do
    /// not decrease. One point is a constant. Two points at one time are a
    /// step: the value at that time is the earlier one.
    ///
    /// # Errors
    ///
    /// [`TranError::BadWaveform`] for no points, a time that is not
    /// finite, a value that is not finite, or a time that decreases.
    pub fn pwl(points: Vec<(f64, f64)>) -> Result<Self, TranError> {
        check("PWL", "at least one point", !points.is_empty())?;
        check(
            "PWL",
            "finite corners",
            points.iter().all(|&(t, v)| t.is_finite() && v.is_finite()),
        )?;
        check(
            "PWL",
            "times that do not decrease",
            points.windows(2).all(|w| w[0].0 <= w[1].0),
        )?;
        Ok(Self::Pwl { points })
    }

    /// An `EXP`. An omitted or zero rise delay is `tstep`, an omitted or
    /// zero time constant is `tstep`, and an omitted or zero fall delay is
    /// the rise delay plus `tstep`.
    ///
    /// # Errors
    ///
    /// [`TranError::BadWaveform`] for a value that is not finite or for a
    /// non-positive `tstep` or time constant, or a fall before the rise.
    pub fn exp(
        v1: f64,
        v2: f64,
        td1: Option<f64>,
        tau1: Option<f64>,
        td2: Option<f64>,
        tau2: Option<f64>,
        tstep: f64,
    ) -> Result<Self, TranError> {
        let td1 = or_default(td1, tstep);
        let td2 = or_default(td2, td1 + tstep);
        let tau1 = or_default(tau1, tstep);
        let tau2 = or_default(tau2, tstep);
        check(
            "EXP",
            "finite levels and delays",
            finite(&[v1, v2, td1, td2]),
        )?;
        check("EXP", "ordered delays", td1 <= td2)?;
        check(
            "EXP",
            "positive finite time constants and tstep",
            positive(&[tau1, tau2, tstep]),
        )?;
        Ok(Self::Exp {
            v1,
            v2,
            td1,
            tau1,
            td2,
            tau2,
        })
    }

    /// The value at `time`.
    pub fn value(&self, time: f64) -> f64 {
        match *self {
            Waveform::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                pw,
                per,
            } => {
                if time < td {
                    return v1;
                }
                // The period that holds the time, with the boundaries that
                // `next_breakpoint` reports.
                let start = |period: f64| td + period * per;
                let period = pulse_period(time, td, per);
                // As the oracle does, the end of the first period still
                // belongs to it; every later boundary starts a period.
                let within = if period == 1.0 && time <= start(1.0) {
                    per
                } else {
                    (time - start(period)).max(0.0)
                };
                if within < tr {
                    v1 + (v2 - v1) * (within / tr)
                } else if within < tr + pw {
                    v2
                } else if within < tr + pw + tf {
                    v2 - (v2 - v1) * ((within - tr - pw) / tf)
                } else {
                    v1
                }
            }
            Waveform::Sin {
                vo,
                va,
                freq,
                td,
                theta,
                phase_deg,
            } => {
                let phase = phase_deg * (PI / 180.0);
                if time < td {
                    vo + va * phase.sin()
                } else {
                    let elapsed = time - td;
                    vo + va * (-elapsed * theta).exp() * (TAU * freq * elapsed + phase).sin()
                }
            }
            Waveform::Pwl { ref points } => pwl(points, time),
            Waveform::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => {
                if time < td1 {
                    return v1;
                }
                let rise = (v2 - v1) * (1.0 - (-(time - td1) / tau1).exp());
                if time < td2 {
                    v1 + rise
                } else {
                    v1 + rise + (v1 - v2) * (1.0 - (-(time - td2) / tau2).exp())
                }
            }
        }
    }

    /// The one-sided derivative, including at a corner where the waveform
    /// is discontinuous. At a jump this is the slope on the selected
    /// segment, with the jump itself excluded.
    pub(super) fn slope(&self, time: f64, right: bool) -> f64 {
        let started = |delay| time > delay || (right && time == delay);
        match *self {
            Self::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                pw,
                per,
            } => {
                if !started(td) {
                    return 0.0;
                }
                let mut period = pulse_period(time, td, per);
                let start = td + period * per;
                if period > 0.0 && !started(start) {
                    period -= 1.0;
                }
                // Form the bounds in the same order as next_breakpoint,
                // so even the rounded time of an edge selects its two segments.
                let [_, rise_end, fall_start, fall_end] =
                    pulse_corners(td, tr, pw, tf).map(|t| t + period * per);
                if !started(rise_end) {
                    (v2 - v1) / tr
                } else if started(fall_start) && !started(fall_end) {
                    (v1 - v2) / tf
                } else {
                    0.0
                }
            }
            Self::Sin {
                va,
                freq,
                td,
                theta,
                phase_deg,
                ..
            } => {
                if !started(td) {
                    return 0.0;
                }
                let elapsed = time - td;
                let omega = TAU * freq;
                let (sin, cos) = (omega * elapsed + phase_deg * (PI / 180.0)).sin_cos();
                va * (-elapsed * theta).exp() * (omega * cos - theta * sin)
            }
            Self::Pwl { ref points } => {
                let next = points.partition_point(|&(t, _)| started(t));
                if next == 0 || next == points.len() {
                    return 0.0;
                }
                let (t0, v0) = points[next - 1];
                let (t1, v1) = points[next];
                (v1 - v0) / (t1 - t0)
            }
            Self::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => {
                let slope = |delay, tau: f64| {
                    if started(delay) {
                        (-(time - delay) / tau).exp() / tau
                    } else {
                        0.0
                    }
                };
                (v2 - v1) * (slope(td1, tau1) - slope(td2, tau2))
            }
        }
    }

    /// The first corner of the waveform strictly after `after`: a time at
    /// which the value or its first derivative jumps. `None` when the
    /// waveform has no more corners.
    pub fn next_breakpoint(&self, after: f64) -> Option<f64> {
        match *self {
            Waveform::Pulse {
                td,
                tr,
                tf,
                pw,
                per,
                ..
            } => {
                let corners = pulse_corners(td, tr, pw, tf);
                let mut period = if after < td {
                    0.0
                } else {
                    ((after - td) / per).floor()
                };
                let later = after + after.abs() * ROUNDING;
                for _ in 0..3 {
                    if let Some(found) = corners
                        .into_iter()
                        .take_while(|&t| t < td + per)
                        .map(|t| t + period * per)
                        .find(|&t| t > later)
                    {
                        return Some(found);
                    }
                    period += 1.0;
                }
                None
            }
            Waveform::Sin { td, .. } => (td > after).then_some(td),
            Waveform::Pwl { ref points } => {
                let next = points.partition_point(|&(t, _)| t <= after);
                points.get(next).map(|&(t, _)| t)
            }
            Waveform::Exp { td1, td2, .. } => [td1, td2].into_iter().find(|&t| t > after),
        }
    }
}

fn pulse_corners(delay: f64, rise: f64, width: f64, fall: f64) -> [f64; 4] {
    let rise_end = delay + rise;
    let fall_start = rise_end + width;
    [delay, rise_end, fall_start, fall_start + fall]
}

/// Index of the pulse period, allowing for rounding at a period boundary.
fn pulse_period(time: f64, delay: f64, duration: f64) -> f64 {
    let period = ((time - delay) / duration).floor();
    if delay + (period + 1.0) * duration <= time + time.abs() * ROUNDING {
        period + 1.0
    } else {
        period
    }
}

/// The value of a piecewise-linear waveform through `points` at `time`:
/// straight lines between the corners, the first value before the first
/// corner and the last value after the last.
fn pwl(points: &[(f64, f64)], time: f64) -> f64 {
    let first = points[0];
    if time <= first.0 {
        return first.1;
    }
    let last = points[points.len() - 1];
    if time > last.0 {
        return last.1;
    }
    let k = points.partition_point(|&(t, _)| t < time);
    let (t0, v0) = points[k - 1];
    let (t1, v1) = points[k];
    v0 + (v1 - v0) * (time - t0) / (t1 - t0)
}

fn or_default(value: Option<f64>, default: f64) -> f64 {
    value.filter(|&v| v != 0.0).unwrap_or(default)
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

fn positive(values: &[f64]) -> bool {
    finite(values) && values.iter().all(|&v| v > 0.0)
}

fn check(waveform: &'static str, what: &'static str, ok: bool) -> Result<(), TranError> {
    if ok {
        Ok(())
    } else {
        Err(TranError::BadWaveform {
            waveform,
            reason: what,
        })
    }
}
