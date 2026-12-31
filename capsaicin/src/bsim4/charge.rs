//! The intrinsic gate and channel charges of the charge-thickness model,
//! `capmod = 2`: chapter 7 of the BSIM4.5.0 manual (7.2 for the methodology,
//! 7.3 for the charge thickness, 7.4.3 for the charges). Where the manual
//! leaves a choice open, what ngspice-47 does is measured and recorded in
//! `docs/bsim4.md`, "The intrinsic charges and capacitances".

use super::dc::{
    limited_one_plus, Dc, Sized, Unsupported, KELVIN, ORACLE_CHARGE, ORACLE_EPS0, ORACLE_EPS_SI,
    THERMAL_VOLTAGE_PER_KELVIN,
};
use super::params::{Instance, Params, Release};
use super::tangent::Tangent;

type Dual = Tangent<true>;

/// Resolves the omitted overlap and fringing parameters of an unscaled card
/// (7.5.1, Appendix A, note 6). The oracle does so before it adds any length,
/// width or area term: an omitted `cgso` or `cgdo` comes from the base
/// `cgsl`, `cgdl` and `xj`, and an omitted `cf` or `ckappad` takes its base
/// value, to which its own geometry terms are then added.
pub(super) fn resolve_overlap_defaults(p: &mut Params) {
    let coxe = p.epsrox * ORACLE_EPS0 / p.toxe();
    // Keep the sign so overlap_charges can detect deck-dependent coefficients.
    let computed = |lightly_doped: f64| {
        if p.dlc_given && p.dlc > 0.0 {
            p.dlc * coxe - lightly_doped
        } else {
            0.6 * p.xj * coxe
        }
    };
    let (source, drain) = (computed(p.cgsl), computed(p.cgdl));
    if !p.cgso_given {
        p.cgso = source;
    }
    if !p.cgdo_given {
        p.cgdo = drain;
    }
    if !p.cgbo_given {
        let dwc = if p.dwc_given { p.dwc } else { p.wint };
        p.cgbo = 2.0 * dwc * coxe;
    }
    if !p.cf_given {
        let cf = 2.0 * p.epsrox * ORACLE_EPS0 / std::f64::consts::PI * (4.0e-7 / p.toxe()).ln_1p();
        // An oxide thickness outside its range is refused by name later.
        if cf.is_finite() {
            p.cf = cf;
        }
    }
    if !p.ckappad_given {
        p.ckappad = p.ckappas;
    }
}

impl TerminalCharges {
    /// These values, or a refusal where one of them is not finite.
    fn finite(self) -> Result<Self, Unsupported> {
        let mut values = self.capacitance.iter().flatten().chain(&self.charge);
        if values.any(|v| !v.is_finite()) {
            return Err(Unsupported("a non-finite terminal charge or capacitance"));
        }
        Ok(self)
    }
}

/// The smallest `ckappas` or `ckappad` the oracle keeps, in volts.
const CKAPPA_FLOOR: f64 = 0.02;

/// The intrinsic charges of one instance and their derivatives, both in the
/// terminal order drain, gate, source, body of an instance line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TerminalCharges {
    /// The charge of each terminal in coulombs, as the oracle's `@m[qd]`,
    /// `@m[qg]`, `@m[qs]` and `@m[qb]` on an n-channel card; a p-channel
    /// card carries the opposite sign. The four sum to zero.
    pub charge: [f64; 4],
    /// `capacitance[i][j]`: the derivative of `charge[i]` in the voltage of
    /// terminal `j`, in farads, the other three held. Rows and columns sum
    /// to zero.
    pub capacitance: [[f64; 4]; 4],
}

