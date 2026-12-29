//! One instance's parameters at its temperature and size: everything an
//! evaluation reads, computed once when the block is built.
//!
//! The laws, and which of them probe decks on the oracle settled, are
//! written out in `docs/bjt.md`.

use super::model::{BjtError, Instance, Model, Polarity};
use crate::newton::limiting::critical_voltage;

/// CODATA 2014, the constants the oracle's junctions agree with.
const BOLTZMANN: f64 = 1.38064852e-23;
const CHARGE: f64 = 1.6021766208e-19;
const KELVIN_OFFSET: f64 = 273.15;
/// The reference temperature of the junction potential laws, kelvin.
const REFERENCE: f64 = 300.15;
/// The band gap at [`REFERENCE`], eV.
const REFERENCE_GAP: f64 = 1.1150877;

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
    /// The charge and the capacitance at `v`, the charge the integral of the
    /// capacitance from zero.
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

/// The parameters of one instance. A current, voltage or time the card
/// leaves unlimited is zero here.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Scaled {
    /// The instance's multiplier, which `gmin` takes too.
    pub m: f64,
    /// Saturation currents: transport, B-E and B-C leakage, substrate.
    pub is: f64,
    /// The transport current's saturation current in reverse, scaled by the
    /// base-collector area.
    pub is_reverse: f64,
    pub ise: f64,
    pub isc: f64,
    pub iss: f64,
    /// `n kT/q` of the forward, reverse, leakage and substrate junctions.
    pub vf: f64,
    pub vr: f64,
    pub ve: f64,
    pub vc: f64,
    pub vs: f64,
    pub bf: f64,
    pub br: f64,
    /// Inverse Early voltages and knee currents.
    pub inverse_vaf: f64,
    pub inverse_var: f64,
    pub inverse_ikf: f64,
    pub inverse_ikr: f64,
    pub nkf: f64,
    pub rb: f64,
    pub rbm: f64,
    pub irb: f64,
    pub re: f64,
    pub rc: f64,
    pub be: Depletion,
    /// The part of the B-C capacitance at the internal base, and the rest.
    pub bc: Depletion,
    pub bx: Depletion,
    pub substrate: Depletion,
    pub tf: f64,
    pub xtf: f64,
    /// `1 / (1.44 vtf)`.
    pub inverse_vtf: f64,
    pub itf: f64,
    pub tr: f64,
    pub vcrit_be: f64,
    pub vcrit_bc: f64,
    pub vcrit_substrate: f64,
}

/// The junction potential and capacitance factor of `tlevc = 0`, carried
/// from [`REFERENCE`], with the value at [`REFERENCE`] found by inverting the
/// law from `tnom`. The diode of the oracle follows the same law.
struct Potential {
    tnom: f64,
    kelvin: f64,
}

impl Potential {
    fn shift(t: f64) -> f64 {
        let gap = 1.16 - 7.02e-4 * t * t / (t + 1108.0);
        -2.0 * thermal(t)
            * (1.5 * (t / REFERENCE).ln()
                + CHARGE
                    * (REFERENCE_GAP / (BOLTZMANN * (REFERENCE + REFERENCE))
                        - gap / (2.0 * BOLTZMANN * t)))
    }

