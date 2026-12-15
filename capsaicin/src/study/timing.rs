//! Timing of one evaluation form.

use std::time::{Duration, Instant};

/// Timed rounds per form; the minimum, median and maximum are reported.
pub const ROUNDS: usize = 15;

/// Cost per instance evaluation in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    /// The fastest round: the form's cost on an uninterrupted core.
    pub min_ns: f64,
    /// The median round.
    pub median_ns: f64,
    /// The slowest round: the spread a loaded host adds.
    pub max_ns: f64,
}

/// Times `body` over `evals` instance evaluations per call. The number of
/// calls per round is doubled until a round takes at least `round`, then
/// `ROUNDS` rounds are timed.
pub fn measure<F: FnMut()>(mut body: F, evals: usize, round: Duration) -> Timing {
    let mut calls = 1usize;
    loop {
        let start = Instant::now();
        for _ in 0..calls {
            body();
        }
        if start.elapsed() >= round || calls >= (1usize << 30) {
            break;
        }
        calls *= 2;
    }
    let mut per_eval = Vec::with_capacity(ROUNDS);
    for _ in 0..ROUNDS {
        let start = Instant::now();
        for _ in 0..calls {
            body();
        }
        per_eval.push(start.elapsed().as_secs_f64() * 1e9 / (calls * evals) as f64);
    }
    per_eval.sort_by(f64::total_cmp);
    Timing {
        min_ns: per_eval[0],
        median_ns: per_eval[ROUNDS / 2],
        max_ns: per_eval[ROUNDS - 1],
    }
}
