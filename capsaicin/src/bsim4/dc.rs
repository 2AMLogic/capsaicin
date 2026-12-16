//! The BSIM4 DC core, so far its threshold voltage.
//!
//! Written from the equations of the BSIM4.5.0 manual (BSIM Group, UC
//! Berkeley, 2005; `docs/sources.md`, row "BSIM4.5.0 manual"). Each
//! function names the equation it implements. The equations are those of an
//! n-channel device with its source at ground; [`Dc::vth`] applies a
//! p-channel card by negating the voltages, and interchanges drain and
//! source when `Vds` is reversed, as the oracle does.
//!
//! The drain current, the conductances and the body currents are not part
//! of this increment (#120): they were not held to the oracle, so no public
//! entry point returns them. A card or instance that needs a feature the
//! oracle decks do not yet cover gets [`Unsupported`], not a number.

use super::params::{Instance, Params, Polarity};

/// Elementary charge, in coulomb (SI 2019).
pub const Q: f64 = 1.602176634e-19;
/// Boltzmann constant, in joule per kelvin.
pub const K_B: f64 = 1.380649e-23;
/// Vacuum permittivity, in farad per metre.
pub const EPS0: f64 = 8.8541878128e-12;
/// Permittivity of silicon, in farad per metre.
pub const EPS_SI: f64 = 11.7 * EPS0;
/// Celsius to kelvin.
pub const KELVIN: f64 = 273.15;

/// A feature of the card or the instance that the threshold voltage here is
/// not yet held to the oracle for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub &'static str);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "BSIM4 threshold voltage: {} is not supported yet",
            self.0
        )
    }
}

impl std::error::Error for Unsupported {}

/// A BSIM4 model card at one temperature, ready to evaluate instances.
#[derive(Clone, Debug)]
pub struct Dc {
    pub params: Params,
    pub polarity: Polarity,
    /// The temperature of evaluation, in kelvin.
    pub temp_k: f64,
}

/// The quantities that depend on the instance geometry and the temperature
/// but not on the bias: section 1.3 and the doping terms of 2.2 and 2.4.
struct Sized {
    leff: f64,
    weff: f64,
    weffp: f64,
    phis: f64,
    sqrt_phis: f64,
    vbi: f64,
    /// `type · vth0`: the threshold of the equivalent n-channel device.
    vth0: f64,
}

impl Params {
    /// `toxm`, the oxide thickness `k1` and `k2` were extracted at; a card
    /// that omits it uses `toxe`.
    pub fn toxm(&self) -> f64 {
        if self.toxm == 0.0 {
            self.toxe
        } else {
            self.toxm
        }
    }
}

impl Dc {
    pub fn new(params: Params, polarity: Polarity, temp_c: f64) -> Self {
        Self {
            params,
            polarity,
            temp_k: temp_c + KELVIN,
        }
    }

    /// Thermal voltage at the temperature of evaluation.
    pub fn vt(&self) -> f64 {
        K_B * self.temp_k / Q
    }

    /// The gate capacitance per unit area the DC core uses (section 1.1).
    pub fn coxe(&self) -> f64 {
        let p = &self.params;
        (p.epsrox * EPS0) / p.toxe
    }

    fn vt_nom(&self) -> f64 {
        K_B * (self.params.tnom + KELVIN) / Q
    }

