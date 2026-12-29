//! The Gummel-Poon equations of one transistor in the junction voltages of
//! an `npn`; a `pnp` reads them with every voltage, current and charge
//! negated. Every value comes with its analytic derivatives.

use std::f64::consts::E;

use super::scaled::Scaled;

/// A value and its slopes with respect to `vbe` and `vbc`.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Pair {
    pub value: f64,
    pub be: f64,
    pub bc: f64,
}

/// A junction current and its slope: the exponential above `-3 vt`, and
/// below it the cubic that meets it in value and slope and tends to
/// `-saturation`.
pub(super) fn junction(v: f64, saturation: f64, vt: f64) -> (f64, f64) {
    if saturation == 0.0 {
        (0.0, 0.0)
    } else if v >= -3.0 * vt {
        let exponent = (v / vt).exp();
        (saturation * (exponent - 1.0), saturation * exponent / vt)
    } else {
        let cube = (3.0 * vt / (E * v)).powi(3);
        (-saturation * (1.0 + cube), 3.0 * saturation * cube / v)
    }
}

/// What the DC currents and the charges share.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Transport {
    /// The ideal forward and reverse currents and their slopes.
    pub forward: (f64, f64),
    pub reverse: (f64, f64),
    /// The normalised base charge.
    pub qb: Pair,
}

/// The least value of `1 - vbc/vaf - vbe/var`, the denominator of the Early
/// effect. It is reached only past an Early voltage, where no iterate should
/// stay; the floor keeps the base charge positive there.
const EARLY_FLOOR: f64 = 1e-4;

impl Scaled {
    pub(super) fn transport(&self, vbe: f64, vbc: f64) -> Transport {
        let forward = junction(vbe, self.is, self.vf);
        let reverse = junction(vbc, self.is_reverse, self.vr);
        let early = 1.0 - vbc * self.inverse_vaf - vbe * self.inverse_var;
        let q1 = if early > EARLY_FLOOR {
            let q1 = 1.0 / early;
            Pair {
                value: q1,
                be: q1 * q1 * self.inverse_var,
                bc: q1 * q1 * self.inverse_vaf,
            }
        } else {
            Pair {
                value: 1.0 / EARLY_FLOOR,
                be: 0.0,
                bc: 0.0,
            }
        };
        let q2 = Pair {
            value: forward.0 * self.inverse_ikf + reverse.0 * self.inverse_ikr,
            be: forward.1 * self.inverse_ikf,
            bc: reverse.1 * self.inverse_ikr,
        };
        // `s = (1 + 4 q2)^nkf` and its slope with respect to `q2`.
        let argument = 1.0 + 4.0 * q2.value;
        let (s, slope) = if argument <= 0.0 {
            (0.0, 0.0)
        } else if self.nkf == 0.5 {
            let s = argument.sqrt();
            (s, 2.0 / s)
        } else {
            let s = argument.powf(self.nkf);
            (s, 4.0 * self.nkf * s / argument)
        };
        let half = 0.5 * (1.0 + s);
        let qb = Pair {
            value: q1.value * half,
            be: q1.be * half + 0.5 * q1.value * slope * q2.be,
            bc: q1.bc * half + 0.5 * q1.value * slope * q2.bc,
        };
        Transport {
            forward,
            reverse,
            qb,
        }
    }

    /// The collector and base currents into the internal nodes, and the
    /// base resistance's conductance, zero without one.
    pub(super) fn currents(&self, vbe: f64, vbc: f64, gmin: f64) -> (Pair, Pair, Pair) {
        let Transport {
            forward,
            reverse,
            qb,
        } = self.transport(vbe, vbc);
        let gmin = gmin * self.m;
        let leak_e = junction(vbe, self.ise, self.ve);
        let leak_c = junction(vbc, self.isc, self.vc);
        // The base currents: ideal, leakage and `gmin`.
        let (ibe, gbe) = if self.bf > 0.0 {
            (forward.0 / self.bf, forward.1 / self.bf)
        } else {
            (0.0, 0.0)
        };
        let (ibe, gbe) = (ibe + leak_e.0 + gmin * vbe, gbe + leak_e.1 + gmin);
        let (ibc, gbc) = if self.br > 0.0 {
            (reverse.0 / self.br, reverse.1 / self.br)
        } else {
            (0.0, 0.0)
        };
        let (ibc, gbc) = (ibc + leak_c.0 + gmin * vbc, gbc + leak_c.1 + gmin);
        let transfer = (forward.0 - reverse.0) / qb.value;
        let ic = Pair {
            value: transfer - ibc,
            be: (forward.1 - transfer * qb.be) / qb.value,
            bc: (-reverse.1 - transfer * qb.bc) / qb.value - gbc,
        };
        let ib = Pair {
            value: ibe + ibc,
            be: gbe,
            bc: gbc,
        };
        (ic, ib, self.base_conductance(ib, qb))
    }

