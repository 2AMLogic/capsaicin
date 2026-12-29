//! One instance's parameters at its temperature and geometry: everything an
//! evaluation reads, computed once when the block is built.
//!
//! The temperature laws are eqs. 7.7 to 7.18 of the ngspice-47 manual. Where
//! the manual is silent or the oracle differs from it, the law here is the
//! one probe decks on the oracle show (`docs/diode.md`).

use super::model::{DiodeError, Instance, Model};
use crate::newton::limiting::critical_voltage;

/// CODATA 2014, the constants the oracle's diode agrees with.
const BOLTZMANN: f64 = 1.38064852e-23;
const CHARGE: f64 = 1.6021766208e-19;
const KELVIN_OFFSET: f64 = 273.15;
/// The reference temperature of the junction potential laws, kelvin.
const REFERENCE: f64 = 300.15;
/// The band gap at [`REFERENCE`], eV.
const REFERENCE_GAP: f64 = 1.1150877;
/// The permittivity of silicon dioxide, F/m.
const OXIDE: f64 = 3.9 * 8.854187817e-12;

fn thermal(kelvin: f64) -> f64 {
    BOLTZMANN * kelvin / CHARGE
}

/// A depletion capacitance: `capacitance` at zero bias, junction potential
/// `potential`, grading `grading`, linearised above `fc * potential`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Depletion {
    pub capacitance: f64,
    pub potential: f64,
    pub grading: f64,
    pub fc: f64,
}

impl Depletion {
    /// The charge and the capacitance at `v` (eqs. 7.4 and 7.5, the charge
    /// their integral from zero).
    pub fn evaluate(&self, v: f64) -> (f64, f64) {
        let Self {
            capacitance: c0,
            potential: vj,
            grading: m,
            fc,
        } = *self;
        if c0 == 0.0 {
            return (0.0, 0.0);
        }
        let knee = fc * vj;
        if v < knee {
            let arg = 1.0 - v / vj;
            let power = arg.powf(-m);
            (c0 * vj * (1.0 - arg * power) / (1.0 - m), c0 * power)
        } else {
            let f1 = vj * (1.0 - (1.0 - fc).powf(1.0 - m)) / (1.0 - m);
            let f2 = (1.0 - fc).powf(1.0 + m);
            let f3 = 1.0 - fc * (1.0 + m);
            let charge = f1 + (f3 * (v - knee) + m / (2.0 * vj) * (v * v - knee * knee)) / f2;
            (c0 * charge, c0 / f2 * (f3 + m * v / vj))
        }
    }
}

/// The DC and charge parameters of one instance.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Scaled {
    /// Bottom and sidewall saturation currents, A.
    pub is_bottom: f64,
    pub is_side: f64,
    /// `n kT/q` of the bottom and of the sidewall.
    pub vt: f64,
    pub vt_side: f64,
    /// Whether the card gives `ns`: without it the sidewall carries no
    /// breakdown current.
    pub separate_side: bool,
    /// The effective breakdown voltage, infinite without `bv`.
    pub breakdown: f64,
    /// `nbv kT/q`.
    pub vt_breakdown: f64,
    /// Knee currents, zero for none.
    pub ikf: f64,
    pub ikr: f64,
    pub ikp: f64,
    /// Series resistance, zero for none.
    pub rs: f64,
    pub bottom: Depletion,
    pub side: Depletion,
    pub tt: f64,
    /// The metal and polysilicon overlap capacitance.
    pub overlap: f64,
    /// The limiter's critical voltages.
    pub vcrit: f64,
    pub vcrit_breakdown: f64,
}

/// The junction potential and capacitance factor of `tlevc = 0`: the
/// manual's eq. 7.12 carried from [`REFERENCE`], with the value at [`REFERENCE`]
/// found by inverting it from `tnom`.
struct Potential {
    tnom: f64,
    kelvin: f64,
    gap1: f64,
    gap2: f64,
}

