//! Where the time of a BSIM4 evaluation goes (`docs/profile/bsim4-eval.md`).
//!
//! Not a test of behaviour, and ignored by `cargo test`. It reads the cards
//! of the pinned PDK trees and times the stages of an evaluation:
//!
//! ```sh
//! cargo run -q -p capsaicin-corpus -- fetch --source sky130_fd_pr --source gf180mcu_fd_pr
//! eval "$(cargo run -q -p capsaicin-corpus -- env)"
//! cargo test --release -p capsaicin --lib bsim4::block::profile -- --ignored --nocapture
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use capsaicin_modelcard::{Instance as Call, LibraryBuilder};

use super::{Block, Outputs, CORE_CALLS, DIODE_CALLS};
use crate::bsim4::{Dc, Instance, Params, Polarity};

const ROUNDS: usize = 9;
const ROUND: Duration = Duration::from_millis(100);
const BIASES: usize = 64;

/// Times `call` over the biases and prints the median, minimum and maximum
/// nanoseconds per call of the rounds, and the channel cores and junction
/// currents evaluated per call.
fn time(stage: &str, mut call: impl FnMut(usize)) {
    let mut samples = [0.0; ROUNDS];
    let count = || [&CORE_CALLS, &DIODE_CALLS].map(|k| k.with(|c| c.get()));
    let (mut calls, start) = (0u64, count());
    for sample in &mut samples {
        let (begin, mut n) = (Instant::now(), 0u64);
        while begin.elapsed() < ROUND {
            for i in 0..BIASES {
                call(i);
            }
            n += BIASES as u64;
        }
        *sample = begin.elapsed().as_nanos() as f64 / n as f64;
        calls += n;
    }
    let end = count();
    let [cores, diodes] = std::array::from_fn(|i| (end[i] - start[i]) as f64 / calls as f64);
    samples.sort_by(f64::total_cmp);
    println!(
        "  {stage:<18} {:>9.0} {:>9.0} {:>9.0} {cores:>7.2} {diodes:>7.2}",
        samples[ROUNDS / 2],
        samples[0],
        samples[ROUNDS - 1]
    );
}

fn root(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}; see the module documentation"))
}

/// The card and instance of one PDK MOSFET, at the typical corner and 27 C.
fn device(pdk: &str, model: &str, w: f64, l: f64) -> (Dc, Instance) {
    let builder = if pdk == "gf180mcu" {
        let dir = root("CAPSAICIN_PDK_GF180MCU");
        LibraryBuilder::new()
            .include(format!("{dir}/design.spice"))
            .lib_section(format!("{dir}/sm141064.spice"), "typical")
    } else {
        let dir = root("CAPSAICIN_PDK_SKY130");
        LibraryBuilder::new().lib_section(format!("{dir}/models/sky130.lib.spice"), "tt")
    };
    let fet = builder
        .load()
        .expect("the pinned library loads")
        .resolve(&Call::subckt(model).w(w).l(l))
        .expect("the device resolves");
    let mut params = Params::with_polarity(Polarity::Nmos);
    assert!(params.set("version", fet.param("version").expect("a version")));
    for (name, value) in &fet.params {
        params.set(name, *value);
    }
    let mut instance = Instance {
        temp: 27.0,
        ..Instance::default()
    };
    for (name, value) in &fet.instance_params {
        assert!(instance.set(name, *value), "{name}");
    }
    (instance.w, instance.l) = (fet.w, fet.l);
    (Dc::new(params, Polarity::Nmos, 27.0), instance)
}

#[test]
#[ignore = "a timing profile that reads the pinned PDK trees"]
fn stages() {
    for (pdk, model, w, l, vdd) in [
        ("gf180mcu", "nfet_03v3", 10.0e-6, 1.0e-6, 3.3),
        ("sky130", "sky130_fd_pr__nfet_01v8", 1.0, 0.15, 1.8),
    ] {
        let (dc, inst) = device(pdk, model, w, l);
        let bias = |i: usize| {
            let f = i as f64 / BIASES as f64;
            (vdd * f, vdd * (1.0 - 0.7 * f), -0.3 * f)
        };
        println!(
            "{pdk} {model} w={:e} l={:e} rbodymod={}; ns per call",
            inst.w, inst.l, dc.params.rbodymod
        );
        println!(
            "  {:<18} {:>9} {:>9} {:>9} {:>7} {:>7}",
            "stage", "median", "min", "max", "cores", "diodes"
        );
        let block = Block::new([(&dc, &inst)]);
        let lane = block.lanes[0].as_ref().expect("the lane sets up");
        let mut unset = lane.dc.clone();
        unset.setup = None;
        time("for_current", |_| {
            black_box(dc.for_current(black_box(&inst)).unwrap());
        });
        time("size", |_| {
            black_box(unset.size(black_box(&inst)).unwrap());
        });
        time("diodes", |_| {
            black_box(unset.diodes(black_box(&inst)).unwrap());
        });
        let junction = lane.dc.diodes(&inst).unwrap()[0];
        time("junction current", |i| {
            black_box(junction.current(black_box(bias(i).2)));
        });
        time("intrinsic_biases", |i| {
            let (d, g, b) = bias(i);
            black_box(lane.dc.intrinsic_biases(&inst, d, g, b).unwrap());
        });
        time("channel core", |i| {
            let (d, g, b) = bias(i);
            let core = lane
                .dc
                .core_n::<false>(&inst, d.into(), g.into(), b.into(), None);
            black_box(core.map(|core| core.id).unwrap());
        });
        time("Dc::evaluate", |i| {
            let (d, g, b) = bias(i);
            black_box(dc.evaluate(&inst, d, g, b).unwrap());
        });
        let mut out = Outputs::new(1);
        time("Block::evaluate", |i| {
            let (d, g, b) = bias(i);
            block.evaluate(&[d, g, 0.0, b], &mut out);
            out.status(0).unwrap();
            black_box(&out);
        });
    }
}
