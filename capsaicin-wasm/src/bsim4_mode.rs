//! Mode 1: BSIM4 DC Device & Conductance Curve Tracer (`capsaicin::bsim4`).
//!
//! Evaluates a real BSIM4.5 / BSIM4.6 model card and instance via
//! `capsaicin::bsim4::Dc`, emitting:
//! - exact operating-point quantities (`Vth`, `Vgsteff`, `Vdsat`, `Vdseff`,
//!   `Ids`, `Isub`, `gm`, `gds`, `gmb`, `gm/Id`, `gm/gds`, `Abulk`, `ueff`,
//!   `Leff`, `Weff`),
//! - `Ids–Vds` and `gds–Vds` output curve families across 5 stepped `Vgs`
//!   levels plus the active `Vgs` trace and `Vdsat` saturation locus,
//! - `Ids–Vgs` linear and `log10(|Ids|)` subthreshold transfer curves at
//!   active `Vds` and a low-`Vds` (50 mV) DIBL reference, together with
//!   `gm`, `gds`, `gm/Id`, `gm/gds`, `Vth` and extracted subthreshold swing.

use capsaicin::bsim4::{Dc, Instance, OperatingPoint, Params, Polarity, Release};

use crate::json::{JsonValue, JsonWriter};

pub fn parse_spice_number(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('-') {
        capsaicin_netlist::parse_number(rest.trim()).map(|v| -v)
    } else if let Some(rest) = trimmed.strip_prefix('+') {
        capsaicin_netlist::parse_number(rest.trim())
    } else {
        capsaicin_netlist::parse_number(trimmed)
    }
}

struct ParsedModelCard {
    model_name: String,
    polarity: Option<Polarity>,
    assignments: Vec<(String, f64)>,
}

fn parse_model_card(card: &str) -> Result<ParsedModelCard, String> {
    let mut logical = String::new();
    for raw_line in card.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('*') {
            continue;
        }
        let uncommented = trimmed.split([';', '$']).next().unwrap_or(trimmed).trim();
        if uncommented.is_empty() {
            continue;
        }
        if let Some(rest) = uncommented.strip_prefix('+') {
            logical.push(' ');
            logical.push_str(rest.trim());
        } else {
            if !logical.is_empty() {
                logical.push('\n');
            }
            logical.push_str(uncommented);
        }
    }

    let mut model_name = String::from("bsim4_card");
    let mut polarity = None;
    let mut assignments = Vec::new();

    // Normalize `(`, `)`, `,` into spaces and normalize whitespace around `=`.
    let cleaned: String = logical
        .chars()
        .map(|c| match c {
            '(' | ')' | ',' => ' ',
            _ => c,
        })
        .collect();

    let mut tokens: Vec<&str> = Vec::new();
    for line in cleaned.lines() {
        let line_tokens: Vec<&str> = line.split_whitespace().collect();
        if line_tokens.is_empty() {
            continue;
        }
        if line_tokens[0].eq_ignore_ascii_case(".model") {
            if line_tokens.len() < 3 {
                return Err("[model_card] .model requires <name> and <nmos|pmos>".to_owned());
            }
            model_name = line_tokens[1].to_owned();
            let kind = line_tokens[2];
            if kind.eq_ignore_ascii_case("nmos") {
                polarity = Some(Polarity::Nmos);
            } else if kind.eq_ignore_ascii_case("pmos") {
                polarity = Some(Polarity::Pmos);
            } else {
                return Err(format!(
                    "[model_card] unsupported device polarity {kind:?}; expected nmos or pmos"
                ));
            }
            tokens.extend_from_slice(&line_tokens[3..]);
        } else {
            tokens.extend_from_slice(&line_tokens);
        }
    }

    // Rejoin `key = val` triples when spaces surround `=`.
    let mut idx = 0;
    while idx < tokens.len() {
        let tok = tokens[idx];
        let (key, val_str) = if let Some((k, v)) = tok.split_once('=') {
            if k.is_empty() {
                return Err(format!("[model_card] unexpected '=' token {tok:?}"));
            }
            if !v.is_empty() {
                idx += 1;
                (k, v)
            } else if idx + 1 < tokens.len() {
                let next = tokens[idx + 1];
                idx += 2;
                (k, next)
            } else {
                return Err(format!("[model_card] missing value for parameter {k:?}"));
            }
        } else if idx + 2 < tokens.len() && tokens[idx + 1] == "=" {
            let next = tokens[idx + 2];
            idx += 3;
            (tok, next)
        } else if idx + 1 < tokens.len() && tokens[idx + 1].starts_with('=') {
            let v = &tokens[idx + 1][1..];
            if v.is_empty() {
                return Err(format!("[model_card] missing value for parameter {tok:?}"));
            }
            idx += 2;
            (tok, v)
        } else {
            return Err(format!(
                "[model_card] expected key=value assignment, found {tok:?}"
            ));
        };

        let val = parse_spice_number(val_str).ok_or_else(|| {
            format!("[model_card] parameter {key:?} has invalid numeric value {val_str:?}")
        })?;
        if !val.is_finite() {
            return Err(format!(
                "[model_card] parameter {key:?} value {val_str:?} is not finite"
            ));
        }
        assignments.push((key.to_owned(), val));
    }

    Ok(ParsedModelCard {
        model_name,
        polarity,
        assignments,
    })
}

