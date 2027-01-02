//! Paired BSIM4 DC evaluation on the pinned profile cards. See docs/benchmarks.md.

mod workload;

use capsaicin::bsim4::{self, Block, Field, Outputs};
use capsaicin_criterion::{run, Subject};
use std::hint::black_box;
use std::time::Duration;
use workload::{bias, device, BIASES, CARDS};

type Evaluate = fn(&Block, &[f64], &mut Outputs);

struct Call {
    voltages: Vec<f64>,
    actual: Outputs,
    reference: Outputs,
}

/// A full sweep in terminal-major order. At two lanes it takes 32 calls,
/// each with its own output buffer so no result is lost before checking.
fn sweep(vdd: f64, lanes: usize) -> Vec<Call> {
    (0..BIASES)
        .step_by(lanes)
        .map(|start| {
            let mut v = vec![0.0; 4 * lanes];
            for i in 0..lanes {
                let (d, g, b) = bias(vdd, (start + i) % BIASES);
                v[i] = d;
                v[lanes + i] = g;
                v[3 * lanes + i] = b;
            }
            Call {
                voltages: v,
                actual: Outputs::new(lanes),
                reference: Outputs::new(lanes),
            }
        })
        .collect()
}

fn check(actual: &Outputs, reference: &Outputs) {
    for i in 0..actual.lanes() {
        actual
            .status(i)
            .unwrap_or_else(|e| panic!("timed lane {i}: {e:?}"));
        reference
            .status(i)
            .unwrap_or_else(|e| panic!("reference lane {i}: {e:?}"));
    }
    for &field in Field::ALL {
        let (a, b) = (actual.field(field), reference.field(field));
        for i in 0..a.len() {
            assert_eq!(a[i].to_bits(), b[i].to_bits(), "{field:?} in lane {i}");
        }
    }
}

// Charge neither evaluator for time descheduled on a shared host.
#[cfg(target_os = "linux")]
fn elapsed(call: impl FnOnce()) -> Duration {
    fn now() -> Duration {
        let mut t = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: t is writable and lives through the call.
        let status = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
        assert_eq!(status, 0, "cannot read the thread CPU clock");
        Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
    }
    let start = now();
    call();
    now() - start
}

#[cfg(not(target_os = "linux"))]
fn elapsed(call: impl FnOnce()) -> Duration {
    let start = std::time::Instant::now();
    call();
    start.elapsed()
}

fn sample(iters: u64, block: &Block, evaluate: Evaluate, calls: &mut [Call]) -> Duration {
    let mut total = Duration::ZERO;
    for _ in 0..iters {
        total += elapsed(|| {
            for call in calls.iter_mut() {
                evaluate(block, black_box(&call.voltages), &mut call.actual);
            }
        });
        for call in calls.iter() {
            check(&call.actual, &call.reference);
        }
    }
    total
}

fn main() {
    let baseline: Evaluate = Block::evaluate_scalar;
    let dispatch: Evaluate = Block::evaluate;
    let scalar = ("scalar", baseline, dispatch);
    let normal = ("block", dispatch, baseline);
    // Reverse the order in round two on the same block and buffers.
    let runs = [(1, scalar), (1, normal), (2, normal), (2, scalar)];
    run(
        Subject {
            circuit: "BSIM4 DC, no deck. Corpus gf180mcu nfet_03v3 typical 10/1 um and sky130 sky130_fd_pr__nfet_01v8 tt 1/0.15 um at 27 C, 64 profile biases over 2, 64, 1024 or 4096 lanes",
            timed: "Block::evaluate or Block::evaluate_scalar over max(64, lanes) instances per iteration. Thread CPU time on Linux, wall time elsewhere. Setup, allocation and bit checks outside",
            threads: "1 on both paths, sequential calls on the benchmark thread",
        },
        |criterion| {
            for (pdk, model, w, l, vdd) in CARDS {
                let (dc, inst) = device(pdk, model, w, l);
                for lanes in [2, 64, 1024, 4096] {
                    let block = Block::new(std::iter::repeat_n((&dc, &inst), lanes));
                    let mut calls = sweep(vdd, lanes);
                    for (round, (path, evaluate, other)) in runs {
                        // The other path is deterministic at these fixed inputs.
                        for call in &mut calls {
                            other(&block, &call.voltages, &mut call.reference);
                        }
                        let id = format!("bsim4_{pdk}_{lanes}_{round}_{path}");
                        criterion.bench_function(&id, |b| {
                            b.iter_custom(|iters| sample(iters, &block, evaluate, &mut calls));
                        });
                    }
                }
            }
        },
    );
}
