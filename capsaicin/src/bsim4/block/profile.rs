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

#[path = "../../../benches/bsim4_block/workload.rs"]
mod workload;

use super::{Block, Outputs, CORE_CALLS, DIODE_CALLS};
use workload::{device, BIASES, CARDS};

const ROUNDS: usize = 9;
const ROUND: Duration = Duration::from_millis(100);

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

#[test]
#[ignore = "a timing profile that reads the pinned PDK trees"]
fn stages() {
    for (pdk, model, w, l, vdd) in CARDS {
        let (dc, inst) = device(pdk, model, w, l);
        let bias = |i| workload::bias(vdd, i);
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