fn apply_param(params: &mut Params, name: &str, value: f64) -> Result<(), String> {
    if name.eq_ignore_ascii_case("level") {
        let lvl = value.round() as i64;
        if lvl != 54 && lvl != 14 {
            return Err(format!(
                "[bsim4] level={value} is not BSIM4 (expected level=54 or level=14)"
            ));
        }
        return Ok(());
    }
    if !params.set(name, value) {
        return Err(format!(
            "[bsim4] parameter {name:?}={value} is outside capsaicin::bsim4's supported DC core"
        ));
    }
    Ok(())
}

fn classify_region(op: &OperatingPoint, vt: f64) -> &'static str {
    if op.vgsteff <= 2.2 * vt {
        "SUBTHRESHOLD"
    } else if op.vdseff >= 0.92 * op.vdsat {
        "SATURATION"
    } else {
        "LINEAR"
    }
}

pub fn run_bsim4(req: &JsonValue) -> Result<String, String> {
    let card_text = req.get_str("model_card").unwrap_or("");
    let parsed_card = parse_model_card(card_text)?;

    let polarity = match req.get_str("polarity") {
        Some(p) if p.eq_ignore_ascii_case("pmos") => Polarity::Pmos,
        Some(p) if p.eq_ignore_ascii_case("nmos") => Polarity::Nmos,
        Some(other) => {
            return Err(format!(
                "[bsim4] invalid polarity {other:?}; expected \"nmos\" or \"pmos\""
            ))
        }
        None => parsed_card.polarity.unwrap_or(Polarity::Nmos),
    };

    let mut params = Params::with_polarity(polarity);
    for (k, v) in &parsed_card.assignments {
        apply_param(&mut params, k, *v)?;
    }

    let card_mobmod = params.mobmod;
    if let Some(overrides) = req.get("overrides").and_then(JsonValue::as_object) {
        // Apply `version` and `mobmod` first so their defaults do not clobber
        // explicit `ua` / `uc` / `vfb` / `ud` overrides in the same map.
        if let Some(JsonValue::Number(ver)) = overrides.get("version") {
            apply_param(&mut params, "version", *ver)?;
        }
        if let Some(JsonValue::Number(mm)) = overrides.get("mobmod") {
            let new_mm = mm.round() as i32;
            if new_mm != card_mobmod
                && !overrides.contains_key("ua")
                && !overrides.contains_key("uc")
            {
                // Switching mobility model interactively via UI selector: adopt the
                // target model's physical units for `ua` and `uc` rather than keeping
                // another model's incompatible `(m/V)` vs `(m/V)^eu` card coefficients.
                params.ua_given = false;
                params.uc_given = false;
                params.uc1_given = false;
                apply_param(&mut params, "mobmod", *mm)?;
                if new_mm == 2 {
                    params.uc = -4.65e-17;
                }
            } else {
                apply_param(&mut params, "mobmod", *mm)?;
            }
        }
        if let Some(JsonValue::Number(rm)) = overrides.get("rdsmod") {
            apply_param(&mut params, "rdsmod", *rm)?;
        }
        for (k, v) in overrides {
            if matches!(k.as_str(), "version" | "mobmod" | "rdsmod") {
                continue;
            }
            if let JsonValue::Number(num) = v {
                apply_param(&mut params, k, *num)?;
            }
        }
    }

    let w_um = req.get_f64("w_um").unwrap_or(2.0);
    let l_um = req.get_f64("l_um").unwrap_or(0.18);
    let nf = req.get_f64("nf").unwrap_or(1.0);
    let m = req.get_f64("m").unwrap_or(1.0);
    let temp_c = req.get_f64("temp_c").unwrap_or(27.0);

    if w_um <= 0.0 || l_um <= 0.0 || nf < 1.0 || m <= 0.0 {
        return Err(
            "[bsim4] instance geometry requires w_um > 0, l_um > 0, nf >= 1, and m > 0".to_owned(),
        );
    }

    let sign = match polarity {
        Polarity::Nmos => 1.0,
        Polarity::Pmos => -1.0,
    };

    let vdd_mag = req.get_f64("vdd").unwrap_or(1.8).abs().clamp(0.2, 20.0);
    let vgs = req.get_f64("vgs").unwrap_or(sign * 1.1);
    let vds = req.get_f64("vds").unwrap_or(sign * 1.2);
    let vbs = req.get_f64("vbs").unwrap_or(0.0);

    let mut inst = Instance {
        w: w_um * 1.0e-6,
        l: l_um * 1.0e-6,
        nf,
        m,
        temp: temp_c,
        ..Default::default()
    };
    if let Some(delvto) = req.get_f64("delvto") {
        inst.delvto = delvto;
    }
    if let Some(mulu0) = req.get_f64("mulu0") {
        inst.mulu0 = mulu0;
    }

    let dc = Dc::new(params.clone(), polarity, temp_c).with_checked_geometry(&inst);
    let op = dc
        .evaluate(&inst, vds, vgs, vbs)
        .map_err(|u| format!("[bsim4] {u}"))?;

    let vdd_sweep = vdd_mag.max(vgs.abs()).max(vds.abs()).clamp(0.2, 20.0);

    // 1. Ids-Vds output family across 5 Vgs levels spanning just above Vth to Vdd.
    let vth_mag = op.vth.abs().min(0.8 * vdd_sweep);
    let vgs_fractions = [0.0, 0.25, 0.50, 0.75, 1.0];
    let vgs_levels: Vec<f64> = vgs_fractions
        .iter()
        .map(|&f| {
            let start = (vth_mag + 0.05).min(0.35 * vdd_sweep).max(0.15 * vdd_sweep);
            let mag = start + f * (vdd_sweep - start);
            sign * ((mag * 1000.0).round() / 1000.0)
        })
        .collect();

    let n_vds = req.get_usize("vds_points").unwrap_or(61).clamp(17, 161);
    let mut output_curves = Vec::with_capacity(vgs_levels.len() + 1);
    for &vgs_curve in &vgs_levels {
        output_curves.push(sample_vds_sweep(
            &dc, &inst, vgs_curve, vbs, sign, vdd_sweep, n_vds,
        ));
    }
    let active_vds_curve = sample_vds_sweep(&dc, &inst, vgs, vbs, sign, vdd_sweep, n_vds);

    // 2. Ids-Vgs transfer sweep at active Vds and low-Vds (50 mV) DIBL reference.
    let n_vgs = req.get_usize("vgs_points").unwrap_or(81).clamp(21, 201);
    let transfer_active = sample_vgs_sweep(&dc, &inst, vds, vbs, sign, vdd_sweep, n_vgs);
    let vds_linear_ref = sign * (0.05_f64.min(0.1 * vdd_sweep));
    let transfer_low_vds =
        sample_vgs_sweep(&dc, &inst, vds_linear_ref, vbs, sign, vdd_sweep, n_vgs);

    let subthreshold_swing_mv_dec = estimate_subthreshold_swing(&transfer_active, op.vth);
    let dibl_mv_per_v = estimate_dibl_mv_per_v(&dc, &inst, vbs, sign, vdd_sweep);

    let vt = dc.vt();
    let coxe = dc.coxe();
    let id_abs = op.id.abs();
    let gm_over_id = (id_abs > 1.0e-18).then_some(op.gm.abs() / id_abs);
    let intrinsic_gain = (op.gds.abs() > 1.0e-18).then_some(op.gm.abs() / op.gds.abs());
    let ro_ohm = (op.gds.abs() > 1.0e-18).then_some(1.0 / op.gds.abs());
    let release_str = match params.release {
        Release::Bsim45 => "BSIM4.5.0",
        Release::Bsim46 => "BSIM4.6.x",
    };
    let polarity_str = match polarity {
        Polarity::Nmos => "nmos",
        Polarity::Pmos => "pmos",
    };

    let mut j = JsonWriter::new();
    j.begin_obj();
    j.field_str("mode", "bsim4");
    j.field_str("model_name", &parsed_card.model_name);
    j.field_str("polarity", polarity_str);
    j.field_str("release", release_str);
    j.field_f64("vdd_sweep", vdd_sweep);

    j.key("bias");
    j.begin_obj();
    j.field_f64("w_um", w_um);
    j.field_f64("l_um", l_um);
    j.field_f64("nf", nf);
    j.field_f64("m", m);
    j.field_f64("vgs", vgs);
    j.field_f64("vds", vds);
    j.field_f64("vbs", vbs);
    j.field_f64("temp_c", temp_c);
    j.field_f64("temp_k", dc.temp_k);
    j.end_obj();

    j.key("model_params");
    j.begin_obj();
    j.field_f64("vth0", params.vth0);
    j.field_f64("toxe_m", params.toxe());
    j.field_f64("toxe_nm", params.toxe() * 1.0e9);
    j.field_f64("toxp_nm", params.toxp() * 1.0e9);
    j.field_f64("u0", params.u0);
    j.field_i32("mobmod", params.mobmod);
    j.field_i32("rdsmod", params.rdsmod);
    j.field_i32("rbodymod", params.rbodymod);
    j.field_i32("tempmod", params.tempmod);
    j.field_f64("rdsw", params.rdsw);
    j.field_f64("vsat", params.vsat);
    j.field_f64("pclm", params.pclm);
    j.field_f64("eta0", params.eta0);
    j.field_f64("nfactor", params.nfactor);
    j.field_f64("k1", params.k1);
    j.field_f64("ua", params.ua);
    j.field_f64("alpha0", params.alpha0);
    j.field_f64("beta0", params.beta0);
    j.field_f64("coxe_f_per_m2", coxe);
    j.field_f64("vt_v", vt);
    j.end_obj();

    j.key("operating_point");
    j.begin_obj();
    j.field_str("region", classify_region(&op, vt));
    j.field_f64("vth_v", op.vth);
    j.field_f64("signed_vth_v", sign * op.vth);
    j.field_f64("vgsteff_v", op.vgsteff);
    j.field_f64("vdsat_v", op.vdsat);
    j.field_f64("signed_vdsat_v", sign * op.vdsat);
    j.field_f64("vdseff_v", op.vdseff);
    j.field_f64("id_a", op.id);
    j.field_f64("isub_a", op.isub);
    j.field_f64("gm_s", op.gm);
    j.field_f64("gds_s", op.gds);
    j.field_f64("gmb_s", op.gmb);
    j.field_opt_f64("gm_over_id_per_v", gm_over_id);
    j.field_opt_f64("intrinsic_gain", intrinsic_gain);
    j.field_opt_f64("ro_ohm", ro_ohm);
    j.field_f64("abulk", op.abulk);
    j.field_f64("ueff_cm2_v_s", op.ueff * 1.0e4);
    j.field_f64("leff_um", op.leff * 1.0e6);
    j.field_f64("weff_um", op.weff * 1.0e6);
    j.field_opt_f64("subthreshold_swing_mv_dec", subthreshold_swing_mv_dec);
    j.field_opt_f64("dibl_mv_per_v", dibl_mv_per_v);
    j.end_obj();

    j.key("output_family");
    j.begin_arr();
    for curve in &output_curves {
        write_vds_curve(&mut j, curve);
    }
    j.end_arr();

    j.key("active_output_curve");
    write_vds_curve(&mut j, &active_vds_curve);

    j.key("transfer");
    write_vgs_curve(&mut j, &transfer_active);

    j.key("transfer_low_vds");
    write_vgs_curve(&mut j, &transfer_low_vds);

    j.end_obj();
    Ok(j.finish())
}