    /// The potential at the instance's temperature and the factor on the
    /// capacitance.
    fn apply(&self, potential: f64, grading: f64) -> (f64, f64) {
        let reference = (potential - Self::shift(self.tnom)) / (self.tnom / REFERENCE);
        let at = reference * self.kelvin / REFERENCE + Self::shift(self.kelvin);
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
    ) -> Result<Self, BjtError> {
        for (name, value) in [("temp", celsius), ("tnom", circuit_tnom)] {
            if !value.is_finite() || value <= -KELVIN_OFFSET {
                return Err(BjtError::Invalid { name, value });
            }
        }
        let value = |name: &str, default: f64| model.value(name, default);
        let celsius = instance
            .get("temp")
            .unwrap_or_else(|| celsius + instance.get("dtemp").unwrap_or(0.0));
        let t = celsius + KELVIN_OFFSET;
        if !(t.is_finite() && t > 0.0) {
            return Err(BjtError::Invalid {
                name: "dtemp",
                value: celsius,
            });
        }
        let tnom = value("tnom", circuit_tnom) + KELVIN_OFFSET;
        let dt = t - tnom;
        let poly =
            |first: &str, second: &str| 1.0 + value(first, 0.0) * dt + value(second, 0.0) * dt * dt;

        // Size. `m` multiplies every area.
        let m = instance.get("m").unwrap_or(1.0);
        let area = instance.get("area").unwrap_or(1.0);
        let areab = instance.get("areab").unwrap_or(area) * m;
        let areac = instance.get("areac").unwrap_or(area) * m;
        let emitter = area;
        let area = area * m;
        let vertical = model.vertical();
        let (base_collector, substrate_area) = if vertical {
            (areab, areac)
        } else {
            (areac, areab)
        };

        // Saturation currents and betas.
        let ratio = t / tnom;
        let log_factor =
            (ratio - 1.0) * value("eg", 1.11) / thermal(t) + value("xti", 3.0) * ratio.ln();
        let beta_factor = ratio.powf(value("xtb", 0.0));
        let nf = value("nf", 1.0) * poly("tnf1", "tnf2");
        let nr = value("nr", 1.0) * poly("tnr1", "tnr2");
        let ne = value("ne", 1.5) * poly("tne1", "tne2");
        let nc = value("nc", 2.0) * poly("tnc1", "tnc2");
        let ns = value("ns", 1.0) * poly("tns1", "tns2");
        // The exponent reads the card's emission coefficient, without its
        // temperature coefficients.
        let leakage = |name: &str, n: f64, size: f64| {
            value(name, 0.0) * size * (log_factor / n).exp() / beta_factor
        };
        let is = value("is", 1e-16) * area * log_factor.exp();
        // The oracle scales the reverse transport current by the emitter
        // area and the base-collector area both (`docs/bjt.md`).
        let is_reverse = value("is", 1e-16) * emitter * base_collector * log_factor.exp();
        let ise = leakage("ise", value("ne", 1.5), area);
        let isc = leakage("isc", value("nc", 2.0), base_collector);
        // The substrate current follows the transport current's law: neither
        // `ns` nor `xtb` enters it.
        let iss = value("iss", 0.0) * area * log_factor.exp();
        // A coefficient on the card, even a zero one, replaces the `xtb` law
        // for its beta. The leakage currents keep `xtb`.
        let beta = |name: &str, default: f64, first: &str, second: &str| {
            let law = if model.get(first).is_some() || model.get(second).is_some() {
                poly(first, second)
            } else {
                beta_factor
            };
            value(name, default) * law
        };
        let bf = beta("bf", 100.0, "tbf1", "tbf2");
        let br = beta("br", 1.0, "tbr1", "tbr2");

        // Zero means unlimited for the Early voltages and knee currents.
        let inverse = |x: f64| if x == 0.0 { 0.0 } else { 1.0 / x };
        let inverse_vaf = inverse(value("vaf", 0.0) * poly("tvaf1", "tvaf2"));
        let inverse_var = inverse(value("var", 0.0) * poly("tvar1", "tvar2"));
        let inverse_ikf = inverse(value("ikf", 0.0) * area * poly("tikf1", "tikf2"));
        let inverse_ikr = inverse(value("ikr", 0.0) * area * poly("tikr1", "tikr2"));

        // Resistances.
        let rb_card = value("rb", 0.0);
        let rb = rb_card / area * poly("trb1", "trb2");
        let rbm = value("rbm", rb_card) / area * poly("trm1", "trm2");
        let irb = value("irb", 0.0) * area * poly("tirb1", "tirb2");
        let re = value("re", 0.0) / area * poly("tre1", "tre2");
        let rc = value("rc", 0.0) / area * poly("trc1", "trc2");

        // Depletion capacitances.
        let tlevc = value("tlevc", 0.0);
        let fc = value("fc", 0.5);
        type Names = [&'static str; 7];
        let depletion = |[c, v, g, ct, pt, g1, g2]: Names, size: f64, fc: f64| {
            let grading = value(g, 0.33) * poly(g1, g2);
            let mut capacitance = value(c, 0.0) * size;
            let mut potential = value(v, 0.75);
            if tlevc == 0.0 {
                let (at, factor) = Potential { tnom, kelvin: t }.apply(potential, grading);
                potential = at;
                capacitance *= factor;
            } else {
                capacitance *= 1.0 + value(ct, 0.0) * dt;
                potential -= value(pt, 0.0) * dt;
            }
            if capacitance != 0.0 {
                for (name, x, valid) in [
                    (g, grading, (0.0..1.0).contains(&grading)),
                    (v, potential, potential > 0.0),
                    (c, capacitance, capacitance > 0.0),
                ] {
                    if !(valid && x.is_finite()) {
                        return Err(BjtError::Invalid { name, value: x });
                    }
                }
            }
            Ok(Depletion {
                capacitance,
                potential,
                grading,
                fc,
            })
        };
        let be = depletion(
            ["cje", "vje", "mje", "cte", "tvje", "tmje1", "tmje2"],
            area,
            fc,
        )?;
        let collector = depletion(
            ["cjc", "vjc", "mjc", "ctc", "tvjc", "tmjc1", "tmjc2"],
            base_collector,
            fc,
        )?;
        // The substrate capacitance is linear from zero bias on.
        let substrate = depletion(
            ["cjs", "vjs", "mjs", "cts", "tvjs", "tmjs1", "tmjs2"],
            substrate_area,
            0.0,
        )?;
        let xcjc = value("xcjc", 1.0);
        let part = |share: f64| Depletion {
            capacitance: collector.capacitance * share,
            ..collector
        };

        let tf = value("tf", 0.0) * poly("ttf1", "ttf2");
        let tr = value("tr", 0.0) * poly("ttr1", "ttr2");
        let itf = value("itf", 0.0) * area * poly("titf1", "titf2");

        let vt = thermal(t);
        let vcrit = |v: f64, saturation: f64| {
            if saturation > 0.0 {
                critical_voltage(v, saturation)
            } else {
                f64::INFINITY
            }
        };
        let scaled = Self {
            m,
            is,
            is_reverse,
            ise,
            isc,
            iss,
            vf: nf * vt,
            vr: nr * vt,
            ve: ne * vt,
            vc: nc * vt,
            vs: ns * vt,
            bf,
            br,
            inverse_vaf,
            inverse_var,
            inverse_ikf,
            inverse_ikr,
            nkf: value("nkf", 0.5),
            rb,
            rbm,
            irb,
            re,
            rc,
            be,
            bc: part(xcjc),
            bx: part(1.0 - xcjc),
            substrate,
            tf,
            xtf: value("xtf", 0.0),
            inverse_vtf: inverse(1.44 * value("vtf", 0.0)),
            itf,
            tr,
            vcrit_be: vcrit(nf * vt, is),
            vcrit_bc: vcrit(nr * vt, is_reverse),
            vcrit_substrate: vcrit(ns * vt, iss),
        };
        scaled.check()?;
        Ok(scaled)
    }

    /// Refuses what temperature or size scaling took out of range.
    fn check(&self) -> Result<(), BjtError> {
        let positive = [
            ("is", self.is),
            ("is", self.is_reverse),
            ("m", self.m),
            ("nf", self.vf),
            ("nr", self.vr),
            ("ne", self.ve),
            ("nc", self.vc),
            ("ns", self.vs),
        ];
        let nonnegative = [
            ("ise", self.ise),
            ("isc", self.isc),
            ("iss", self.iss),
            ("bf", self.bf),
            ("br", self.br),
            ("vaf", self.inverse_vaf),
            ("var", self.inverse_var),
            ("ikf", self.inverse_ikf),
            ("ikr", self.inverse_ikr),
            ("rb", self.rb),
            ("rbm", self.rbm),
            ("irb", self.irb),
            ("re", self.re),
            ("rc", self.rc),
            ("tf", self.tf),
            ("tr", self.tr),
            ("itf", self.itf),
        ];
        for (name, value) in positive {
            if !(value.is_finite() && value > 0.0) {
                return Err(BjtError::Invalid { name, value });
            }
        }
        for (name, value) in nonnegative {
            if !(value.is_finite() && value >= 0.0) {
                return Err(BjtError::Invalid { name, value });
            }
        }
        // A minimum base resistance without a zero-bias one is not defined.
        if self.rb == 0.0 && self.rbm != 0.0 {
            return Err(BjtError::Invalid {
                name: "rbm",
                value: self.rbm,
            });
        }
        Ok(())
    }

    pub fn has_charge(&self) -> bool {
        [self.be, self.bc, self.bx, self.substrate]
            .iter()
            .any(|d| d.capacitance != 0.0)
            || self.tf != 0.0
            || self.tr != 0.0
    }
}

/// The sign that carries a junction voltage of the model to node voltages.
pub(super) fn sign(polarity: Polarity) -> f64 {
    match polarity {
        Polarity::Npn => 1.0,
        Polarity::Pnp => -1.0,
    }
}