impl Potential {
    fn shift(&self, t: f64) -> f64 {
        let gap = 1.16 - self.gap1 * t * t / (t + self.gap2);
        -2.0 * thermal(t)
            * (1.5 * (t / REFERENCE).ln()
                + CHARGE
                    * (REFERENCE_GAP / (BOLTZMANN * (REFERENCE + REFERENCE))
                        - gap / (2.0 * BOLTZMANN * t)))
    }

    /// The potential at the instance's temperature and the factor on the
    /// capacitance.
    fn apply(&self, potential: f64, grading: f64) -> (f64, f64) {
        let reference = (potential - self.shift(self.tnom)) / (self.tnom / REFERENCE);
        let at = reference * self.kelvin / REFERENCE + self.shift(self.kelvin);
        let factor =
            |t: f64, v: f64| 1.0 + grading * (4.0e-4 * (t - REFERENCE) - (v / reference - 1.0));
        (at, factor(self.kelvin, at) / factor(self.tnom, potential))
    }
}

impl Scaled {
    pub fn new(
        model: &Model,
        instance: &Instance,
        celsius: f64,
        circuit_tnom: f64,
    ) -> Result<Self, DiodeError> {
        for (name, value) in [("temp", celsius), ("tnom", circuit_tnom)] {
            if !value.is_finite() || value <= -KELVIN_OFFSET {
                return Err(DiodeError::Invalid { name, value });
            }
        }
        if model.level() == 1.0 {
            for name in ["w", "l", "lm", "lp", "wm", "wp"] {
                if instance.get(name).is_some() {
                    return Err(DiodeError::NeedsLevel3(name));
                }
            }
        }
        let value = |name: &str, default: f64| model.value(name, default);
        // An instance parameter overrides the card's.
        let either = |name: &str, default: f64| {
            instance
                .get(name)
                .or_else(|| model.get(name))
                .unwrap_or(default)
        };

        let celsius = instance
            .get("temp")
            .unwrap_or_else(|| celsius + instance.get("dtemp").unwrap_or(0.0));
        let t = celsius + KELVIN_OFFSET;
        let tnom = value("tnom", circuit_tnom) + KELVIN_OFFSET;
        if t <= 0.0 {
            return Err(DiodeError::Invalid {
                name: "dtemp",
                value: celsius,
            });
        }
        let dt = t - tnom;
        let quadratic =
            |first: &str, second: &str| 1.0 + value(first, 0.0) * dt + value(second, 0.0) * dt * dt;

        // Geometry.
        let m = instance.get("m").unwrap_or(1.0);
        let mut area = either("area", 1.0);
        let mut pj = either("pj", 0.0);
        let (w, l) = (either("w", 0.0), either("l", 0.0));
        if w > 0.0 && l > 0.0 {
            let xw = value("xw", 0.0);
            area = (w + xw) * (l + xw);
            pj = 2.0 * (w + l + 2.0 * xw);
        }
        let area = area * m;
        let pj = pj * m;
        if !(area.is_finite() && area > 0.0) {
            return Err(DiodeError::Invalid {
                name: "area",
                value: area,
            });
        }

        // Saturation currents.
        let tlev = value("tlev", 0.0);
        let (gap1, gap2) = if tlev == 2.0 {
            (value("gap1", 7.02e-4), value("gap2", 1108.0))
        } else {
            (7.02e-4, 1108.0)
        };
        let gap = |t: f64| {
            if tlev == 2.0 {
                1.16 - gap1 * t * t / (t + gap2)
            } else {
                value("eg", 1.11)
            }
        };
        let log_factor =
            gap(tnom) / thermal(tnom) - gap(t) / thermal(t) + value("xti", 3.0) * (t / tnom).ln();
        let n = value("n", 1.0);
        let separate_side = model.get("ns").is_some();
        // The sidewall's temperature factor reads `ns`, 1 by default, even
        // where its exponent reads `n` for want of `ns`.
        let ns = value("ns", 1.0);
        let is_bottom = value("is", 1e-14) * area * (log_factor / n).exp();
        let is_side = value("jsw", 0.0) * pj * (log_factor / ns).exp();

        // Breakdown: eqs. 7.2 and algorithm 7.1, solved for the voltage at
        // which the current is `ibv`.
        let vt_unit = thermal(t);
        // `nbv` defaults to `n`.
        let vt_breakdown = value("nbv", n) * vt_unit;
        let breakdown = match model.get("bv") {
            None => f64::INFINITY,
            Some(bv) => {
                let tcv = value("tcv", 0.0);
                let bv = if tlev == 0.0 {
                    bv - tcv * dt
                } else {
                    bv * (1.0 - tcv * dt)
                };
                let saturation = is_bottom + is_side;
                // `level = 1` scales `ibv` by `m` alone, `level = 3` by the
                // whole area, `m` included.
                let scale = if model.level() == 3.0 { area } else { m };
                let current = value("ibv", 1e-3) * scale;
                if current < saturation * bv / vt_unit {
                    bv
                } else {
                    let ratio = current / saturation;
                    let mut at = bv - vt_breakdown * ratio.ln_1p();
                    for _ in 0..25 {
                        let next = bv - vt_breakdown * (ratio + 1.0 - at / vt_unit).ln();
                        let done = (next - at).abs() <= 1e-15 * bv.abs();
                        at = next;
                        if done {
                            break;
                        }
                    }
                    at
                }
            }
        };
        if breakdown.is_nan() || breakdown <= 0.0 {
            return Err(DiodeError::Invalid {
                name: "bv",
                value: breakdown,
            });
        }

        // Depletion capacitances.
        let grading_factor = quadratic("tm1", "tm2");
        let depletion = |names: [&str; 6], defaults: f64, scale: f64| {
            let [c, v, g, f, ct, pt] = names;
            // `tm1` and `tm2` scale the bottom-wall grading only.
            let factor = if g == "m" { grading_factor } else { 1.0 };
            let grading = value(g, defaults) * factor;
            let mut capacitance = value(c, 0.0) * scale;
            let mut potential = value(v, 1.0);
            if value("tlevc", 0.0) == 0.0 {
                let law = Potential {
                    tnom,
                    kelvin: t,
                    gap1,
                    gap2,
                };
                let (at, factor) = law.apply(potential, grading);
                potential = at;
                capacitance *= factor;
            } else {
                // The oracle measures this law from 300.15 K, not from tnom.
                let from_reference = t - REFERENCE;
                capacitance *= 1.0 + value(ct, 0.0) * from_reference;
                potential -= value(pt, 0.0) * from_reference;
            }
            if capacitance != 0.0 {
                for (name, x, valid) in [
                    (g, grading, (0.0..1.0).contains(&grading)),
                    (v, potential, potential > 0.0),
                    (c, capacitance, capacitance > 0.0),
                ] {
                    if !(valid && x.is_finite()) {
                        let name = match name {
                            "m" => "m",
                            "mjsw" => "mjsw",
                            "vj" => "vj",
                            "php" => "php",
                            "cjo" => "cjo",
                            _ => "cjp",
                        };
                        return Err(DiodeError::Invalid { name, value: x });
                    }
                }
            }
            Ok(Depletion {
                capacitance,
                potential,
                grading,
                fc: value(f, 0.5),
            })
        };
        let bottom = depletion(["cjo", "vj", "m", "fc", "cta", "tpb"], 0.5, area)?;
        let side = depletion(["cjp", "php", "mjsw", "fcs", "ctp", "tphp"], 0.33, pj)?;

        let rs = value("rs", 0.0) * quadratic("trs", "trs2") / area;
        let tt = value("tt", 0.0) * quadratic("ttt1", "ttt2");
        for (name, x) in [("rs", rs), ("tt", tt)] {
            if !(x.is_finite() && x >= 0.0) {
                return Err(DiodeError::Invalid { name, value: x });
            }
        }
        if !(is_bottom.is_finite() && is_bottom > 0.0 && is_side.is_finite()) {
            return Err(DiodeError::Invalid {
                name: "is",
                value: is_bottom,
            });
        }

        // Overlap capacitance. The oracle reads a thickness given on the card
        // in angstroms, and takes the default as 1e4 metres.
        let thickness = |name: &str| model.get(name).map_or(1.0e4, |x| x * 1e-10);
        let plate = |length: &str, width: &str, etch: &str| {
            let etch = value(etch, 0.0);
            (either(length, 0.0) + etch) * (either(width, 0.0) + etch)
        };
        let overlap = if model.level() == 3.0 {
            m * OXIDE
                * (plate("lm", "wm", "xm") / thickness("xom")
                    + plate("lp", "wp", "xp") / thickness("xoi"))
        } else {
            0.0
        };

        // The oracle drops a knee current below `1e-28` A on the card.
        let knee = |name: &str, scale: f64| {
            let current = value(name, 0.0);
            if current < 1e-28 {
                0.0
            } else {
                current * scale
            }
        };
        let vt = n * vt_unit;
        Ok(Self {
            is_bottom,
            is_side,
            vt,
            vt_side: if separate_side { ns } else { n } * vt_unit,
            separate_side,
            breakdown,
            vt_breakdown,
            ikf: knee("ikf", area),
            ikr: knee("ikr", area),
            ikp: knee("ikp", pj),
            rs,
            bottom,
            side,
            tt,
            overlap,
            vcrit: critical_voltage(vt, is_bottom + is_side),
            vcrit_breakdown: critical_voltage(vt_breakdown, is_bottom + is_side),
        })
    }

