//! The tests of the Verilog-A route-study harness.
//!
//! The harness lives beside its bench in `benches/study/`, outside the
//! library, and the bench has no test harness of its own. This target
//! includes the module with a path attribute, so its tests stay under
//! `cargo test`.

#[allow(dead_code)]
#[path = "../benches/study/mod.rs"]
mod study;

use std::time::Duration;
use study::data::{mosfet_aos, resistor_aos};
use study::modes::*;
use study::timing::measure;
use study::toy::*;

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

/// The batched resistor columns, as one output per instance.
fn resistor_outputs(d: &ResistorSoa) -> Vec<ResistorOut> {
    d.i.iter()
        .zip(&d.out_g)
        .map(|(&i, &g)| ResistorOut { i, g })
        .collect()
}

/// The batched toy n-MOSFET columns, as one output per instance.
fn mosfet_outputs(d: &MosfetSoa) -> Vec<MosfetOut> {
    (0..d.id.len())
        .map(|j| MosfetOut {
            id: d.id[j],
            gm: d.gm[j],
            gds: d.gds[j],
            gmb: d.gmb[j],
        })
        .collect()
}

#[test]
fn smooth_mosfet_derivatives_match_finite_differences() {
    let model = ToyMosfet {
        vt0: 0.4,
        kp: 150e-6,
        gamma: 0.5,
        phi: 0.7,
        lam: 0.1,
        w: 2e-6,
        l: 0.5e-6,
        n: 1.4,
    };
    let p = model.prepare();
    let points = [
        (0.9, 0.6, 0.0),
        (1.1, 1.2, -0.8),
        (0.45, 0.02, -0.3),
        (0.6, 0.9, -1.2),
        (0.3, 0.5, 0.0),
    ];
    let h = 1e-6;
    for &(vgs, vds, vbs) in &points {
        let i = MosfetIn { vgs, vds, vbs };
        let o = mosfet_core::<true>(&p, &i);
        let d_id = |a: MosfetIn, b: MosfetIn| {
            (mosfet_core::<true>(&p, &a).id - mosfet_core::<true>(&p, &b).id) / (2.0 * h)
        };
        let gm = d_id(
            MosfetIn { vgs: vgs + h, ..i },
            MosfetIn { vgs: vgs - h, ..i },
        );
        let gds = d_id(
            MosfetIn { vds: vds + h, ..i },
            MosfetIn { vds: vds - h, ..i },
        );
        let gmb = d_id(
            MosfetIn { vbs: vbs + h, ..i },
            MosfetIn { vbs: vbs - h, ..i },
        );
        assert!(rel(o.gm, gm) < 1e-4, "gm at {i:?}: {} vs {gm}", o.gm);
        assert!(rel(o.gds, gds) < 1e-4, "gds at {i:?}: {} vs {gds}", o.gds);
        assert!(rel(o.gmb, gmb) < 1e-4, "gmb at {i:?}: {} vs {gmb}", o.gmb);
    }
}

#[test]
fn floored_body_effect_has_zero_back_gate() {
    let model = ToyMosfet {
        vt0: 0.4,
        kp: 150e-6,
        gamma: 0.5,
        phi: 0.3,
        lam: 0.1,
        w: 2e-6,
        l: 0.5e-6,
        n: 1.4,
    };
    let p = model.prepare();
    let floored = mosfet_core::<true>(
        &p,
        &MosfetIn {
            vgs: 1.0,
            vds: 1.0,
            vbs: 0.28,
        },
    );
    assert_eq!(floored.gmb, 0.0);
    let free = mosfet_core::<true>(
        &p,
        &MosfetIn {
            vgs: 1.0,
            vds: 1.0,
            vbs: 0.2,
        },
    );
    assert!(free.gmb > 0.0);
}

#[test]
fn resistor_modes_agree() {
    let insts = resistor_aos(65, 7);
    let expected: Vec<_> = insts
        .iter()
        .map(|x| resistor_core(&x.params, &x.inputs))
        .collect();

    let mut soa = ResistorSoa::from_instances(&insts);
    run_resistor_batched(&mut soa);
    assert_eq!(resistor_outputs(&soa), expected);

    let mut direct = insts.clone();
    run_resistor_scalar_direct(&mut direct);
    assert!(direct
        .iter()
        .map(|x| x.outputs)
        .eq(expected.iter().copied()));

    let mut opaque = insts.clone();
    run_resistor_scalar_abi(&resistor_abi(), &mut opaque);
    assert!(opaque
        .iter()
        .map(|x| x.outputs)
        .eq(expected.iter().copied()));
}

#[test]
fn mosfet_modes_agree() {
    for n in [1usize, 7, 64, 65] {
        for seed in [1u64, 2] {
            check_mosfet_modes::<false>(n, seed, "arithmetic only");
            check_mosfet_modes::<true>(n, seed, "exp and ln");
        }
    }
}

fn check_mosfet_modes<const SMOOTH: bool>(n: usize, seed: u64, variant: &str) {
    let insts = mosfet_aos(n, seed);
    let expected: Vec<_> = insts
        .iter()
        .map(|x| mosfet_core::<SMOOTH>(&x.params, &x.inputs))
        .collect();

    let mut soa = MosfetSoa::from_instances(&insts);
    run_mosfet_batched::<SMOOTH>(&mut soa);
    assert_eq!(
        mosfet_outputs(&soa),
        expected,
        "batched, {variant}, n={n}, seed={seed}"
    );

    let mut direct = insts.clone();
    run_mosfet_scalar_direct::<SMOOTH>(&mut direct);
    assert!(
        direct
            .iter()
            .map(|x| x.outputs)
            .eq(expected.iter().copied()),
        "direct, {variant}, n={n}, seed={seed}"
    );

    let mut opaque = insts.clone();
    run_mosfet_scalar_abi(&mosfet_abi(SMOOTH), &mut opaque);
    assert!(
        opaque
            .iter()
            .map(|x| x.outputs)
            .eq(expected.iter().copied()),
        "opaque ABI, {variant}, n={n}, seed={seed}"
    );
}

#[test]
fn opaque_buffers_match_the_descriptor_sizes() {
    assert_eq!(
        std::mem::size_of::<ResistorParams>(),
        8 * resistor_abi().n_params
    );
    assert_eq!(
        std::mem::size_of::<ResistorIn>(),
        8 * resistor_abi().n_inputs
    );
    assert_eq!(
        std::mem::size_of::<ResistorOut>(),
        8 * resistor_abi().n_outputs
    );
    let mos = mosfet_abi(true);
    assert_eq!(std::mem::size_of::<MosfetParams>(), 8 * mos.n_params);
    assert_eq!(std::mem::size_of::<MosfetIn>(), 8 * mos.n_inputs);
    assert_eq!(std::mem::size_of::<MosfetOut>(), 8 * mos.n_outputs);
}

#[test]
fn measure_reports_a_finite_positive_cost_per_evaluation() {
    let mut hits = 0usize;
    let t = measure(
        || {
            hits += 1;
            std::hint::black_box(&mut hits);
        },
        1,
        Duration::from_millis(1),
    );
    assert!(t.min_ns.is_finite() && t.min_ns > 0.0, "{t:?}");
    assert!(t.median_ns >= t.min_ns, "{t:?}");
    assert!(t.max_ns >= t.median_ns, "{t:?}");
    assert!(hits > 1);
}
