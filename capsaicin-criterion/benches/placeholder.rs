//! The placeholder benchmark: a dot product of two fixed vectors, there to
//! run the harness while there is no simulator to measure. Its numbers are
//! not a claim about capsaicin and go in no table.
//!
//! `cargo bench -p capsaicin-criterion --bench placeholder`, with criterion's own
//! arguments after a `--`.

use capsaicin_criterion::{run, Subject};
use std::hint::black_box;

const ELEMENTS: usize = 4096;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn main() {
    let a: Vec<f64> = (0..ELEMENTS).map(|i| (i % 7) as f64 * 0.25).collect();
    let b: Vec<f64> = (0..ELEMENTS).map(|i| (i % 5) as f64 * 0.5).collect();
    run(
        env!("CARGO_PKG_NAME"),
        "placeholder",
        Subject {
            circuit: "none. The placeholder runs no deck: it takes the dot product of two 4096-element f64 vectors, the arithmetic of one block of instances, with no simulator code in it",
            timed: "the dot product alone, inputs and result behind black_box; the vectors are built before the clock starts, and no start-up, parsing or output is timed",
            threads: "1: a plain iterator loop that starts no threads; criterion's own work is outside the timed region",
        },
        |criterion| {
            criterion.bench_function("dot_product_4096_f64", |bencher| {
                bencher.iter(|| dot(black_box(&a), black_box(&b)))
            });
        },
    );
}
