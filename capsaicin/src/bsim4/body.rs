//! The body-bias limits (2.5.8–2.5.10) and depletion lengths (2.4.4–2.4.5)
//! of the BSIM4.5 manual. The scalar channel differentiates these equations.
//! A block also evaluates them on pairs of independent channel biases.

use std::ops::{Add, Div, Mul, Sub};

use super::dc::{Body, Dc, Sized, ORACLE_CHARGE, ORACLE_EPS_SI};
use super::tangent::Tangent;

pub(super) trait BodyValue:
    Copy + From<f64> + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    fn sqrt(self) -> Self;
}

impl<const TRACK: bool> BodyValue for Tangent<TRACK> {
    fn sqrt(self) -> Self {
        self.sqrt()
    }
}

pub(super) const DEFAULT_MIN_VBC: f64 = -30.0;
const DELTA: f64 = 0.001;

/// Keep the rounding of the lower limit in the default range. It affects
/// the residual of the loaded body solve.
pub(super) fn lower_limit<V: BodyValue>(vbs: V, vbc: V) -> V {
    let lower = vbs - vbc - V::from(DELTA);
    vbc + V::from(0.5) * (lower + (lower * lower - V::from(4.0 * DELTA) * vbc).sqrt())
}

pub(super) fn upper_limit<V: BodyValue>(limited: V, limit: V) -> V {
    let upper = limit - limited - V::from(DELTA);
    limit - V::from(0.5) * (upper + (upper * upper + V::from(4.0 * DELTA) * limit).sqrt())
}

/// Depletion width and characteristic length at the effective body bias.
pub(super) fn lengths<V: BodyValue>(phis: V, effective: V, charge_density: V, coxe: V) -> [V; 2] {
    let xdep = (V::from(2.0 * ORACLE_EPS_SI) * (phis - effective) / charge_density).sqrt();
    [xdep, (V::from(ORACLE_EPS_SI) * xdep / coxe).sqrt()]
}

impl Dc {
    /// `Vbc` is limited to -3..-30 V for a negative `k2`, the card's
    /// with its stress shift, and is -30 V for a non-negative one. A
    /// `vbm` below that limit takes its place, as the oracle applies it.
    pub(super) fn vbc(&self, s: &Sized) -> f64 {
        let vbc = if s.k2 < 0.0 {
            let t = 0.5 * s.k1 / s.k2;
            (0.9 * (s.phis - t * t)).clamp(DEFAULT_MIN_VBC, -3.0)
        } else {
            DEFAULT_MIN_VBC
        };
        vbc.min(self.params.vbm)
    }

    pub(super) fn depletion_charge_density(&self) -> f64 {
        ORACLE_CHARGE * (self.params.ndep * 1.0e6)
    }

    pub(super) fn body<const TRACK: bool>(&self, s: &Sized, vbs: Tangent<TRACK>) -> Body<TRACK> {
        let vbc = self.vbc(s);
        let limited = if vbc >= DEFAULT_MIN_VBC {
            lower_limit(vbs, vbc.into())
        } else {
            // Rationalize the square-root difference. Above the limit, start
            // from Vbs so a distant Vbc cannot round away the bias steps
            // used for the body conductance.
            let half_gap = 0.5 * vbs - 0.5 * vbc - 0.5 * DELTA;
            let smoothing = -DELTA * vbc;
            let root = half_gap.hypot(Tangent::from(smoothing.sqrt()));
            if half_gap.value >= 0.0 {
                let correction = (0.5 * smoothing) / (0.5 * root + 0.5 * half_gap);
                vbs + (correction - DELTA)
            } else {
                vbc + (0.5 * smoothing) / (0.5 * root - 0.5 * half_gap)
            }
        };
        let effective = upper_limit(limited, (0.95 * s.phis).into());
        self.at_effective_body_bias(s, effective)
    }

    pub(super) fn at_effective_body_bias<const TRACK: bool>(
        &self,
        s: &Sized,
        vbs_eff: Tangent<TRACK>,
    ) -> Body<TRACK> {
        let [xdep, lt] = lengths(
            s.phis.into(),
            vbs_eff,
            self.depletion_charge_density().into(),
            self.coxe().into(),
        );
        Body { vbs_eff, xdep, lt }
    }
}