    /// The threshold voltage (2.5.5) of the instance at the terminal
    /// voltages `vds`, `vgs`, `vbs` (source at ground, each in volts as
    /// applied). The result is the magnitude, positive for either polarity,
    /// as the oracle's `@m[vth]` reports it.
    pub fn vth(&self, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> Result<f64, Unsupported> {
        self.check(inst)?;
        let sign = match self.polarity {
            Polarity::Nmos => 1.0,
            Polarity::Pmos => -1.0,
        };
        let (mut vds, mut vgs, mut vbs) = (sign * vds, sign * vgs, sign * vbs);
        if vds < 0.0 {
            // Reverse operation: the drain acts as the source.
            vgs -= vds;
            vbs -= vds;
            vds = -vds;
        }
        Ok(self.vth_n(inst, vds, vgs, vbs))
    }

    /// What the oracle decks do not reach is refused, not approximated.
    fn check(&self, inst: &Instance) -> Result<(), Unsupported> {
        let p = &self.params;
        if p.tempmod != 0 {
            return Err(Unsupported("tempmod other than 0"));
        }
        if !p.k1_given || !p.k2_given {
            return Err(Unsupported("a card that omits k1 or k2"));
        }
        if p.vfb_given && !p.vth0_given {
            return Err(Unsupported("a card that gives vfb but omits vth0"));
        }
        if (p.dvt0 > 0.0 && p.dvt1 == 0.0) || (p.dvt0w > 0.0 && p.dvt1w == 0.0) {
            // The shift is infinite; the oracle's value there is not held.
            return Err(Unsupported("dvt0 or dvt0w above 0 with dvt1 or dvt1w at 0"));
        }
        if p.dvtp0 != 0.0 {
            return Err(Unsupported("the drain-induced threshold shift dvtp0"));
        }
        if inst.delvto != 0.0 {
            return Err(Unsupported("delvto"));
        }
        if inst.dtemp != 0.0 {
            return Err(Unsupported("dtemp"));
        }
        if self.stress_active(inst) && (p.kvth0 != 0.0 || p.stk2 != 0.0 || p.steta0 != 0.0) {
            return Err(Unsupported(
                "the stress shift of the threshold (chapter 13)",
            ));
        }
        Ok(())
    }

    /// The stress model applies only when the instance gives `sa` and `sb`
    /// (and `sd` for several fingers); otherwise it shifts nothing.
    fn stress_active(&self, inst: &Instance) -> bool {
        inst.sa > 0.0 && inst.sb > 0.0 && (inst.nf <= 1.0 || inst.sd > 0.0)
    }

    /// The effective channel length and width (1.3.1 to 1.3.9) and the
    /// quantities derived from the doping (2.2.7, 2.4.2). The drawn size is
    /// reduced by `lint` and `wint` with their length and width terms; `dlc`
    /// and `dwc` belong to the charge model.
    fn size(&self, inst: &Instance) -> Sized {
        let p = &self.params;
        // The cards write dopings in cm⁻³; the equations are in metres.
        let ndep = p.ndep * 1.0e6;
        let nsd = p.nsd * 1.0e6;
        let nf = inst.nf.max(1.0);
        let le = inst.l + p.xl;
        let we = inst.w / nf + p.xw;

        // (1.3.5) to (1.3.8)
        let (l_lln, w_lwn) = (le.powf(p.lln), we.powf(p.lwn));
        let dl = p.lint + p.ll / l_lln + p.lw / w_lwn + p.lwl / (l_lln * w_lwn);
        let (l_wln, w_wwn) = (le.powf(p.wln), we.powf(p.wwn));
        let dwp = p.wint + p.wl / l_wln + p.ww / w_wwn + p.wwl / (l_wln * w_wwn);
        let leff = (le - 2.0 * dl).max(1e-9);
        let weffp = (we - 2.0 * dwp).max(1e-9);
        let weff = weffp;

        // (2.2.7), (2.4.2): the surface potential and the built-in voltage
        // are both nominal-temperature quantities.
        let tnom = p.tnom + KELVIN;
        let ni = intrinsic(tnom);
        let phis = 0.4 + self.vt_nom() * (ndep / ni).ln() + p.phin;
        let vbi = self.vt_nom() * (ndep * nsd / (ni * ni)).ln();

        Sized {
            leff,
            weff,
            weffp,
            phis,
            sqrt_phis: phis.sqrt(),
            vbi,
            vth0: self.sign() * p.vth0,
        }
    }

    fn sign(&self) -> f64 {
        match self.polarity {
            Polarity::Nmos => 1.0,
            Polarity::Pmos => -1.0,
        }
    }

    fn vth_n(&self, inst: &Instance, vds: f64, _vgs: f64, vbs: f64) -> f64 {
        let p = &self.params;
        let ndep = p.ndep * 1.0e6;
        let s = self.size(inst);
        let epsox = p.epsrox * EPS0;

        // ---- (2.5.8) to (2.5.10): the body bias seen by the model.
        let k1ox = p.k1 * p.toxe / p.toxm();
        let k2ox = p.k2 * p.toxe / p.toxm();
        let delta1 = 0.001;
        // `Vbc` is limited to -3..-30 V for a negative `k2`, and is -30 V
        // for a non-negative one.
        let vbc = if p.k2 < 0.0 {
            let t = 0.5 * p.k1 / p.k2;
            (0.9 * (s.phis - t * t)).clamp(-30.0, -3.0)
        } else {
            -30.0
        };
        let vbs_eff = if vbs < vbc {
            let t = vbs - vbc - delta1;
            vbc + 0.5 * (t + (t * t - 4.0 * delta1 * vbc).sqrt())
        } else if vbs > 0.0 {
            let t0 = 0.95 * s.phis;
            let t1 = t0 - vbs - delta1;
            t0 - 0.5 * (t1 + (t1 * t1 + 4.0 * delta1 * t0).sqrt())
        } else {
            vbs
        };

        // (2.4.5), (2.4.13): depletion widths.
        let phis_m_vbs = s.phis - vbs_eff;
        let xdep = (2.0 * EPS_SI * phis_m_vbs / (Q * ndep)).sqrt();
        let xdep0 = (2.0 * EPS_SI * s.phis / (Q * ndep)).sqrt();
        // (2.4.4), (2.4.9), (2.4.12), (2.5.4): characteristic lengths.
        let lt0 = (EPS_SI * p.toxe * xdep0 / epsox).sqrt();
        let lt = (EPS_SI * p.toxe * xdep / epsox).sqrt() * body_scale(p.dvt2 * vbs_eff);
        let ltw = (EPS_SI * p.toxe * xdep / epsox).sqrt() * body_scale(p.dvt2w * vbs_eff);

        // ---- (2.5.5): threshold voltage.
        let lpeb = (1.0 + p.lpeb / s.leff).sqrt();
        let lpe0 = (1.0 + p.lpe0 / s.leff).sqrt();
        let mut vth = s.vth0 + (k1ox * phis_m_vbs.sqrt() - p.k1 * s.sqrt_phis) * lpeb
            - k2ox * vbs_eff
            + k1ox * (lpe0 - 1.0) * s.sqrt_phis
            + (p.k3 + p.k3b * vbs_eff) * (p.toxe / (s.weffp + p.w0)) * s.phis;
        // (2.4.7), (2.4.8), (2.5.3): short-channel and narrow-width effects.
        // Each term is skipped unless its coefficient is positive, as the
        // oracle does: a card with `dvt0w = 0` and `dvt1w = 0` (most of
        // gf180mcu's `nfet_03v3` bins) would otherwise divide 0 by 0.
        let theta_scw = if p.dvt0w > 0.0 {
            0.5 * p.dvt0w / (cosh_bounded(p.dvt1w * s.weff * s.leff / ltw) - 1.0)
        } else {
            0.0
        };
        let theta_sce = if p.dvt0 > 0.0 {
            0.5 * p.dvt0 / (cosh_bounded(p.dvt1 * s.leff / lt) - 1.0)
        } else {
            0.0
        };
        vth -= (theta_scw + theta_sce) * (s.vbi - s.phis);
        // (2.4.10), (2.4.11): DIBL.
        let theta_dibl = 0.5 / (cosh_bounded(p.dsub * s.leff / lt0) - 1.0);
        vth -= (p.eta0 + p.etab * vbs_eff) * theta_dibl * vds;
        // (12.1): the temperature dependence.
        let tnom = p.tnom + KELVIN;
        vth += (p.kt1 + p.kt1l / s.leff + p.kt2 * vbs_eff) * (self.temp_k / tnom - 1.0);
        vth
    }
}

/// The body-bias factor `1 + T` of `lt` and `ltw`, limited as the manual
/// limits it below `T = -0.5`.
fn body_scale(t: f64) -> f64 {
    if t >= -0.5 {
        1.0 + t
    } else {
        (1.0 + 3.0 * t) / (3.0 + 8.0 * t)
    }
}

/// `cosh(x)` that stays finite for the large arguments a long device gives.
fn cosh_bounded(x: f64) -> f64 {
    if x > 300.0 {
        1.0e300
    } else {
        x.cosh()
    }
}

/// The intrinsic carrier concentration of silicon at `t` kelvin, in m⁻³
/// (12.7.3, 12.7.4).
fn intrinsic(t: f64) -> f64 {
    let eg = 1.16 - 7.02e-4 * t.powi(2) / (t + 1108.0);
    let vt = K_B * t / Q;
    1.45e16 * (t / 300.15).powf(1.5) * (21.5565981 - eg / (2.0 * vt)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_oracle_decks_do_not_reach_is_refused() {
        let mut p = Params::with_polarity(Polarity::Nmos);
        p.set("k1", 0.275);
        p.set("k2", 0.0);
        let dc = Dc::new(p.clone(), Polarity::Nmos, 27.0);
        let inst = Instance::default();
        assert!(dc.vth(&inst, 1.0, 1.0, 0.0).is_ok());
        let shifted = Instance {
            delvto: 0.01,
            ..Instance::default()
        };
        assert!(dc.vth(&shifted, 1.0, 1.0, 0.0).is_err());
        let mut q = p.clone();
        q.set("dvtp0", 1e-7);
        assert!(Dc::new(q, Polarity::Nmos, 27.0)
            .vth(&inst, 1.0, 1.0, 0.0)
            .is_err());
        // vfb without vth0 is refused; with both given vth0 wins.
        let mut vfb = p.clone();
        vfb.set("vfb", -0.9);
        assert!(Dc::new(vfb.clone(), Polarity::Nmos, 27.0)
            .vth(&inst, 1.0, 1.0, 0.0)
            .is_err());
        vfb.set("vth0", 0.3);
        assert!(Dc::new(vfb, Polarity::Nmos, 27.0)
            .vth(&inst, 1.0, 1.0, 0.0)
            .is_ok());
        // dvt1 = dvt1w = 0 with dvt0 = dvt0w = 0 is a number, not a NaN.
        let mut z = p.clone();
        for n in ["dvt0", "dvt1", "dvt0w", "dvt1w"] {
            z.set(n, 0.0);
        }
        let v = Dc::new(z, Polarity::Nmos, 27.0)
            .vth(&inst, 1.0, 1.0, 0.0)
            .unwrap();
        assert!(v.is_finite());
        let mut derived = Params::with_polarity(Polarity::Nmos);
        derived.set("k2", 0.0);
        assert!(Dc::new(derived, Polarity::Nmos, 27.0)
            .vth(&inst, 1.0, 1.0, 0.0)
            .is_err());
    }
}