struct VdsPoint {
    vds: f64,
    id: f64,
    gds: Option<f64>,
    vdsat: f64,
    vdseff: f64,
    isub: f64,
}

struct VdsCurve {
    vgs: f64,
    vdsat_marker: Option<(f64, f64)>,
    points: Vec<VdsPoint>,
}

fn sample_vds_sweep(
    dc: &Dc,
    inst: &Instance,
    vgs: f64,
    vbs: f64,
    sign: f64,
    vdd_sweep: f64,
    n_points: usize,
) -> VdsCurve {
    let mut points = Vec::with_capacity(n_points);
    let mut vdsat_ref: Option<f64> = None;

    for i in 0..n_points {
        let frac = (i as f64) / ((n_points - 1) as f64);
        // Nudge exact 0 V by 1e-5 V when needed if central difference hits drain/source swap.
        let vds = sign * (frac * vdd_sweep);
        match dc.evaluate(inst, vds, vgs, vbs) {
            Ok(pt) => {
                if vdsat_ref.is_none() && frac > 0.15 {
                    vdsat_ref = Some(sign * pt.vdsat);
                }
                points.push(VdsPoint {
                    vds,
                    id: pt.id,
                    gds: Some(pt.gds),
                    vdsat: pt.vdsat,
                    vdseff: pt.vdseff,
                    isub: pt.isub,
                });
            }
            Err(_) if i == 0 => {
                let eps_vds = sign * 1.0e-4;
                if let Ok(pt) = dc.evaluate(inst, eps_vds, vgs, vbs) {
                    points.push(VdsPoint {
                        vds: 0.0,
                        id: 0.0,
                        gds: Some(pt.gds),
                        vdsat: pt.vdsat,
                        vdseff: 0.0,
                        isub: 0.0,
                    });
                }
            }
            Err(_) => {
                if let Ok(id) = dc.drain_current(inst, vds, vgs, vbs) {
                    let vth = dc.vth(inst, vds, vgs, vbs).unwrap_or(0.0);
                    let _ = vth;
                    points.push(VdsPoint {
                        vds,
                        id,
                        gds: None,
                        vdsat: 0.0,
                        vdseff: vds.abs(),
                        isub: 0.0,
                    });
                }
            }
        }
    }

    let vdsat_marker = vdsat_ref.and_then(|v_sat| {
        if v_sat.abs() <= vdd_sweep {
            dc.evaluate(inst, v_sat, vgs, vbs)
                .ok()
                .map(|pt| (v_sat, pt.id))
        } else {
            None
        }
    });

    VdsCurve {
        vgs,
        vdsat_marker,
        points,
    }
}

