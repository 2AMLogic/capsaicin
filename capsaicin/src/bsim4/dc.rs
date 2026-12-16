//! The BSIM4 DC core: threshold voltage, channel charge, bulk-charge
//! effect, mobility, source/drain resistance, saturation voltage, the
//! single-equation drain current with its output-conductance terms, and
//! the body currents of impact ionisation and gate-induced leakage.
//!
//! Written from the equations of the BSIM4.5.0 manual (BSIM Group, UC
//! Berkeley, 2005; `docs/sources.md`, row "BSIM4.5.0 manual"). Each
//! function names the equation it implements. The voltages are those of an
//! n-channel device with its source at ground; [`Dc::evaluate`] applies a
//! p-channel card by negating them and the currents.
//!
//! The conductances are the exact derivatives of the implemented current,
//! carried through the equations by [`Dual`] (`dual.rs`), so what is
//! compared with the oracle is one expression and not two.

use super::dual::{self, Dual, BS, DS, GS};
use super::params::{Instance, Params, Polarity, RdsMod};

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

/// The terminal index of a MOSFET card's terminals, `d g s b`.
pub const D: usize = 0;
pub const G: usize = 1;
pub const S: usize = 2;
pub const B: usize = 3;

/// The terminal currents and conductances of one device at one bias.
///
/// Currents flow into the device. `g[i][j]` is `∂I_i/∂V_j` with the
/// terminals in the order drain, gate, source, bulk (`d g s b`), the
/// order of a SPICE MOSFET card and of the oracle's tables.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DcPoint {
    pub i: [f64; 4],
    pub g: [[f64; 4]; 4],
    /// The threshold voltage the model used (2.5.5), in volts as applied.
    pub vth: f64,
}

/// A BSIM4 model card at one temperature, ready to evaluate instances.
#[derive(Clone, Debug)]
pub struct Dc {
    pub params: Params,
    pub polarity: Polarity,
    /// The temperature of evaluation, in kelvin.
    pub temp_k: f64,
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

    /// Evaluates the instance at the terminal voltages `vds`, `vgs`, `vbs`
    /// (source at ground), each in volts as applied.
    pub fn evaluate(&self, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> DcPoint {
        let sign = match self.polarity {
            Polarity::Nmos => 1.0,
            Polarity::Pmos => -1.0,
        };
        let r = self.evaluate_n(inst, sign * vds, sign * vgs, sign * vbs);
        let mut out = DcPoint {
            vth: sign * r.vth.v,
            ..Default::default()
        };
        let m = inst.m;
        for (k, cur) in [r.id, r.ig, r.is_, r.ib].into_iter().enumerate() {
            out.i[k] = sign * m * cur.v;
            // Partials with respect to (gs, ds, bs) of the n-channel
            // currents; the p-channel negation leaves each slope unchanged.
            let dgs = cur.d[GS];
            let dds = cur.d[DS];
            let dbs = cur.d[BS];
            out.g[k] = [m * dds, m * dgs, -m * (dds + dgs + dbs), m * dbs];
        }
        out
    }
}

/// The n-channel branch currents of one evaluation, with derivatives.
#[derive(Clone, Copy, Debug, Default)]
struct Currents {
    id: Dual,
    ig: Dual,
    is_: Dual,
    ib: Dual,
    vth: Dual,
}

/// The quantities that depend on the instance geometry and the temperature
/// but not on the bias: section 1.3, the doping terms of sections 2.2 and
/// 2.4, the stress model of chapter 13 and the temperature mapping of
/// chapter 12.
#[derive(Clone, Debug)]
pub struct Sized {
    pub leff: f64,
    pub weff: f64,
    pub weffp: f64,
    pub weffcj: f64,
    pub nf: f64,
    pub phis: f64,
    pub sqrt_phis: f64,
    pub vbi: f64,
    pub vfb: f64,
    pub vth0: f64,
    pub k1: f64,
    pub k2: f64,
    pub eta0: f64,
    pub u0: f64,
    pub vsat: f64,
    pub ua: f64,
    pub ub: f64,
    pub uc: f64,
    pub voff: f64,
    pub rdsw: f64,
    pub rdw: f64,
    pub rsw: f64,
    /// `Kstress_u0`, and the stress ratio `(1 + K ρ) / (1 + K ρref)` of
    /// (13.1.4) and (13.1.5) for `K = 1` (mobility).
    pub stress_ratio: f64,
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

