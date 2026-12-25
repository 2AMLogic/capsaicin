//! The transient waveforms of the independent sources, and the breakpoints
//! their corners report.
//!
//! A [`Waveform`] holds every parameter resolved to a number. The
//! constructors apply the oracle's rule for an omitted parameter, measured
//! on ngspice-47 for [`transient`](super) (see `docs/transient.md`): an
//! optional parameter that is omitted or zero takes its default, and the
//! defaults of `PULSE` and `EXP` depend on `tstep` and `tstop`.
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

/// The transient waveform of an independent source, every parameter
/// resolved to a number.
#[derive(Debug, Clone, PartialEq)]
pub enum Waveform {
    /// `PULSE(v1 v2 td tr tf pw per)`.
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
    Pwl {
        /// The corners, `(time, value)`, with strictly increasing times.
        points: Vec<(f64, f64)>,
    },
    /// `EXP(v1 v2 td1 tau1 td2 tau2)`.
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
    /// non-positive `tstep` or `tstop`.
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
        check("PULSE", "tstep and tstop", tstep > 0.0 && tstop > 0.0)?;
        let or = |value: Option<f64>, default: f64, what: &'static str| {
            let value = value.unwrap_or(0.0);
            check("PULSE", what, value.is_finite())?;
            Ok(if value == 0.0 { default } else { value })
        };
        Ok(Self::Pulse {
            v1,
            v2,
            td: or(td, 0.0, "td")?,
            tr: or(tr, tstep, "tr")?,
            tf: or(tf, tstep, "tf")?,
            pw: or(pw, tstop, "pw")?,
            per: or(per, tstop, "per")?,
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
        check("SIN", "tstop", tstop > 0.0 && tstop.is_finite())?;
        let or = |value: Option<f64>, default: f64, what: &'static str| {
            let value = value.unwrap_or(0.0);
            check("SIN", what, value.is_finite())?;
            Ok(if value == 0.0 { default } else { value })
        };
        Ok(Self::Sin {
            vo,
            va,
            freq: or(freq, 1.0 / tstop, "freq")?,
            td: or(td, 0.0, "td")?,
            theta: or(theta, 0.0, "theta")?,
            phase_deg: or(phase_deg, 0.0, "phase")?,
        })
    }

    /// A `PWL` through `points`, `(time, value)` pairs with strictly
    /// increasing times.
    ///
    /// # Errors
    ///
    /// [`TranError::BadWaveform`] for fewer than two points, a time that is
    /// not finite, a value that is not finite, or a time that does not
    /// increase.
    pub fn pwl(points: Vec<(f64, f64)>) -> Result<Self, TranError> {
        check("PWL", "at least two points", points.len() >= 2)?;
        check(
            "PWL",
            "finite corners",
            points.iter().all(|&(t, v)| t.is_finite() && v.is_finite()),
        )?;
        check(
            "PWL",
            "increasing times",
            points.windows(2).all(|w| w[0].0 < w[1].0),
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
    /// non-positive `tstep`.
    pub fn exp(
        v1: f64,
        v2: f64,
        td1: Option<f64>,
        tau1: Option<f64>,
        td2: Option<f64>,
        tau2: Option<f64>,
        tstep: f64,
    ) -> Result<Self, TranError> {
        check("EXP", "tstep", tstep > 0.0 && tstep.is_finite())?;
        let or = |value: Option<f64>, default: f64, what: &'static str| {
            let value = value.unwrap_or(0.0);
            check("EXP", what, value.is_finite())?;
            Ok(if value == 0.0 { default } else { value })
        };
        let td1 = or(td1, tstep, "td1")?;
        let td2 = or(td2, td1 + tstep, "td2")?;
        Ok(Self::Exp {
            v1,
            v2,
            td1,
            tau1: or(tau1, tstep, "tau1")?,
            td2,
            tau2: or(tau2, tstep, "tau2")?,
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
                let elapsed = time - td;
                let within = if per > 0.0 {
                    match elapsed % per {
                        0.0 if elapsed > 0.0 => per,
                        within => within,
                    }
                } else {
                    elapsed
                };
                let rise = if tr > 0.0 { within / tr } else { 1.0 };
                let fall = if tf > 0.0 { (within - tr - pw) / tf } else { 1.0 };
                if within < tr {
                    v1 + (v2 - v1) * rise
                } else if within < tr + pw {
                    v2
                } else if within < tr + pw + tf {
                    v2 - (v2 - v1) * fall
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
                let corners = [td, td + tr, td + tr + pw, td + tr + pw + tf];
                if !(per > 0.0) {
                    return corners.into_iter().find(|&t| t > after);
                }
                let mut period = if after < td { 0.0 } else { ((after - td) / per).floor() };
                for _ in 0..2 {
                    if let Some(found) = corners
                        .into_iter()
                        .map(|t| t + period * per)
                        .find(|&t| t > after)
                    {
                        return Some(found);
                    }
                    period += 1.0;
                }
                None
            }
            Waveform::Sin { td, .. } => (td > after).then_some(td),
            Waveform::Pwl { ref points } => points
                .iter()
                .map(|&(t, _)| t)
                .find(|&t| t > after),
            Waveform::Exp { td1, td2, .. } => [td1, td2].into_iter().find(|&t| t > after),
        }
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
    if time >= last.0 {
        return last.1;
    }
    let k = points.partition_point(|&(t, _)| t < time);
    let (t0, v0) = points[k - 1];
    let (t1, v1) = points[k];
    v0 + (v1 - v0) * (time - t0) / (t1 - t0)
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