fn write_vds_curve(j: &mut JsonWriter, curve: &VdsCurve) {
    j.begin_obj();
    j.field_f64("vgs", curve.vgs);
    if let Some((vsat, isat)) = curve.vdsat_marker {
        j.key("vdsat_point");
        j.begin_obj();
        j.field_f64("vds", vsat);
        j.field_f64("id", isat);
        j.end_obj();
    } else {
        j.key("vdsat_point");
        j.val_opt_f64(None);
    }
    j.key("points");
    j.begin_arr();
    for p in &curve.points {
        j.begin_obj();
        j.field_f64("vds", p.vds);
        j.field_f64("id", p.id);
        j.field_opt_f64("gds", p.gds);
        j.field_f64("vdsat", p.vdsat);
        j.field_f64("vdseff", p.vdseff);
        j.field_f64("isub", p.isub);
        j.end_obj();
    }
    j.end_arr();
    j.end_obj();
}

struct VgsPoint {
    vgs: f64,
    id: f64,
    log10_abs_id: f64,
    gm: f64,
    gds: f64,
    gmb: f64,
    gm_over_id: Option<f64>,
    intrinsic_gain: Option<f64>,
    vth: f64,
    vgsteff: f64,
}

struct VgsCurve {
    vds: f64,
    points: Vec<VgsPoint>,
}