    pub fn rdsmod(&self) -> RdsMod {
        if self.rdsmod == 1 {
            RdsMod::External
        } else {
            RdsMod::Internal
        }
    }
}

impl Dc {
    /// The gate capacitance per unit area the DC core uses (section 1.1).
    pub fn coxe(&self) -> f64 {
        let p = &self.params;
        (p.epsrox * EPS0) / p.toxe
    }

    fn vt_nom(&self) -> f64 {
        K_B * (self.params.tnom + KELVIN) / Q
    }

    /// The effective channel length and width (1.3.1 to 1.3.9) and the
    /// quantities derived from the doping (2.2.7, 2.4.2), the stress model
    /// (chapter 13) and the temperature (chapter 12).
    pub fn size(&self, inst: &Instance) -> Sized {
        let p = &self.params;
        // The cards write dopings in cm⁻³; the equations are in metres.
        let ndep = p.ndep * 1.0e6;
        let nsd = p.nsd * 1.0e6;
        let tnom = p.tnom + KELVIN;
        let temp_ratio = self.temp_k / tnom - 1.0;
        let nf = inst.nf.max(1.0);
        let le = inst.l + p.xl;
        let we = inst.w / nf + p.xw;

        // (1.3.5) to (1.3.8)
        let dl = p.dlc + (p.ll + p.lw / we + p.lwl / (le * we)) / le.powf(p.lln);
        let dw = p.dwc + (p.wl + p.ww / we + p.wwl / (le * we)) / we.powf(p.wwn);
        let dwp = p.dwpc + (p.wlp + p.wwp / we + p.wwlp / (le * we)) / we.powf(p.wwn);
        let dwj = p.dwjc + p.dwj / we.powf(p.wwn);
        let leff = (le - 2.0 * dl).max(1e-9);
        let weff = (we - 2.0 * dw).max(1e-9);
        let weffp = (we - 2.0 * dwp).max(1e-9);
        let weffcj = (we - 2.0 * dwj).max(1e-9);

        // (2.2.7): surface potential, with the temperature dependence of
        // section 12.1 for `tempmod` 0.
        let ni = intrinsic(self.temp_k);
        let mut phis = 0.4 + self.vt_nom() * (ndep / intrinsic(tnom)).ln() + p.phin;
        phis += (p.kt1 + p.kt1l / leff) * temp_ratio;
        phis = phis.max(0.1);
        let vbi = self.vt() * (ndep * nsd / (ni * ni)).ln();

        // (2.2.8) to (2.2.12): the body-effect coefficients a card that
        // writes them does not need derived.
        let sqrt_phis = phis.sqrt();
        let coxe = self.coxe();
        let gamma1 = (2.0 * Q * EPS_SI * p.ndep).sqrt() / coxe;
        let gamma2 = (2.0 * Q * EPS_SI * p.nsub * 1.0e6).sqrt() / coxe;
        let vbx = phis - Q * ndep * p.xt * p.xt / (2.0 * EPS_SI);
        let k2_derived = (gamma1 - gamma2) * ((phis - vbx).sqrt() - sqrt_phis)
            / (2.0 * sqrt_phis * ((phis - p.vbm).sqrt() - sqrt_phis) + p.vbm);
        let k2_base = if p.k2_given { p.k2 } else { k2_derived };
        let k1_base = if p.k1_given {
            p.k1
        } else {
            gamma1 - 2.0 * k2_base * (phis - p.vbm).sqrt()
        };

        // Stress (chapter 13): (13.1.3) and its reference distances.
        let (inv_sa, inv_sb) = stress_inverses(inst, leff, nf);
        let inv_saref = 1.0 / (p.saref + 0.5 * leff);
        let inv_sbref = 1.0 / (p.sbref + 0.5 * leff);
        let ldrawn = inst.l + p.xl;
        let wdrawn = inst.w / nf + p.xw + p.wlod;
        let area = ldrawn * wdrawn;
        let kstress_vth0 = 1.0 + p.lkvth0 / ldrawn + p.wkvth0 / wdrawn + p.pkvth0 / area;
        let kstress_u0 =
            (1.0 + p.lku0 / ldrawn + p.wku0 / wdrawn + p.pku0 / area) * (1.0 + p.tku0 * temp_ratio);
        let d_inv = inv_sa + inv_sb - inv_saref - inv_sbref;
        // (13.1.6) to (13.1.8)
        let vth0 = p.vth0 + inst.delvto + p.kvth0 / kstress_vth0 * d_inv;
        let k2 = k2_base + p.stk2 / kstress_vth0 * d_inv;
        let eta0 = p.eta0 + p.steta0 / kstress_vth0 * d_inv;
        let rho = p.ku0 * kstress_u0 * (inv_sa + inv_sb);
        let rho_ref = p.ku0 * kstress_u0 * (inv_saref + inv_sbref);
        let stress_ratio = (1.0 + rho) / (1.0 + rho_ref);

        // Temperature (chapter 12): mobility (12.2), saturation velocity
        // (12.3) and resistance (12.4) for `tempmod` 0.
        let ratio = self.temp_k / tnom;
        let u0 = p.u0 * ratio.powf(p.ute);
        let ua = p.ua + p.ua1 * temp_ratio;
        let ub = p.ub + p.ub1 * temp_ratio;
        let uc = p.uc + p.uc1 * temp_ratio;
        let vsat = p.vsat - p.at_ * temp_ratio;
        let voff = p.voff + p.tvoff * temp_ratio;
        let r_factor = 1.0 + p.prt * temp_ratio;

        Sized {
            leff,
            weff,
            weffp,
            weffcj,
            nf,
            phis,
            sqrt_phis: phis.sqrt(),
            vbi,
            vfb: 0.0,
            vth0,
            k1: k1_base,
            k2,
            eta0,
            u0,
            vsat,
            ua,
            ub,
            uc,
            voff,
            rdsw: p.rdsw * r_factor,
            rdw: p.rdw * r_factor,
            rsw: p.rsw * r_factor,
            stress_ratio,
        }
    }

