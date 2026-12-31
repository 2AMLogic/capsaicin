//! Device limiting: how far a device's control voltage may move in one
//! Newton iteration.
//!
//! The Newton iteration linearises every device at an *expansion point*
//! and solves the linearised circuit. The solution of that circuit is the
//! next iterate, but it need not be the next expansion point: for a device
//! whose current is exponential in a voltage, the tangent at the expansion
//! point is a poor guide over a large step, and the next iterate can be
//! hundreds of volts away, where the device current overflows. Device
//! limiting bounds the expansion point instead: the iterate is kept as the
//! solution vector, and the device is evaluated at a limited voltage near
//! the previous expansion point. Limiting a junction above a critical
//! voltage is SPICE's (Nagel, SPICE2, UCB/ERL M520, 1975); the forms below
//! are derived in [`junction`] and [`fet`].

use std::f64::consts::SQRT_2;

use super::block::Limiter;

const BOLTZMANN: f64 = 1.380649e-23;
const ELEMENTARY_CHARGE: f64 = 1.602176634e-19;

/// The thermal voltage `k T / q`, in volts, at `kelvin`.
pub fn thermal_voltage(kelvin: f64) -> f64 {
    BOLTZMANN * kelvin / ELEMENTARY_CHARGE
}

/// The critical voltage of a junction, `v_t ln(v_t / (sqrt(2) I_s))`: the
/// forward voltage beyond which the junction is limited, with `vt` its
/// thermal voltage and `saturation_current` its saturation current, both
/// in the junction's units of volts and amperes.
pub fn critical_voltage(vt: f64, saturation_current: f64) -> f64 {
    vt * (vt / (SQRT_2 * saturation_current)).ln()
}

/// Limits the change of a pn junction voltage in one iteration. `vnew` is
/// the junction voltage the linearised circuit proposes, `vold` the
/// voltage of the previous expansion point, `vt` the junction's thermal
/// voltage and [`vcrit`](critical_voltage) its critical voltage. The
/// result is the junction voltage to expand at.
///
/// A falling voltage is never limited: the exponential carries less
/// current there. A rising one is limited only when the proposed voltage
/// is above the critical voltage and rises by more than `2 v_t`; then the
/// new expansion point is
///
/// ```text
/// v_ref + v_t ln(1 + (v_new - v_ref) / v_t),   v_ref = max(v_old, 0)
/// ```
///
/// The tangent at `v_ref` to the exponential `I_s exp(v / v_t)` predicts
/// the current `I_s exp(v_ref / v_t) (1 + (v_new - v_ref) / v_t)` at
/// `v_new`. The limited voltage is where the exponential itself carries
/// that current, so the device is expanded where its true current agrees
/// with the current the linearised circuit asked for, instead of where
/// the tangent's slope would have put it. A junction at zero or reverse
/// bias has no useful tangent, and `v_ref` is zero there: the step from
/// zero is taken instead.
pub fn junction(vnew: f64, vold: f64, vt: f64, vcrit: f64) -> f64 {
    if vnew <= vcrit || vnew <= vold + 2.0 * vt {
        return vnew;
    }
    let reference = vold.max(0.0);
    reference + vt * (1.0 + (vnew - reference) / vt).ln()
}

/// Limits the change of the voltage of a junction that breaks down at
/// `-breakdown` volts. `forward` and `reverse` are the thermal and critical
/// voltages of the two exponentials.
///
/// Within ten breakdown thermal voltages of the breakdown voltage and below
/// zero, the current is an exponential in `x = -(v + breakdown)`, and
/// [`junction`] limits `x`; the result is that limit as a junction voltage.
/// Elsewhere the voltage is limited as a forward junction's. An infinite
/// `breakdown` is none.
pub fn breakdown_junction(
    vnew: f64,
    vold: f64,
    forward: (f64, f64),
    breakdown: f64,
    reverse: (f64, f64),
) -> f64 {
    if breakdown.is_finite() && vnew < (10.0 * reverse.0 - breakdown).min(0.0) {
        let x = -(vnew + breakdown);
        let limited = junction(x, -(vold + breakdown), reverse.0, reverse.1);
        if limited == x {
            vnew
        } else {
            -(limited + breakdown)
        }
    } else {
        junction(vnew, vold, forward.0, forward.1)
    }
}

/// Limits the change of a FET's control voltage in one iteration: the
/// gate-source voltage against the threshold voltage, or the drain-source
/// voltage against zero. `vnew` is the voltage the linearised circuit
/// proposes, `vold` the voltage of the previous expansion point and
/// `reference` the voltage the device changes character at.
///
/// With the overdrive `u = |v_old - reference|`, the voltage may move by
/// `2 u + 2 V` when both voltages are on the same side of the reference
/// and by `u + 2 V` when the step crosses it. A device that stays on, or
/// stays off, changes slowly with its control voltage; one that crosses
/// the threshold changes fastest, and takes the smaller step. The bound
/// grows with the overdrive so that a device far into a region is not
/// held back.
pub fn fet(vnew: f64, vold: f64, reference: f64) -> f64 {
    let overdrive = (vold - reference).abs();
    let crossing = (vnew >= reference) != (vold >= reference);
    let bound = if crossing {
        overdrive + 2.0
    } else {
        2.0 * overdrive + 2.0
    };
    if vnew > vold + bound {
        vold + bound
    } else if vnew < vold - bound {
        vold - bound
    } else {
        vnew
    }
}

/// Applies the `limiters` of a block of `lanes` instances to the solution's
/// terminal voltages in `present`, `[terminal][instance]`, each against
/// the expansion point `expansion`: a limited voltage replaces its entry
/// in `present`. The result says whether any limiter changed a voltage.
///
/// The junction limiters listed one after the other that rewrite the same
/// terminal are limited together: each asks for the shared terminal from
/// its own junction, and the lowest request wins, so the shared terminal
/// sits at or below every limit.
pub(crate) fn apply_limiters(
    limiters: &[Limiter],
    lanes: usize,
    present: &mut [f64],
    expansion: &[f64],
) -> bool {
    let mut limited = false;
    for together in limiters.chunk_by(Limiter::limited_with) {
        let (positive, _) = together[0].terminals();
        for lane in 0..lanes {
            let shared = present[positive * lanes + lane];
            let mut lowest = shared;
            let mut changed = false;
            for limiter in together {
                let (_, negative) = limiter.terminals();
                let present_negative = present[negative * lanes + lane];
                let new = shared - present_negative;
                let old = expansion[positive * lanes + lane] - expansion[negative * lanes + lane];
                let voltage = limiter.limit(lane, new, old);
                if voltage != new {
                    let request = present_negative + voltage;
                    // The furthest request in the direction the set
                    // limits: the lowest, or the highest at a sign of -1.
                    lowest = if changed {
                        let sign = limiter.sign(lane);
                        sign * (sign * lowest).min(sign * request)
                    } else {
                        request
                    };
                    changed = true;
                }
            }
            if changed {
                present[positive * lanes + lane] = lowest;
                limited = true;
            }
        }
    }
    limited
}