fn sample_vgs_sweep(
    dc: &Dc,
    inst: &Instance,
    vds: f64,
    vbs: f64,
    sign: f64,
    vdd_sweep: f64,
    n_points: usize,
) -> VgsCurve {
    let mut points = Vec::with_capacity(n_points);
    let eff_vds = if vds.abs() < 1.0e-4 {
        sign * 1.0e-4
    } else {
        vds
    };
    for i in 0..n_points {
        let frac = (i as f64) / ((n_points - 1) as f64);
        let vgs = sign * (frac * vdd_sweep);
        if let Ok(pt) = dc.evaluate(inst, eff_vds, vgs, vbs) {
            let id_abs = pt.id.abs().max(1.0e-18);
            let log10_abs_id = id_abs.log10();
            let gm_over_id = (pt.id.abs() > 1.0e-16).then_some(pt.gm.abs() / pt.id.abs());
            let intrinsic_gain = (pt.gds.abs() > 1.0e-18).then_some(pt.gm.abs() / pt.gds.abs());
            points.push(VgsPoint {
                vgs,
                id: pt.id,
                log10_abs_id,
                gm: pt.gm,
                gds: pt.gds,
                gmb: pt.gmb,
                gm_over_id,
                intrinsic_gain,
                vth: pt.vth,
                vgsteff: pt.vgsteff,
            });
        }
    }
    VgsCurve {
        vds: eff_vds,
        points,
    }
}