    /// The current through the junction at `v` and its slope, without gmin:
    /// eq. 7.1 for the bottom and the sidewall, each with its knee (eq. 7.3).
    pub fn current(&self, v: f64) -> (f64, f64) {
        let region = |saturation: f64, vt: f64| {
            if v >= -3.0 * vt {
                let exponent = (v / vt).exp();
                (saturation * (exponent - 1.0), saturation * exponent / vt)
            } else if v >= -self.breakdown {
                let cube = (3.0 * vt / (std::f64::consts::E * v)).powi(3);
                (-saturation * (1.0 + cube), 3.0 * saturation * cube / v)
            } else {
                let exponent = (-(self.breakdown + v) / self.vt_breakdown).exp();
                (
                    -saturation * exponent,
                    saturation * exponent / self.vt_breakdown,
                )
            }
        };
        let knee = |(i, g): (f64, f64), current: f64| {
            if current == 0.0 {
                return (i, g);
            }
            let s = (i.abs() / current).sqrt();
            let divisor = 1.0 + s;
            (i / divisor, g * (1.0 + 0.5 * s) / (divisor * divisor))
        };

        let forward = v >= -3.0 * self.vt;
        let bottom = region(self.is_bottom, self.vt);
        let (mut i, mut g) = if forward && v > 0.0 {
            knee(bottom, self.ikf)
        } else if forward {
            bottom
        } else {
            knee(bottom, self.ikr)
        };
        if self.is_side != 0.0 && (self.separate_side || v >= -self.breakdown) {
            let side = region(self.is_side, self.vt_side);
            let side = if v > 0.0 { knee(side, self.ikp) } else { side };
            i += side.0;
            g += side.1;
        }
        (i, g)
    }

    /// The charge across the junction at `v` and the capacitance: depletion,
    /// transit-time diffusion `tt * I` and overlap.
    pub fn charge(&self, v: f64) -> (f64, f64) {
        let (bottom, side) = (self.bottom.evaluate(v), self.side.evaluate(v));
        let mut q = bottom.0 + side.0 + self.overlap * v;
        let mut c = bottom.1 + side.1 + self.overlap;
        if self.tt != 0.0 {
            let (i, g) = self.current(v);
            q += self.tt * i;
            c += self.tt * g;
        }
        (q, c)
    }

    pub fn has_charge(&self) -> bool {
        self.bottom.capacitance != 0.0
            || self.side.capacitance != 0.0
            || self.tt != 0.0
            || self.overlap != 0.0
    }
}