impl Dc {
    /// The intrinsic terminal charges and quasi-static capacitances at the
    /// applied voltages `vds`, `vgs` and `vbs`, all relative to the external
    /// source. They are those of the intrinsic device at the voltages its
    /// terminal resistances and substrate network leave it, multiplied by
    /// `nf` and `m`. Overlap, fringing and junction charge are not included
    /// ([`Dc::junction_charges`] has the last).
    pub fn terminal_charges(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<TerminalCharges, Unsupported> {
        let dc = self.for_charge(inst)?;
        let at = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        dc.charges_n(inst, at.vds, at.vgs, at.vbs)
    }

    /// Intrinsic charges and their 4 × 4 voltage derivatives at a known
    /// internal operating point. Supply physical D, G and B voltages relative
    /// to the **internal source**. This entry point is for callers that already
    /// have the solution of the series and substrate networks. Terminal order,
    /// multiplication by finger and instance count, and signs are the same as
    /// for [`Dc::terminal_charges`].
    pub fn charges_at_intrinsic_bias(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<TerminalCharges, Unsupported> {
        let dc = self.for_charge(inst)?;
        let sign = dc.sign();
        dc.charges_n(inst, sign * vds, sign * vgs, sign * vbs)
    }

    fn for_charge(&self, inst: &Instance) -> Result<Dc, Unsupported> {
        let dc = self.for_current(inst)?;
        if dc.params.capmod != 2 {
            return Err(Unsupported("a capacitance model other than capmod = 2"));
        }
        Ok(dc)
    }

    /// Prepared card and equivalent n-channel voltages, before the D/S swap.
    pub(super) fn charges_n(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<TerminalCharges, Unsupported> {
        // A negative `xpart` disables the intrinsic charges in the oracle.
        if self.params.xpart < 0.0 {
            return Ok(TerminalCharges::default());
        }
        let size = self.size(inst)?;
        let scale = inst.m * inst.nf;
        // The source and drain exchange roles below zero drain bias.
        let reverse = vds < 0.0;
        let mut result = TerminalCharges::default();
        // One pass for the voltage of the drain, the gate and the body.
        for (column, seed) in [
            (0, [1.0, 0.0, 0.0]),
            (1, [0.0, 1.0, 0.0]),
            (3, [0.0, 0.0, 1.0]),
        ] {
            let mut vd = Dual::new(vds, seed[0]);
            let mut vg = Dual::new(vgs, seed[1]);
            let mut vb = Dual::new(vbs, seed[2]);
            if reverse {
                (vg, vb) = (vg - vd, vb - vd);
                vd = -vd;
            }
            let [mut qd, qg, mut qs, qb] = self.forward_charges(&size, vd, vg, vb)?;
            if reverse {
                (qd, qs) = (qs, qd);
            }
            for (row, q) in [qd, qg, qs, qb].into_iter().enumerate() {
                result.charge[row] = self.sign() * scale * q.value;
                result.capacitance[row][column] = scale * q.slope;
            }
        }
        for row in &mut result.capacitance {
            row[2] = -(row[0] + row[1] + row[3]);
        }
        result.finite()
    }

    /// The charges of the gate overlap and outer fringing capacitances (7.5)
    /// and their derivatives, at the biases and in the terminal order of
    /// [`Dc::terminal_charges`], multiplied by `nf` and `m`. They belong to
    /// the physical source and drain, so nothing is exchanged below zero
    /// drain bias.
    pub fn overlap_charges(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<TerminalCharges, Unsupported> {
        let dc = self.for_current(inst)?;
        if dc.params.capmod != 2 {
            return Err(Unsupported("a capacitance model other than capmod = 2"));
        }
        let at = dc.intrinsic_biases(inst, vds, vgs, vbs)?;
        dc.overlap_n(inst, at.vds, at.vgs, at.vbs)
    }

    /// [`Dc::overlap_charges`] on a prepared card, at equivalent n-channel
    /// voltages.
    pub(super) fn overlap_n(
        &self,
        inst: &Instance,
        vds: f64,
        vgs: f64,
        vbs: f64,
    ) -> Result<TerminalCharges, Unsupported> {
        let p = &self.params;
        let size = self.dimensions(inst)?;
        // The oracle's model check zeroes a negative overlap coefficient, but
        // only for the sizes and analyses it sets up after the check has
        // first run, so one card gives two answers (`docs/bsim4.md`).
        if p.cgso < 0.0 || p.cgdo < 0.0 || p.cgbo < 0.0 {
            return Err(Unsupported(
                "a negative cgso, cgdo or cgbo, which the oracle keeps or zeroes by deck",
            ));
        }
        // Likewise for the floor of a `ckappa` in use on the 4.5 line.
        let below = |lightly_doped: f64, kappa: f64| lightly_doped != 0.0 && kappa < CKAPPA_FLOOR;
        if p.release == Release::Bsim45 && (below(p.cgsl, p.ckappas) || below(p.cgdl, p.ckappad)) {
            return Err(Unsupported(
                "a ckappas or ckappad below 0.02 V at version 4.5, which the oracle \
                 floors by deck",
            ));
        }
        // The oracle floors both coefficients (`docs/bsim4.md`).
        let ckappas = p.ckappas.max(CKAPPA_FLOOR);
        let ckappad = p.ckappad.max(CKAPPA_FLOOR);
        // (7.5.2) to (7.5.5): the charge per unit width between the gate and
        // one diffusion, and its derivative in the voltage across them.
        let side = |v: f64, fixed: f64, lightly_doped: f64, kappa: f64| {
            let v = Dual::new(v, 1.0);
            let shifted = v + 0.02;
            let overlap = 0.5 * (shifted - (shifted * shifted + 0.08).sqrt());
            let depletion = 0.5 * kappa * ((1.0 - 4.0 * overlap / kappa).sqrt() - 1.0);
            v * (fixed + p.cf) + (v - overlap - depletion) * lightly_doped
        };
        let scale = inst.m * inst.nf;
        let source = side(vgs, p.cgso, p.cgsl, ckappas);
        let drain = side(vgs - vds, p.cgdo, p.cgdl, ckappad);
        let body = p.cgbo * size.leffcv;
        let (qs, qd) = (size.weffcv * source.value, size.weffcv * drain.value);
        let qb = body * (vgs - vbs);
        let cs = scale * size.weffcv * source.slope;
        let cd = scale * size.weffcv * drain.slope;
        let cb = scale * body;
        let scale = self.sign() * scale;
        TerminalCharges {
            charge: [
                -scale * qd,
                scale * (qs + qd + qb),
                -scale * qs,
                -scale * qb,
            ],
            capacitance: [
                [cd, -cd, 0.0, 0.0],
                [-cd, cs + cd + cb, -cs, -cb],
                [0.0, -cs, cs, 0.0],
                [0.0, -cb, 0.0, cb],
            ],
        }
        .finite()
    }

    /// The charges `[qd, qg, qs, qb]` of one finger of the equivalent
    /// n-channel device in forward operation, on a card already scaled to
    /// the instance.
    fn forward_charges(
        &self,
        s: &Sized,
        vds: Dual,
        vgs: Dual,
        vbs: Dual,
    ) -> Result<[Dual; 4], Unsupported> {
        let p = &self.params;
        let (length, width) = (s.leffcv, s.weffcv);
        let vt = self.vt();
        let b = self.body(s, vbs);
        let vbseff = b.vbs_eff;
        let swing = self.swing_factor(s, &b, vds);
        let vth = self.vth_n(s, &b, vds, &swing)?.vth;
        let k1ox = s.k1 * p.toxe() / p.toxm();
        let k2ox = s.k2 * p.toxe() / p.toxm();
        if !(k1ox > 0.0 && p.moin > 0.0 && p.noff > 0.0) {
            return Err(Unsupported(
                "k1, moin or noff outside the positive range of the charge model",
            ));
        }

        // (7.2.14): the flat-band voltage from the threshold at zero bias.
        let zero = Dual::from(0.0);
        let b0 = self.body(s, zero);
        let swing0 = self.swing_factor(s, &b0, zero);
        // The zero-bias threshold holds `(k1ox - k1) sqrt(Phis) sqrt(1 +
        // lpeb/Leff)`; that and a further `k1 sqrt(Phis)` come out of it.
        let body_term = (k1ox - s.k1) * (1.0 + p.lpeb / s.leff).sqrt() + s.k1;
        let mut vfbzb =
            self.vth_n(s, &b0, zero, &swing0)?.vth.value - s.phis - body_term * s.sqrt_phis;
        // Where the threshold's temperature shift sits at `tnom` (`tempmod`
        // 2, and 3 on the 4.6 line), the oracle's flat-band voltage moves by
        // `-kt1 (T/Tnom - 1)` and takes no `kt1l` term.
        let at_tnom = p.tempmod == 2 || (p.tempmod == 3 && p.release == Release::Bsim46);
        if at_tnom {
            vfbzb -= (2.0 * p.kt1 + p.kt1l / s.leff) * (self.temp_k / (p.tnom + KELVIN) - 1.0);
        }
        // The oracle leaves the pocket-implant DITS shift out of it.
        if p.dvtp0 > 0.0 {
            vfbzb -= swing0.n.value
                * self.pocket_dits_thermal_voltage()
                * (2.0 * p.dvtp0 / s.leff).ln_1p();
        }

        // (7.2.13): the smoothed flat-band voltage, on the gate voltage less
        // the poly-gate depletion.
        let vgse = vgs - self.poly_gate_drop(s, vgs);
        let v0 = vfbzb - vgse + vbseff - 0.02;
        let vgbacc = 0.5 * (v0 + (v0 * v0 + 0.08 * vfbzb.abs()).sqrt());
        let vfbeff = vfbzb - vgbacc;

        // (7.3.1) to (7.3.3): the oxide in series with the charge layer.
        let coxp = p.epsrox * ORACLE_EPS0 / p.toxp();
        // Written so that a centroid of zero thickness gives `coxp`.
        let series = |thickness: Dual| coxp * ORACLE_EPS_SI / (coxp * thickness + ORACLE_EPS_SI);
        let ndep = p.ndep * 1.0e6;
        // The oracle takes the Debye length at the nominal temperature.
        let vt_nom = THERMAL_VOLTAGE_PER_KELVIN * (p.tnom + KELVIN);
        let debye = (ORACLE_EPS_SI * vt_nom / (ORACLE_CHARGE * ndep)).sqrt();
        let xmax = debye / 3.0;
        let delta = 1.0e-3 * p.toxp();
        let field = (vgse - vbseff - vfbzb) * (1.0e-8 / p.toxp());
        let exponent = p.acde * (p.ndep / 2.0e16).powf(-0.25) * field;
        let xdc = if exponent.value > 34.0 {
            Dual::from(xmax * 34.0_f64.exp())
        } else {
            xmax * exponent.exp()
        };
        // (7.3.2): `xmax - (x0 + root) / 2`, rationalized. As printed it
        // cancels where the thickness is small against `xmax`.
        let x0 = xmax - xdc - delta;
        let root = (x0 * x0 + 4.0 * delta * xmax).sqrt();
        let xdc = 2.0 * xmax * xdc / (xmax + xdc + delta + root);
        let area = width * length;
        let cacc = area * series(xdc);

        // (7.2.9): the overdrive of the charge model.
        let noff_nvt = p.noff * vt * swing.n;
        let x = (vgse - vth - p.voffcv) / noff_nvt;
        let vgsteff = if x.value > 34.0 {
            noff_nvt * x
        } else {
            noff_nvt * x.exp().ln_1p()
        };

        // (7.3.4) to (7.3.7): the inversion layer.
        let flat_band = (s.vth0 - s.vfb - s.phis).max(0.0);
        let field = (vgsteff + 4.0 * flat_band) * (1.0e-8 / (2.0 * p.toxp()));
        let xinv = 1.9e-9 / (1.0 + field.powf(0.7));
        let cinv = area * series(xinv);
        let body_charge = vgsteff * (vgsteff + 2.0 * k1ox * s.sqrt_phis);
        let phi = vt * (body_charge / (p.moin * k1ox * k1ox * vt)).ln_1p();
        let t = vgsteff - phi - 0.001;
        let gst = 0.5 * (t + (t * t + 0.004 * vgsteff).sqrt());

        // (7.2.8), (7.2.10): the bulk charge factor, without the gate-bias
        // term of the current's.
        let r = s.leff / (s.leff + 2.0 * (p.xj * b.xdep).sqrt());
        let f_doping = (1.0 + p.lpeb / s.leff).sqrt() * k1ox / (2.0 * (s.phis - vbseff).sqrt())
            + k2ox
            - p.k3b * s.phis * p.toxe() / (s.weffp + p.w0);
        let abulk = 1.0 + f_doping * (p.a0 * r + p.b0 / (s.weffp + p.b1));
        let abulk = if abulk.value < 0.1 {
            (0.2 - abulk) / (3.0 - 20.0 * abulk)
        } else {
            abulk
        };
        let abulk =
            abulk / limited_one_plus(p.keta * vbseff) * (1.0 + (p.clc / length).powf(p.cle));

        // (7.4.3): the drain voltage that smooths into saturation.
        let vdsat = gst / abulk;
        let v1 = vdsat - vds - 0.02;
        let vcveff = vdsat - 0.5 * (v1 + (v1 * v1 + 0.08 * vdsat).sqrt());

        let qacc = cacc * vgbacc;
        // (7.4.3) `Qsub0`, linear where the voltage across it is negative
        // (`docs/bsim4.md`).
        let across = vgse - vfbeff - vbseff - vgsteff;
        let qsub = if across.value < 0.0 {
            -cacc * across
        } else {
            let root = (1.0 + 4.0 * across / (k1ox * k1ox)).sqrt();
            cacc * (-0.5 * k1ox * k1ox) * (root - 1.0)
        };

        // `abulk vcveff` and the mean overdrive along the channel; the
        // latter vanishes only with the former, far below threshold.
        let tv = abulk * vcveff;
        let mean = gst - 0.5 * tv + 1.0e-20;
        let qinv = -cinv * (gst - 0.5 * tv + tv * tv / (12.0 * mean));
        let one_m = 1.0 - abulk;
        let dqsub = cinv * (0.5 * one_m * vcveff - one_m * tv * vcveff / (12.0 * mean));
        let qd = if p.xpart > 0.5 {
            -0.5 * cinv * (gst - 1.5 * tv + 0.25 * tv * tv / mean)
        } else if p.xpart < 0.5 {
            // 40/60: the manual's cubic over `2 mean²`.
            let u = tv / mean;
            let g = gst / mean;
            -0.5 * cinv * mean * (g * g * g - (5.0 / 3.0) * g * g * u + g * u * u - 0.2 * u * u * u)
        } else {
            0.5 * qinv
        };
        let qs = qinv - qd;
        let qb = qacc + qsub + dqsub;
        Ok([qd, -(qinv + qb), qs, qb])
    }
}

#[cfg(test)]
mod tests {
    use super::super::params::Polarity;
    use super::*;

    /// Relative and absolute tolerance, in farads, of a capacitance against
    /// the central difference of its charges over `2 STEP`.
    const RTOL: f64 = 1.0e-5;
    const FLOOR: f64 = 1.0e-19;
    const STEP: f64 = 1.0e-6;

    type Model = fn(&Dc, &Instance, f64, f64, f64) -> Result<TerminalCharges, Unsupported>;

    fn check(model: Model, dc: &Dc, sign: f64) {
        let inst = Instance {
            w: 2.0e-6,
            l: 0.5e-6,
            nf: 2.0,
            m: 3.0,
            ..Instance::default()
        };
        // Accumulation to strong inversion, both regions of the drain, at
        // reverse drain bias and with the body biased either way.
        for vds in [-1.2, -0.3, 0.05, 0.3, 1.2] {
            for vgs in [-2.0, -0.7, 0.1, 0.55, 1.6] {
                for vbs in [-0.9, 0.2] {
                    let v = [sign * vds, sign * vgs, sign * vbs];
                    let at = |v: [f64; 3]| model(dc, &inst, v[0], v[1], v[2]).unwrap();
                    let here = at(v);
                    let scale = here.charge.iter().fold(0.0_f64, |a, q| a.max(q.abs()));
                    assert!(here.charge.iter().sum::<f64>().abs() <= 1e-12 * scale);
                    for k in 0..4 {
                        let row: f64 = here.capacitance[k].iter().sum();
                        let column: f64 = here.capacitance.iter().map(|r| r[k]).sum();
                        assert!(row.abs() <= 1e-26 && column.abs() <= 1e-26, "{v:?}");
                    }
                    for (axis, column) in [(0, 0), (1, 1), (2, 3)] {
                        let shifted = |h: f64| {
                            let mut v = v;
                            v[axis] += h;
                            at(v).charge
                        };
                        let (high, low) = (shifted(STEP), shifted(-STEP));
                        for row in 0..4 {
                            let want = (high[row] - low[row]) / (2.0 * STEP);
                            let got = here.capacitance[row][column];
                            assert!(
                                (got - want).abs() <= RTOL * want.abs() + FLOOR,
                                "{v:?} c[{row}][{column}]: {got:e}, difference {want:e}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn capacitances_are_the_derivatives_of_conserved_charges() {
        for (polarity, sign) in [(Polarity::Nmos, 1.0), (Polarity::Pmos, -1.0)] {
            for xpart in [0.0, 0.5, 1.0] {
                let mut p = Params::with_polarity(polarity);
                for (name, value) in [
                    ("xpart", xpart),
                    ("ngate", 1.0e20),
                    ("cgsl", 1.5e-10),
                    ("cgdl", 2.5e-10),
                ] {
                    assert!(p.set(name, value));
                }
                let dc = Dc::new(p, polarity, 27.0);
                check(Dc::terminal_charges, &dc, sign);
                check(Dc::overlap_charges, &dc, sign);
            }
        }
    }

    #[test]
    fn known_internal_bias_applies_the_series_drop_once() {
        let inst = Instance {
            w: 2e-6,
            l: 0.5e-6,
            nrd: 3.0,
            nrs: 2.0,
            ..Instance::default()
        };
        for polarity in [Polarity::Nmos, Polarity::Pmos] {
            let mut p = Params::with_polarity(polarity);
            assert!(p.set("rsh", 100.0));
            let dc = Dc::new(p, polarity, 27.0);
            let sign = dc.sign();
            for drain in [-0.3, 0.6] {
                let [d, g, b] = [drain, 1.6, -0.5].map(|v| sign * v);
                let at = dc
                    .for_current(&inst)
                    .unwrap()
                    .intrinsic_biases(&inst, d, g, b)
                    .unwrap();
                assert!((at.vds - drain).abs() > 1e-6);
                let external = dc.terminal_charges(&inst, d, g, b).unwrap();
                let internal = dc
                    .charges_at_intrinsic_bias(&inst, sign * at.vds, sign * at.vgs, sign * at.vbs)
                    .unwrap();
                assert_eq!(external, internal);
            }
        }
    }

    /// A thin, lightly doped oxide makes `x0` of (7.3.2) large and of either
    /// sign: the thickness must keep its precision, and so its derivative.
    #[test]
    fn a_small_accumulation_thickness_keeps_its_derivative() {
        let inst = Instance {
            w: 1.0e-6,
            l: 1.0e-6,
            ..Instance::default()
        };
        let mut p = Params::default();
        for (name, value) in [
            ("toxe", 1.2e-9),
            ("toxm", 1.2e-9),
            ("toxp", 1.2e-9),
            ("ndep", 2.0e16),
            ("acde", 1.5),
        ] {
            assert!(p.set(name, value));
        }
        let dc = Dc::new(p, Polarity::Nmos, 27.0);
        let body = |vgs: f64| dc.terminal_charges(&inst, 0.0, vgs, 0.2).unwrap();
        let want = (body(1.8001).charge[3] - body(1.7999).charge[3]) / 2.0e-4;
        let got = body(1.8).capacitance[3][1];
        assert!((got - want).abs() <= 1e-4 * want.abs(), "{got:e}, {want:e}");
        dc.terminal_charges(&inst, 0.0, -4.0, 0.0).unwrap();
    }

    /// The oracle answers these by deck order, so they are refused.
    #[test]
    fn overlap_cards_the_oracle_answers_by_deck_order_are_refused() {
        let inst = Instance {
            w: 1.0e-6,
            l: 1.0e-6,
            ..Instance::default()
        };
        let overlap = |card: &[(&str, f64)]| {
            let mut p = Params::default();
            for &(name, value) in card {
                assert!(p.set(name, value), "{name}");
            }
            Dc::new(p, Polarity::Nmos, 27.0).overlap_charges(&inst, 0.05, -2.0, -0.2)
        };
        for card in [
            &[("cgso", -5e-10)][..],
            &[("cgdo", -5e-10)],
            &[("cgbo", -5e-10)],
            &[("dwc", -2e-8)],
            &[("version", 4.6), ("cgbo", -5e-10)],
            &[("version", 4.6), ("dwc", -2e-8)],
            &[("dlc", 1e-8), ("cgsl", 5e-10)],
            &[("dlc", 1e-8), ("cgdl", 5e-10)],
            &[("cgsl", 1e-9), ("ckappas", 0.001)],
            &[("cgdl", 1e-9), ("ckappad", 0.001)],
        ] {
            assert!(overlap(card).is_err(), "{card:?}");
        }
        for card in [
            &[("ckappas", 0.001)][..],
            &[("version", 4.6), ("cgsl", 1e-9), ("ckappas", 0.001)],
            &[("cgsl", -5e-10), ("cgdl", -5e-10), ("cf", -5e-10)],
            &[("dwc", -2e-8), ("cgbo", 0.0)],
        ] {
            assert!(overlap(card).is_ok(), "{card:?}");
        }
    }

    #[test]
    fn a_non_finite_overlap_result_is_refused() {
        let inst = Instance {
            w: 1.0e-6,
            l: 1.0e-6,
            ..Instance::default()
        };
        for name in ["cgso", "cgdo", "cgbo"] {
            let mut p = Params::default();
            assert!(p.set(name, f64::NAN));
            let dc = Dc::new(p, Polarity::Nmos, 27.0);
            assert!(dc.overlap_charges(&inst, 0.1, 0.9, 0.0).is_err(), "{name}");
        }
    }

    #[test]
    fn scaled_clc_follows_the_release_and_the_checked_geometry() {
        let mut p = Params::default();
        for (name, value) in [
            ("clc", 1e-7),
            ("lclc", -2e-7),
            ("cle", 2.0),
            ("paramchk", 0.0),
        ] {
            assert!(p.set(name, value));
        }
        let device = |l| Instance {
            w: 1e-6,
            l,
            ..Instance::default()
        };
        let short = device(1e-6);
        let long = device(3e-6);
        for version in [4.5, 4.6] {
            assert!(p.set("version", version));
            let dc = Dc::new(p.clone(), Polarity::Nmos, 27.0);
            let at = |dc: &Dc, inst: &Instance| dc.terminal_charges(inst, 0.05, 1.0, -0.2);
            assert!(at(&dc, &short).unwrap_err().0.contains("clc"));
            at(&dc, &device(2e-6)).unwrap();
            at(&dc, &long).unwrap();

            let checked_short = dc.clone().with_checked_geometry(&short);
            assert!(at(&checked_short, &long).unwrap_err().0.contains("clc"));
            let checked_long = dc.with_checked_geometry(&long);
            assert_eq!(at(&checked_long, &short).is_ok(), version == 4.5);
        }
    }

    #[test]
    fn charge_setup_validates_counts_even_when_intrinsic_charge_is_disabled() {
        let mut p = Params::default();
        assert!(p.set("xpart", -1.0));
        let dc = Dc::new(p, Polarity::Nmos, 27.0);
        let mut inst = Instance::default();
        for charges in [Dc::terminal_charges as Model, Dc::overlap_charges] {
            for (nf, m) in [
                (0.5, 1.0),
                (f64::NAN, 1.0),
                (f64::INFINITY, 1.0),
                (1.0, 0.0),
                (1.0, -1.0),
                (1.0, f64::NAN),
                (1.0, f64::INFINITY),
            ] {
                inst.nf = nf;
                inst.m = m;
                assert!(charges(&dc, &inst, 0.05, 1.0, -0.2).is_err());
            }
            inst.nf = 1.5;
            inst.m = 0.5;
            charges(&dc, &inst, 0.05, 1.0, -0.2).unwrap();
        }
        assert_eq!(
            dc.terminal_charges(&inst, 0.05, 1.0, -0.2).unwrap(),
            TerminalCharges::default()
        );
        assert!(
            dc.overlap_charges(&inst, 0.05, 1.0, -0.2)
                .unwrap()
                .capacitance[1][1]
                > 0.0
        );
    }

    #[test]
    fn capmod_resets_to_two_through_both_public_entry_points() {
        let inst = Instance {
            w: 1.0e-6,
            l: 1.0e-6,
            ..Instance::default()
        };
        for version in [4.5, 4.6] {
            let mut base = Params::default();
            assert!(base.set("version", version));
            assert!(base.set("capmod", 1.0));
            for value in [-1, 0, 1, 2, 3] {
                let mut card = base.clone();
                assert!(card.set("capmod", f64::from(value)));
                let mut field = base.clone();
                field.capmod = value;
                let card = Dc::new(card, Polarity::Nmos, 27.0);
                let field = Dc::new(field, Polarity::Nmos, 27.0);
                for charges in [Dc::terminal_charges as Model, Dc::overlap_charges] {
                    let expected = charges(&card, &inst, 0.1, 0.5, 0.0);
                    assert_eq!(expected.is_ok(), !matches!(value, 0 | 1));
                    assert_eq!(charges(&field, &inst, 0.1, 0.5, 0.0), expected);
                }
            }
        }
    }
}