fn write_vgs_curve(j: &mut JsonWriter, curve: &VgsCurve) {
    j.begin_obj();
    j.field_f64("vds", curve.vds);
    j.key("points");
    j.begin_arr();
    for p in &curve.points {
        j.begin_obj();
        j.field_f64("vgs", p.vgs);
        j.field_f64("id", p.id);
        j.field_f64("log10_abs_id", p.log10_abs_id);
        j.field_f64("gm", p.gm);
        j.field_f64("gds", p.gds);
        j.field_f64("gmb", p.gmb);
        j.field_opt_f64("gm_over_id", p.gm_over_id);
        j.field_opt_f64("intrinsic_gain", p.intrinsic_gain);
        j.field_f64("vth", p.vth);
        j.field_f64("vgsteff", p.vgsteff);
        j.end_obj();
    }
    j.end_arr();
    j.end_obj();
}

/// Estimates subthreshold swing in mV/decade around `0.35 * Vth .. 0.70 * Vth`.
fn estimate_subthreshold_swing(curve: &VgsCurve, vth_mag: f64) -> Option<f64> {
    if vth_mag < 0.12 || curve.points.len() < 6 {
        return None;
    }
    let lo_v = 0.25 * vth_mag;
    let hi_v = 0.68 * vth_mag;
    let sub: Vec<&VgsPoint> = curve
        .points
        .iter()
        .filter(|p| {
            let vg = p.vgs.abs();
            vg >= lo_v && vg <= hi_v && p.id.abs() > 1.0e-15
        })
        .collect();
    if sub.len() < 2 {
        return None;
    }
    let first = sub.first()?;
    let last = sub.last()?;
    let d_log = last.log10_abs_id - first.log10_abs_id;
    let d_v = last.vgs.abs() - first.vgs.abs();
    if d_log > 0.25 && d_v > 0.02 {
        Some((d_v / d_log) * 1000.0)
    } else {
        None
    }
}

/// Estimates DIBL `-(Vth(Vdd) - Vth(0.05 V)) / (Vdd - 0.05 V)` in mV/V.
fn estimate_dibl_mv_per_v(
    dc: &Dc,
    inst: &Instance,
    vbs: f64,
    sign: f64,
    vdd_sweep: f64,
) -> Option<f64> {
    let v_lo = 0.05_f64.min(0.2 * vdd_sweep);
    let v_hi = vdd_sweep;
    if v_hi - v_lo < 0.1 {
        return None;
    }
    let vth_lo = dc
        .vth(inst, sign * v_lo, sign * 0.5 * vdd_sweep, vbs)
        .ok()?;
    let vth_hi = dc
        .vth(inst, sign * v_hi, sign * 0.5 * vdd_sweep, vbs)
        .ok()?;
    Some(((vth_lo - vth_hi) / (v_hi - v_lo)) * 1000.0)
}