    /// `1 / rbb`, where `rbb` runs from `rb` at low current to `rbm`: by the
    /// base charge without `irb`, and by the base current with it.
    fn base_conductance(&self, ib: Pair, qb: Pair) -> Pair {
        if self.rb == 0.0 {
            return Pair::default();
        }
        let span = self.rb - self.rbm;
        let (r, be, bc) = if self.irb == 0.0 {
            let r = self.rbm + span / qb.value;
            let slope = -span / (qb.value * qb.value);
            (r, slope * qb.be, slope * qb.bc)
        } else {
            let (h, dh) = crowding(ib.value / self.irb);
            let slope = span * dh / self.irb;
            (self.rbm + span * h, slope * ib.be, slope * ib.bc)
        };
        let g = 1.0 / r;
        Pair {
            value: g,
            be: -g * g * be,
            bc: -g * g * bc,
        }
    }

    /// The charge of the B-E junction: depletion and forward transit time.
    pub(super) fn charge_be(&self, vbe: f64, vbc: f64) -> Pair {
        let (q, c) = self.be.evaluate(vbe);
        let mut charge = Pair {
            value: q,
            be: c,
            bc: 0.0,
        };
        if self.tf == 0.0 {
            return charge;
        }
        let Transport { forward, qb, .. } = self.transport(vbe, vbc);
        // `x = tf factor i_f`, the factor `1 + xtf (i_f/(i_f+itf))^2
        // exp(vbc/(1.44 vtf))` in forward bias.
        let (mut x, mut x_be, mut x_bc) = (forward.0, forward.1, 0.0);
        if self.xtf != 0.0 && vbe > 0.0 {
            let exponent = (vbc * self.inverse_vtf).min(100.0);
            let scale = self.xtf * exponent.exp();
            let (fraction, slope) = if self.itf == 0.0 {
                (1.0, 0.0)
            } else {
                let total = forward.0 + self.itf;
                (forward.0 / total, self.itf * forward.1 / (total * total))
            };
            let extra = scale * fraction * fraction;
            x = forward.0 * (1.0 + extra);
            x_be = forward.1 * (1.0 + extra) + forward.0 * scale * 2.0 * fraction * slope;
            if vbc * self.inverse_vtf < 100.0 {
                x_bc = forward.0 * extra * self.inverse_vtf;
            }
        }
        let diffusion = self.tf * x / qb.value;
        charge.value += diffusion;
        charge.be += (self.tf * x_be - diffusion * qb.be) / qb.value;
        charge.bc += (self.tf * x_bc - diffusion * qb.bc) / qb.value;
        charge
    }

    /// The charge of the internal B-C junction and its capacitance:
    /// depletion and reverse transit time.
    pub(super) fn charge_bc(&self, vbc: f64) -> (f64, f64) {
        let (mut q, mut c) = self.bc.evaluate(vbc);
        if self.tr != 0.0 {
            let (i, g) = junction(vbc, self.is_reverse, self.vr);
            q += self.tr * i;
            c += self.tr * g;
        }
        (q, c)
    }
}

/// The fraction of `rb - rbm` left at a base current of `x irb`, and its
/// slope: `3 (tan z - z) / (z tan^2 z)` with
/// `z = (sqrt(1 + 14.59025 x) - 1) / (2.4317 sqrt(x))`, `x` no less
/// than `1e-9`.
pub(super) fn crowding(x: f64) -> (f64, f64) {
    let clamped = x.max(1e-9);
    // `144 / pi^2` and `24 / pi^2` as the SPICE literature prints them, which
    // the oracle agrees with and the exact values do not.
    let k = 14.59025;
    let c = 2.4317;
    let root = (1.0 + k * clamped).sqrt();
    let sqrt = clamped.sqrt();
    // `root - 1` written so that a small `x` does not cancel.
    let numerator = k * clamped / (root + 1.0);
    let z = numerator / (c * sqrt);
    let dz = z * (k / (2.0 * root * numerator) - 0.5 / clamped);
    let (h, dh) = if z < 0.05 {
        // The Taylor series, where `tan z - z` would cancel.
        let z2 = z * z;
        (
            1.0 - 4.0 / 15.0 * z2 - 4.0 / 105.0 * z2 * z2,
            -8.0 / 15.0 * z - 16.0 / 105.0 * z * z2,
        )
    } else {
        let tan = z.tan();
        let sec2 = 1.0 + tan * tan;
        let h = 3.0 * (tan - z) / (z * tan * tan);
        let dh = 3.0 / (z * tan * tan) * (sec2 - 1.0) - h * (1.0 / z + 2.0 * sec2 / tan);
        (h, dh)
    };
    (h, if x > 1e-9 { dh * dz } else { 0.0 })
}