    fn evaluate_n(&self, inst: &Instance, vds: f64, vgs: f64, vbs: f64) -> Currents {
        let p = &self.params;
        let ndep = p.ndep * 1.0e6;
        let s = self.size(inst);
        let vt = self.vt();
        let coxe = self.coxe();
        let epsox = p.epsrox * EPS0;

        let vgs = Dual::var(vgs, GS);
        let vds = Dual::var(vds, DS);
        let vbs = Dual::var(vbs, BS);
        let c = Dual::c;

        // ---- (2.5.8) to (2.5.10): the body bias seen by the model.
        let k1ox = s.k1 * p.toxe / p.toxm();
        let k2ox = s.k2 * p.toxe / p.toxm();
        let delta1 = 0.001;
        let vbc = c(if s.k2.abs() > 1e-30 {
            0.9 * (s.phis - (s.k1 / (2.0 * s.k2)).powi(2))
        } else {
            -1.0e30
        });
        let vbs_eff = if vbs.v < vbc.v {
            let t: Dual = vbs - vbc - delta1;
            vbc + 0.5 * (t + (t.powi(2) + 4.0 * delta1 * vbc).sqrt())
        } else if vbs.v > 0.0 {
            let t0 = 0.95 * s.phis;
            let t1 = c(t0) - vbs - delta1;
            c(t0) - 0.5 * (t1 + (t1.powi(2) + 4.0 * delta1 * t0).sqrt())
        } else {
            vbs
        };

        // (2.4.5), (2.4.13): depletion widths.
        let phis_m_vbs = s.phis - vbs_eff;
        let xdep = (2.0 * EPS_SI * phis_m_vbs / (Q * ndep)).sqrt();
        let xdep0 = (2.0 * EPS_SI * s.phis / (Q * ndep)).sqrt();
        // (2.4.4), (2.4.9), (2.4.12), (2.5.4): characteristic lengths.
        let lt0 = (EPS_SI * p.toxe * xdep0 / epsox).sqrt();
        let lt = (EPS_SI * p.toxe * xdep / epsox).sqrt() * (1.0 + p.dvt2 * vbs_eff);
        let ltw = (EPS_SI * p.toxe * xdep / epsox).sqrt() * (1.0 + p.dvt2w * vbs_eff);

        // ---- (3.2.3): the subthreshold swing parameter n.
        let cosh_dvt1 = cosh_bounded(p.dvt1 * s.leff / lt);
        let theta_dvt1 = s.leff / (cosh_dvt1 - 1.0);
        let cdsc_term =
            (c(p.cdsc) + p.cdscd * vds + p.cdscb * vbs_eff).max(Dual::ZERO) * theta_dvt1.sqrt();
        let cdep = EPS_SI / xdep;
        let n = 1.0 + p.nfactor * (cdep + cdsc_term) / coxe + p.cit / coxe;
        let nvt = n * vt;

        // ---- (2.5.5): threshold voltage.
        let lpeb = (1.0 + p.lpeb / s.leff).sqrt();
        let lpe0 = (1.0 + p.lpe0 / s.leff).sqrt();
        let mut vth = c(s.vth0) + (k1ox * phis_m_vbs.sqrt() - k1ox * s.sqrt_phis) * lpeb
            - k2ox * vbs_eff
            + k1ox * (lpe0 - 1.0) * s.sqrt_phis
            + (c(p.k3) + p.k3b * vbs_eff) * (p.toxe / (s.weffp + p.w0)) * s.phis;
        // (2.4.7), (2.4.8), (2.5.3): short-channel and narrow-width effects.
        let theta_scw = 0.5 * p.dvt0w / (cosh_bounded(p.dvt1w * s.leff / ltw) - 1.0);
        let theta_sce = 0.5 * p.dvt0 / (cosh_dvt1 - 1.0);
        vth = vth - (theta_scw + theta_sce) * (c(s.vbi) - c(s.phis));
        // (2.4.10), (2.4.11): DIBL.
        let theta_dibl = 0.5 / (cosh_bounded_f64(p.dsub * s.leff / lt0) - 1.0);
        vth = vth - (c(s.eta0) + p.etab * vbs_eff) * theta_dibl * vds;
        // (2.3.3a): drain-induced threshold shift by the pocket implant.
        vth = vth - nvt * (s.leff / (s.leff + p.dvtp0 * (1.0 + (-p.dvtp1 * vds).exp()))).ln();

        // ---- (1.2.3) to (1.2.6): poly-silicon gate depletion.
        let vfb = if p.vfb_given {
            p.vfb
        } else {
            // (2.1.4), with the pocket term of (2.5.5) at Vbs = 0.
            s.vth0
                - s.phis
                - k1ox * s.sqrt_phis
                - k1ox * (lpe0 - 1.0) * s.sqrt_phis
                - p.k3 * (p.toxe / (s.weffp + p.w0)) * s.phis
        };
        let mut vgse = vgs;
        if p.ngate > 1.0e18 {
            let t0 = vgs - vfb - s.phis;
            if t0.v > 0.0 {
                let t1 = Q * EPS_SI * p.ngate * 1.0e6 * p.toxe * p.toxe / epsox;
                let vpoly = t1 * ((1.0 + 2.0 * t0 / t1).sqrt() - 1.0);
                vgse = vgs - vpoly;
            }
        }

        // ---- (3.1.6a): the effective gate overdrive.
        let mstar = 0.5 + p.minv.atan() / std::f64::consts::PI;
        let voffp = s.voff + p.voffl / s.leff;
        let d = vgse - vth;
        let exp_term = (-((1.0 - mstar) * d - voffp) / nvt).exp();
        let denom = mstar + n * coxe * (2.0 * Q * ndep * EPS_SI / (2.0 * s.phis)).sqrt() * exp_term;
        let vgsteff = nvt * dual::ln1p(dual::bounded_exp(d / nvt, 700.0)) / denom;
        let vgsteff = if vgsteff.v < 0.0 { Dual::ZERO } else { vgsteff };

        // ---- (5.1.1), (5.1.2): bulk charge effect.
        let fdoping = lpeb * k1ox / (2.0 * phis_m_vbs.sqrt()) + k2ox
            - p.k3b * p.toxe * s.phis / (s.weffp + p.w0);
        let xj_xdep = (p.xj * xdep).sqrt();
        let den = s.leff + 2.0 * xj_xdep;
        let abulk0 = 1.0
            + fdoping * (c(p.a0) * s.leff / den) / (1.0 - p.ags * vgsteff)
                * (s.leff / den
                    + (c(s.weffp) + p.b1)
                        / ((1.0 + p.keta * vbs_eff) * (c(s.weffp) + p.b1 + 2.0 * xj_xdep)));
        let abulk = abulk0.min(c(10.0));

        // ---- (5.2.4), (5.2.7): mobility, `mobmod` 0, with the stress of
        // (13.1.4).
        let feff = 1.0 - p.up * (-s.leff / p.lp).exp();
        let vgte2 = vgsteff + 2.0 * vth;
        let den = 1.0
            + (c(s.ua) + s.uc * vbs_eff) * vgte2 / p.toxe
            + s.ub * (vgte2 / p.toxe).powi(2)
            + p.ud * (vth * p.toxe * p.toxe / vgte2);
        let mueff = c(s.u0 * feff) / den * s.stress_ratio;

        // ---- (5.3.1) or (5.3.2), (5.3.3): source/drain resistance.
        let prwg_term = 1.0 / (1.0 + p.prwg * vgsteff);
        let (rds_total, _rds_ext) = match p.rdsmod() {
            RdsMod::Internal => {
                let r =
                    c(p.rdswmin + s.rdsw / (1.0e6 * s.weffcj)) / (p.prwb * phis_m_vbs + prwg_term);
                (r, Dual::ZERO)
            }
            RdsMod::External => {
                let scale = 1.0e6 * s.weffcj * s.nf;
                let rd = c(p.rdwmin + s.rdw * scale)
                    / (-p.prwb * (vds - vbs) + 1.0 / (1.0 + p.prwg * (vgse - vds - c(p.vfbsd))));
                let rs = c(p.rswmin + s.rsw * scale)
                    / (-p.prwb * vbs + 1.0 / (1.0 + p.prwg * (vgse - c(p.vfbsd))));
                (rd + rs, rd)
            }
        };

        // ---- (5.5.2): saturation field, with the stress of (13.1.5).
        let vsat = c(s.vsat * s.stress_ratio);
        let esat = 2.0 * vsat / mueff;

        // ---- (5.6.1) or (5.6.2a) to (5.6.2e): saturation voltage.
        let vgte2vt = vgsteff + 2.0 * vt;
        let lambda = c(p.a1) * vgsteff + p.a2;
        let mut vdsat = if rds_total.v > 0.0 && lambda.v != 0.0 {
            let a = abulk.powi(2) * s.weff * vsat * coxe * rds_total + abulk * (lambda.inv() - 1.0);
            let b = -((vgte2vt * lambda.inv())
                + abulk * esat * s.leff
                + 3.0 * abulk * vgte2vt * s.weff * vsat * coxe * rds_total);
            let c_ = vgte2vt * (esat * s.leff + 2.0 * vgte2vt * s.weff * vsat * coxe * rds_total);
            let disc = (b.powi(2) - 4.0 * a * c_).max(Dual::ZERO);
            (-b - disc.sqrt()) / (2.0 * a)
        } else {
            esat * s.leff * vgte2vt / (abulk * esat * s.leff + vgte2vt)
        };
        // The manual's floor: `Vdsat` is at least `3 vt` and at least
        // one tenth of `Vds`... kept finite where `Vgsteff` vanishes.
        vdsat = vdsat.max(c(3.0 * vt));

        // ---- (5.6.3): effective drain voltage.
        let delta = c(p.delta);
        let t = vdsat - vds - delta;
        let vdeff = vdsat - 0.5 * (t + (t.powi(2) + 4.0 * delta * vdsat).sqrt());

        // ---- (5.4.5): the current without series resistance.
        let idso = c(s.weff) * mueff * coxe * vgsteff * (1.0 - abulk * vdeff / vgte2vt)
            / (s.leff * (1.0 + vdeff / (esat * s.leff)));

        // ---- (5.7.5), (5.7.6), (5.7.7): channel-length modulation.
        let litl = (EPS_SI * p.toxe * p.xj / epsox).sqrt();
        let f = 1.0 / (1.0 + p.fprout * s.leff / vgte2vt);
        let vds_m_vdsat = (vds - vdsat).max(c(1.0e-3));
        let cclm = (1.0 / (p.pclm * esat * s.leff * litl))
            * f
            * (1.0 + p.pvag * vgsteff / (esat * vdsat))
            * (1.0 + rds_total * idso * s.leff * vdsat / (vdeff * vds_m_vdsat));
        let vaclm = cclm * vds_m_vdsat;

        // ---- (5.7.9), (5.7.10): DIBL in the saturation region.
        let theta_rout = p.pdiblc1
            / (p.drout * s.leff * (2.0 * cosh_bounded_f64(s.leff / lt0) - 2.0))
            + p.pdiblc2;
        let vadibl = (vgte2vt / (theta_rout * (1.0 + p.pdiblcb * vbs_eff)))
            * (1.0 - abulk * vdsat / (abulk * vdsat + vgte2vt))
            * (1.0 + p.pvag * vgsteff / (esat * s.leff));

        // ---- (5.7.15): DITS.
        let vadits =
            (1.0 / p.pdits) * f * (1.0 + (1.0 + p.pditsl * s.leff) * (p.pditsd * vds).exp());

        // ---- (5.7.14): substrate-current-induced body effect.
        let vascbe = (p.pscbe1 * litl / s.leff) * (p.pscbe2 * litl / vds_m_vdsat).exp();

        // ---- (5.8.3), (5.8.4): the Early voltage at Vdsat.
        let vasat = (esat * s.leff
            + vdsat
            + 2.0
                * rds_total
                * vsat
                * coxe
                * c(s.weff)
                * vgsteff
                * (1.0 - abulk * vdsat / vgte2vt))
            / (rds_total * vsat * coxe * c(s.weff) * abulk - 1.0 + lambda.inv());

        // ---- (5.8.1): the drain current.
        let ids = idso / (1.0 + rds_total * idso / vdeff);
        let dv = vds - vdeff;
        let ids = ids
            * (1.0 + dv / (vasat + vaclm))
            * (1.0 + dv / vadibl)
            * (1.0 + dv / vadits)
            * (1.0 + dv / vascbe);

        // ---- (6.1.1): impact ionisation.
        let alpha = (c(p.alpha0) + p.alpha1 * s.leff) / s.leff;
        let iii = alpha * vds_m_vdsat * (-c(p.beta0) * litl / vds_m_vdsat).exp() * ids;

        // ---- (6.2.1): gate-induced drain leakage.
        let igidl = gidl(
            p.agidl,
            p.bgidl,
            p.cgidl,
            p.egidl,
            s.weffcj * s.nf,
            vds,
            vgse,
            vbs,
            p.toxe,
        );

        Currents {
            id: ids + iii + igidl,
            ig: Dual::ZERO,
            is_: -ids,
            ib: iii + igidl,
            vth,
        }
    }
}

/// `cosh(x)` that stays finite for the large arguments a long device gives.
fn cosh_bounded(x: Dual) -> Dual {
    match cosh_bounded_f64(x.v) {
        v if v >= 1.0e300 => Dual { v, d: [0.0; 3] },
        _ => x.cosh(),
    }
}

fn cosh_bounded_f64(x: f64) -> f64 {
    if x > 300.0 {
        1.0e300
    } else {
        x.cosh()
    }
}

/// The inverse stress distances of (13.1.3): `1 / (SA + 0.5 Leff)` summed
/// over the fingers of (13.1.9).
fn stress_inverses(inst: &Instance, leff: f64, nf: f64) -> (f64, f64) {
    let mut sa = 0.0;
    let mut sb = 0.0;
    for i in 0..(nf.round() as usize) {
        sa += 1.0 / (inst.sa + 0.5 * leff + i as f64 * (inst.sd + leff));
        sb += 1.0 / (inst.sb + 0.5 * leff + i as f64 * (inst.sd + leff));
    }
    (sa / nf, sb / nf)
}

/// The intrinsic carrier concentration of silicon at `t` kelvin, in m⁻³
/// (12.7.3, 12.7.4).
fn intrinsic(t: f64) -> f64 {
    let eg = 1.16 - 7.02e-4 * t.powi(2) / (t + 1108.0);
    let vt = K_B * t / Q;
    1.45e16 * (t / 300.15).powf(1.5) * (21.5565981 - eg / (2.0 * vt)).exp()
}

/// (6.2.1), the drain-side gate-induced leakage.
#[allow(clippy::too_many_arguments)]
fn gidl(
    a: f64,
    b: f64,
    cg: f64,
    eg: f64,
    width: f64,
    vds: Dual,
    vgs: Dual,
    vbs: Dual,
    toxe: f64,
) -> Dual {
    if a == 0.0 {
        return Dual::ZERO;
    }
    let v = vds - vgs - eg;
    let vdb = vds - vbs;
    let arg = -3.0 * toxe.powi(3) * b / v;
    Dual::c(a * width) * v * dual::bounded_exp(arg, 80.0) * (vdb / (cg + vdb)).powi(3)
}
