//! Zero-dependency WASI WebAssembly runner (`wasm32-wasip1`) for the
//! `capsaicin` browser workbench.
//!
//! Reads a JSON request from `stdin`, executes either:
//! - `"mode": "bsim4"` (`capsaicin::bsim4` DC device & conductance curve tracer), or
//! - `"mode": "newton"` (`capsaicin_netlist` + `capsaicin::mna` + `capsaicin::newton` +
//!   `capsaicin::monte_carlo` operating-point, MNA sparsity & Philox Monte Carlo bench).
//!
//! Writes deterministic RFC 8259 JSON to `stdout` using only the Rust standard library.

#![forbid(unsafe_code)]

mod bsim4_mode;
mod json;
mod newton_mode;

use std::io::{self, Read};
use std::process::ExitCode;

use json::JsonValue;

fn main() -> ExitCode {
    let mut input = String::new();
    if let Err(err) = io::stdin().read_to_string(&mut input) {
        eprintln!("[stdin] failed to read JSON request: {err}");
        return ExitCode::FAILURE;
    }
    match run_request_json(&input) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

pub fn run_request_json(input: &str) -> Result<String, String> {
    let req = JsonValue::parse(input).map_err(|e| format!("[json] {e}"))?;
    let mode = req.get_str("mode").ok_or_else(|| {
        "[request] missing string field \"mode\" (\"bsim4\" or \"newton\")".to_owned()
    })?;
    match mode {
        "bsim4" => bsim4_mode::run_bsim4(&req),
        "newton" => newton_mode::run_newton(&req),
        other => Err(format!(
            "[request] unsupported mode {other:?}; expected \"bsim4\" or \"newton\""
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bsim4_nmos_and_pmos_presets_emit_valid_json_and_physical_curves() {
        let nmos_req = r#"{
            "mode": "bsim4",
            "model_card": ".model nch_1v8 nmos (level=54 version=4.5 vth0=0.42 toxe=3.2n u0=0.042 mobmod=0 rdsw=180 pclm=1.15 eta0=0.065 dsub=0.56 vsat=1.05e5 nfactor=1.15 k1=0.52 k2=-0.015 alpha0=2.5e-7 beta0=28)",
            "w_um": 2.0,
            "l_um": 0.18,
            "nf": 1,
            "vgs": 1.1,
            "vds": 1.2,
            "vbs": 0.0,
            "temp_c": 27.0,
            "vdd": 1.8
        }"#;
        let out = run_request_json(nmos_req).expect("nmos BSIM4 evaluation succeeds");
        let parsed = JsonValue::parse(&out).expect("valid RFC 8259 JSON");
        assert_eq!(parsed.get_str("mode"), Some("bsim4"));
        assert_eq!(parsed.get_str("polarity"), Some("nmos"));
        let op = parsed
            .get("operating_point")
            .expect("operating_point object");
        assert_eq!(op.get_str("region"), Some("SATURATION"));
        let id = op.get_f64("id_a").expect("id_a");
        let gm = op.get_f64("gm_s").expect("gm_s");
        let gds = op.get_f64("gds_s").expect("gds_s");
        let vth = op.get_f64("vth_v").expect("vth_v");
        assert!(
            id > 1.0e-5 && gm > 1.0e-4 && gds > 0.0 && vth > 0.2,
            "{out}"
        );

        // PMOS preset with BSIM4.6 universal mobility override
        let pmos_req = r#"{
            "mode": "bsim4",
            "model_card": ".model pch_1v8 pmos level=54 version=4.5 vth0=-0.44 k1=0.55 k2=0.01 toxe=3.4n u0=0.018 rdsw=320 vsat=8.5e4 pclm=1.3 eta0=0.07",
            "w_um": 4.0,
            "l_um": 0.18,
            "nf": 2,
            "vgs": -1.2,
            "vds": -1.2,
            "vbs": 0.0,
            "temp_c": 85.0,
            "vdd": 1.8,
            "overrides": { "version": 4.62, "mobmod": 2 }
        }"#;
        let p_out = run_request_json(pmos_req).expect("pmos BSIM4 evaluation succeeds");
        let p_parsed = JsonValue::parse(&p_out).expect("valid RFC 8259 JSON");
        assert_eq!(p_parsed.get_str("polarity"), Some("pmos"));
        assert_eq!(p_parsed.get_str("release"), Some("BSIM4.6.x"));
        let p_op = p_parsed.get("operating_point").unwrap();
        assert!(p_op.get_f64("id_a").unwrap() < -1.0e-6, "{p_out}");

        // RF multi-finger substrate-network + tempmod=1 preset at 125 C
        let rf_req = r#"{
            "mode": "bsim4",
            "model_card": ".model nch_rf_1v8 nmos (level=54 version=4.5 vth0=0.38 k1=0.48 k2=-0.012 toxe=2.9n u0=0.046 mobmod=0 rdsmod=0 rdsw=150 vsat=1.15e5 pclm=1.25 eta0=0.075 dsub=0.56 nfactor=1.18 rbodymod=1 rbpb=45 rbps=55 rbpd=55 rbsb=90 rbdb=90 gbmin=1e-12 tempmod=1 at=1.2e-3 prt=1.5e-3 ua1=1e-3 alpha0=3.5e-7 beta0=26)",
            "w_um": 16.0,
            "l_um": 0.15,
            "nf": 4,
            "vgs": 1.2,
            "vds": 1.8,
            "vbs": -0.3,
            "temp_c": 125.0,
            "vdd": 1.8
        }"#;
        let rf_out = run_request_json(rf_req).expect("RF rbodymod=1 tempmod=1 preset succeeds");
        let rf_parsed = JsonValue::parse(&rf_out).expect("valid RFC 8259 JSON");
        assert!(
            rf_parsed
                .get("operating_point")
                .unwrap()
                .get_f64("isub_a")
                .unwrap()
                > 0.0
        );
    }

    #[test]
    fn bsim4_reports_the_electrical_thickness_used_by_the_model() {
        let out = run_request_json(r#"{
            "mode": "bsim4",
            "model_card": ".model nch nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=0 toxp=4n dtox=0.5n"
        }"#).unwrap();
        let parsed = JsonValue::parse(&out).unwrap();
        let model = parsed.get("model_params").unwrap();
        for (name, want) in [("toxe_m", 4.5e-9), ("toxe_nm", 4.5), ("toxp_nm", 4.0)] {
            assert!((model.get_f64(name).unwrap() / want - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn bsim4_rejects_unknown_model_parameter_honestly() {
        let bad_req = r#"{
            "mode": "bsim4",
            "model_card": ".model bad nmos level=54 cvchargemod=1"
        }"#;
        let err = run_request_json(bad_req).unwrap_err();
        assert!(err.contains("cvchargemod"), "{err}");
    }

    #[test]
    fn newton_hard_diode_shows_plain_overflow_and_limited_convergence() {
        let req = r#"{
            "mode": "newton",
            "deck": "Hard-driven 30 V diode ladder\n.param vdd=30 r_in=10\nV1 in 0 {vdd}\nR1 in a {r_in}\nR2 a b 1.5k\nR3 b 0 4.7k\n* @block diode d1 a 0 is=1e-14 n=1.0\n* @block diode d2 b 0 is=2e-14 n=1.05\n.op\n",
            "limiting": true,
            "mc_samples": 128,
            "mc_sigma_pct": 6.0
        }"#;
        let out = run_request_json(req).expect("newton mode succeeds");
        let parsed = JsonValue::parse(&out).expect("valid RFC 8259 JSON");
        let primary = parsed.get("primary").unwrap();
        assert_eq!(primary.get_str("status"), Some("CONVERGED"));
        assert_eq!(primary.get_str("path"), Some("Direct"));

        let Some(JsonValue::Array(strategies)) = parsed.get("strategies") else {
            panic!("missing strategies array");
        };
        assert_eq!(strategies.len(), 4);
        // Plain Newton without limiting overflows (`NonFinite`) on the 30 V step!
        assert_eq!(strategies[0].get_str("id"), Some("plain_direct"));
        assert_eq!(strategies[0].get_bool("converged"), Some(false));
        assert_eq!(strategies[0].get_str("failure_kind"), Some("NonFinite"));
        // Damped Newton with junction limiting converges directly!
        assert_eq!(strategies[1].get_str("id"), Some("limited_direct"));
        assert_eq!(strategies[1].get_bool("converged"), Some(true));

        let mc = parsed.get("monte_carlo").unwrap();
        assert_eq!(mc.get_usize("converged_samples"), Some(128));
        assert_eq!(mc.get_bool("reordered_bit_identical"), Some(true));
        let acc = mc.get("acceptance").unwrap();
        assert_eq!(acc.get_bool("passes"), Some(true), "{out}");
    }

    #[test]
    fn newton_trace_reports_limited_steps_and_the_raised_gmin() {
        let req = r#"{
            "mode": "newton",
            "deck": "Hard-driven 30 V diode ladder\n.param vdd=30 r_in=10\nV1 in 0 {vdd}\nR1 in a {r_in}\nR2 a b 1.5k\nR3 b 0 4.7k\n* @block diode d1 a 0 is=1e-14 n=1.0\n* @block diode d2 b 0 is=2e-14 n=1.05\n.op\n",
            "limiting": true,
            "mc_samples": 16
        }"#;
        let out = run_request_json(req).expect("newton mode succeeds");
        let parsed = JsonValue::parse(&out).expect("valid RFC 8259 JSON");
        let Some(JsonValue::Array(strategies)) = parsed.get("strategies") else {
            panic!("missing strategies array");
        };
        let trace = |idx: usize| match strategies[idx].get("trace") {
            Some(JsonValue::Array(points)) => points,
            _ => panic!("missing trace array"),
        };
        // The recorded limited expansion points flag the clamped steps, and
        // the recorded gmin is the one gmin stepping raised.
        assert!(trace(1)
            .iter()
            .any(|pt| pt.get_bool("limited") == Some(true)));
        assert!(trace(2)[0].get_f64("gmin").unwrap() > 1.0e-3);
    }

    #[test]
    fn newton_negative_resistance_cycle_requires_source_stepping() {
        let req = r#"{
            "mode": "newton",
            "deck": "Negative-resistance cubic Newton cycle\nI1 a 0 2.0\n* @block cubic n1 a 0 g=-2.0 b=1.0 gmin=1\n.op\n",
            "limiting": true,
            "mc_samples": 64
        }"#;
        let out = run_request_json(req).expect("cubic cycle solved via source stepping");
        let parsed = JsonValue::parse(&out).expect("valid RFC 8259 JSON");
        let primary = parsed.get("primary").unwrap();
        assert_eq!(primary.get_str("status"), Some("CONVERGED"));
        assert_eq!(primary.get_str("path"), Some("SourceStepping"));

        let Some(JsonValue::Array(strategies)) = parsed.get("strategies") else {
            panic!("missing strategies");
        };
        // Both direct and gmin stepping hit the period-2 cycle (`IterationLimit`),
        // while source stepping breaks it!
        assert_eq!(strategies[0].get_bool("converged"), Some(false));
        assert_eq!(strategies[2].get_bool("converged"), Some(false));
        assert_eq!(strategies[3].get_bool("converged"), Some(true));
    }

    #[test]
    fn newton_asymmetric_subckt_fet_bulk_builds_csc_mna_and_solves() {
        let req = r#"{
            "mode": "newton",
            "deck": "4-terminal FET bulk stage with current-sense CCVS\n.subckt bias_leg vdd tap gnd params: r_up=1k r_dn=2k\nR1 vdd tap {r_up}\nR2 tap gnd {r_dn}\n.ends\nVdd dd 0 5.0\nVsense dd d_sup 0\nVg gate 0 3.0\nX1 dd bulk 0 bias_leg r_up=1k r_dn=100k\nRd d_sup drain 1k\nHmon mon 0 Vsense 500\nRmon mon 0 10k\n* @block fet_bulk m1 drain gate 0 bulk beta=1e-3 vth=0.9 lambda=0.02 is=1e-14 n=1.0\n.op\n",
            "limiting": true,
            "mc_samples": 64
        }"#;
        let out = run_request_json(req).expect("fet_bulk stage succeeds");
        let parsed = JsonValue::parse(&out).expect("valid RFC 8259 JSON");
        let mna = parsed.get("mna").unwrap();
        assert_eq!(mna.get_bool("is_structurally_symmetric"), Some(false));
        assert!(mna.get_usize("dimension").unwrap() >= 8);
        assert_eq!(
            parsed.get("primary").unwrap().get_str("status"),
            Some("CONVERGED")
        );
    }

    #[test]
    fn workbench_hv46_and_diff_pair_presets_succeed_end_to_end() {
        let hv_req = r#"{
            "mode": "bsim4",
            "model_card": ".model nch_io_3v3 nmos (level=54 version=4.62 mobmod=2 rdsmod=1 vth0=0.62 k1=0.68 k2=-0.022 toxe=6.8n u0=0.052 ua=1.4e-15 uc=-4.65e-17 ud=0 eu=1.67 vsat=9.5e4 rdsw=260 rdw=130 rsw=130 nfactor=1.08 voff=-0.09 dvt0=1.8 dvt1=0.48 dvt2=-0.025 eta0=0.035 etab=-0.04 dsub=0.56 pclm=0.95 pdiblc1=0.22 pdiblc2=0.006 drout=0.56 pscbe1=4.8e8 pscbe2=8.0e-6 alpha0=1.8e-7 beta0=30.0 kt1=-0.13 ute=-1.5 at=3.3e4)",
            "w_um": 10.0,
            "l_um": 0.50,
            "nf": 2,
            "vgs": 1.9,
            "vds": 2.4,
            "vbs": -0.4,
            "temp_c": 27.0,
            "vdd": 3.3
        }"#;
        let hv_json = run_request_json(hv_req).expect("nmos_hv_46 preset succeeds");
        let hv = JsonValue::parse(&hv_json).expect("valid JSON");
        assert_eq!(hv.get_str("release"), Some("BSIM4.6.x"));
        assert!(hv.get("operating_point").unwrap().get_f64("id_a").unwrap() > 1.0e-5);

        let diff_req = r#"{
            "mode": "newton",
            "deck": "Matched 2-lane SoA FET differential pair\n.subckt load_pair vdd op on params: r_load=2.5k\nRlp vdd op {r_load}\nRln vdd on {r_load}\n.ends\nVdd dd 0 3.3\nVsense dd sup_s 0\nVin_p inp 0 1.65\nVin_n inn 0 1.65\nXloads sup_s out_p out_n load_pair r_load=2.4k\nItail tail 0 1.2m\nRtail tail 0 50k\nEdiff out_diff 0 out_p out_n 1.0\nHcurr cur_mon 0 Vsense 1000.0\nRmon cur_mon 0 10k\n* @block fet m_left out_p inp tail beta=2.2e-3 vth=0.65 lambda=0.03\n* @block fet m_right out_n inn tail beta=2.2e-3 vth=0.65 lambda=0.03\n* @block diode d_clamp tail 0 is=1e-15 n=1.05\n.op\n",
            "limiting": true,
            "mc_samples": 128,
            "mc_sigma_pct": 5.0,
            "mc_target": "v(out_diff)"
        }"#;
        let diff_json = run_request_json(diff_req).expect("diff_pair_mismatch preset succeeds");
        let diff = JsonValue::parse(&diff_json).expect("valid JSON");
        assert_eq!(
            diff.get("primary").unwrap().get_str("status"),
            Some("CONVERGED")
        );
        let mc = diff.get("monte_carlo").unwrap();
        assert_eq!(mc.get_str("target_unknown"), Some("v(out_diff)"));
        assert_eq!(mc.get_usize("converged_samples"), Some(128));
        assert!(mc.get_f64("std_dev").unwrap() > 1.0e-4);
    }
}
