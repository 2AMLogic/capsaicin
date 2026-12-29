//! One instance's parameters at its temperature and geometry: everything an
//! evaluation reads, computed once when the block is built.
//!
//! The temperature laws are eqs. 7.7 to 7.18 of the ngspice-47 manual. Where
//! the manual is silent or the oracle differs from it, the law here is the
//! one probe decks on the oracle show (`docs/diode.md`).

use super::model::{DiodeError, Instance, Model};
use crate::junction::{thermal, Depletion, Potential, KELVIN_OFFSET, REFERENCE};
use crate::newton::limiting::critical_voltage;

/// The permittivity of silicon dioxide, F/m.
const OXIDE: f64 = 3.9 * 8.854187817e-12;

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
    /// Bottom recombination current, A, and `nr kT/q`. Its generation factor
    /// reads the bottom wall's `vj` and `m` at temperature.
    pub isr: f64,
    pub vt_recombination: f64,
    /// Bottom and sidewall tunnelling currents, A, and `ntun kT/q`.
    pub tunnel_bottom: f64,
    pub tunnel_side: f64,
    pub vt_tunnel: f64,
    /// Sidewall series resistance. Zero for a sidewall that shares the
    /// bottom's junction voltage; otherwise it is a junction of its own.
    pub rsw: f64,
    pub bottom: Depletion,
    pub side: Depletion,
    pub tt: f64,
    /// The metal and polysilicon overlap capacitance.
    pub overlap: f64,
    /// The limiter's critical voltages.
    pub vcrit: f64,
    pub vcrit_breakdown: f64,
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
        // At `tlev = 2` a given `eg` is the gap at 0 K, here and in the
        // `tlevc = 0` potential law.
        let gap_at_zero = if tlev == 2.0 {
            value("eg", 1.16)
        } else {
            1.16
        };
        let gap = |t: f64| {
            if tlev == 2.0 {
                gap_at_zero - gap1 * t * t / (t + gap2)
            } else {
                value("eg", 1.11)
            }
        };
        let gap_factor = gap(tnom) / thermal(tnom) - gap(t) / thermal(t);
        let log_factor = gap_factor + value("xti", 3.0) * (t / tnom).ln();
        let n = value("n", 1.0);
        let separate_side = model.get("ns").is_some();
        // The sidewall's temperature factor reads `ns`, 1 by default, even
        // where its exponent reads `n` for want of `ns`.
        let ns = value("ns", 1.0);
        let is_bottom = value("is", 1e-14) * area * (log_factor / n).exp();
        let is_side = value("jsw", 0.0) * pj * (log_factor / ns).exp();

        // Recombination and tunnelling.
        let nr = value("nr", 2.0);
        let isr = value("isr", 0.0) * area * (log_factor / nr).exp();
        let ntun = value("ntun", 30.0);
        let tunnel_factor =
            ((value("keg", 1.0) * gap_factor + value("xtitun", 3.0) * (t / tnom).ln()) / ntun)
                .exp();
        let tunnel = |name: &str, scale: f64| {
            let current = value(name, 0.0) * scale;
            if current == 0.0 {
                0.0
            } else {
                current * tunnel_factor
            }
        };
        let tunnel_bottom = tunnel("jtun", area);
        let tunnel_side = tunnel("jtunsw", pj);
        for (name, x) in [
            ("isr", isr),
            ("jtun", tunnel_bottom),
            ("jtunsw", tunnel_side),
        ] {
            if !x.is_finite() {
                return Err(DiodeError::Invalid { name, value: x });
            }
        }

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
                    gap_at_zero,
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
        // The generation factor reads `vj` and `m` even without `cjo`, where
        // the depletion law does not check them.
        if isr != 0.0 {
            for (name, x, valid) in [
                ("vj", bottom.potential, bottom.potential > 0.0),
                ("m", bottom.grading, bottom.grading.is_finite()),
            ] {
                if !(valid && x.is_finite()) {
                    return Err(DiodeError::Invalid { name, value: x });
                }
            }
        }

        // The sidewall resistance. As in the oracle it acts only where `ns`
        // makes the sidewall a diode of its own, and a card that gives it as
        // zero there has no sidewall at all.
        let no_sidewall = separate_side && model.get("rsw") == Some(0.0);
        let rsw = if separate_side && pj > 0.0 {
            value("rsw", 0.0) * quadratic("trs", "trs2") / pj
        } else {
            0.0
        };
        if !(rsw.is_finite() && rsw >= 0.0) {
            return Err(DiodeError::Invalid {
                name: "rsw",
                value: rsw,
            });
        }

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
            is_side: if no_sidewall { 0.0 } else { is_side },
            isr,
            vt_recombination: nr * vt_unit,
            tunnel_bottom,
            tunnel_side: if no_sidewall { 0.0 } else { tunnel_side },
            vt_tunnel: ntun * vt_unit,
            rsw,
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
            side: if no_sidewall {
                Depletion {
                    capacitance: 0.0,
                    ..side
                }
            } else {
                side
            },
            tt,
            overlap,
            vcrit: critical_voltage(vt, is_bottom + is_side),
            vcrit_breakdown: critical_voltage(vt_breakdown, is_bottom + is_side),
        })
    }

    /// The ideal diode of eq. 7.1 with saturation current `saturation` and
    /// `n kT/q = vt`: current and slope.
    fn ideal(&self, v: f64, saturation: f64, vt: f64) -> (f64, f64) {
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
    }

    /// The recombination current and slope: `isr (exp(v / nr vt) - 1)` times
    /// `((1 - v / vj)^2 + 0.005)^(m/2)`, held below `-3 n vt` at its value
    /// there.
    fn recombination(&self, v: f64) -> (f64, f64) {
        if self.isr == 0.0 {
            return (0.0, 0.0);
        }
        let floor = -3.0 * self.vt;
        let at = v.max(floor);
        let (potential, grading) = (self.bottom.potential, self.bottom.grading);
        let u = 1.0 - at / potential;
        let square = u * u + 0.005;
        let factor = square.powf(0.5 * grading);
        let exponent = (at / self.vt_recombination).exp();
        let current = self.isr * (exponent - 1.0);
        let slope = if v > floor {
            let factor_slope = -grading * u / potential * factor / square;
            self.isr * exponent / self.vt_recombination * factor + current * factor_slope
        } else {
            0.0
        };
        (current * factor, slope)
    }

    /// The tunnelling current `-j (exp(-v / ntun vt) - 1)` and its slope.
    fn tunnelling(&self, v: f64, saturation: f64) -> (f64, f64) {
        if saturation == 0.0 {
            return (0.0, 0.0);
        }
        let exponent = (-v / self.vt_tunnel).exp();
        (
            -saturation * (exponent - 1.0),
            saturation * exponent / self.vt_tunnel,
        )
    }

    /// The bottom junction's current and slope at `v`: ideal, recombination
    /// and tunnelling, under the forward or reverse knee (eq. 7.3).
    pub fn bottom_current(&self, v: f64) -> (f64, f64) {
        let ideal = self.ideal(v, self.is_bottom, self.vt);
        let recombination = self.recombination(v);
        let tunnel = self.tunnelling(v, self.tunnel_bottom);
        let sum = (
            ideal.0 + recombination.0 + tunnel.0,
            ideal.1 + recombination.1 + tunnel.1,
        );
        if v < -3.0 * self.vt {
            knee(sum, self.ikr)
        } else if v > 0.0 {
            knee(sum, self.ikf)
        } else {
            sum
        }
    }

    /// The sidewall's current and slope at `v`, the voltage of its junction.
    /// Beyond breakdown the ideal part is there only on a sidewall with `ns`
    /// and without series resistance of its own.
    pub fn side_current(&self, v: f64) -> (f64, f64) {
        let breaks_down = self.separate_side && self.rsw == 0.0;
        let ideal = if self.is_side != 0.0 && (breaks_down || v >= -self.breakdown) {
            self.ideal(v, self.is_side, self.vt_side)
        } else {
            (0.0, 0.0)
        };
        let tunnel = self.tunnelling(v, self.tunnel_side);
        let sum = (ideal.0 + tunnel.0, ideal.1 + tunnel.1);
        if v > 0.0 {
            knee(sum, self.ikp)
        } else {
            sum
        }
    }

    /// The charge across the bottom junction at `v` and the capacitance:
    /// depletion, transit-time diffusion `tt * I` and overlap, and the
    /// sidewall's where it shares the junction. A sidewall behind its own
    /// resistance stores no diffusion charge.
    pub fn charge(&self, v: f64) -> (f64, f64) {
        let bottom = self.bottom.evaluate(v);
        let mut q = bottom.0 + self.overlap * v;
        let mut c = bottom.1 + self.overlap;
        let shared = self.rsw == 0.0;
        if shared {
            let side = self.side.evaluate(v);
            q += side.0;
            c += side.1;
        }
        if self.tt != 0.0 {
            let (mut i, mut g) = self.bottom_current(v);
            if shared {
                let side = self.side_current(v);
                i += side.0;
                g += side.1;
            }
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

/// High injection above the knee current `knee`, zero for none.
fn knee((i, g): (f64, f64), knee: f64) -> (f64, f64) {
    if knee == 0.0 {
        return (i, g);
    }
    let s = (i.abs() / knee).sqrt();
    let divisor = 1.0 + s;
    (i / divisor, g * (1.0 + 0.5 * s) / (divisor * divisor))
}
