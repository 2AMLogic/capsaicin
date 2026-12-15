//! The table in `docs/verilog-a.md`: `cargo bench --bench scalar_call`.
//!
//! Pass `RUSTFLAGS="-C target-cpu=native"` for the host's full SIMD width;
//! the default build is the x86-64 baseline.

use capsaicin::study::driver;
use std::time::Duration;

const INSTANCES: usize = 4096;

fn main() {
    println!(
        "{INSTANCES} instances per block, single thread, minimum of 15 rounds of at least 20 ms"
    );
    println!(
        "compiled for: avx2={} avx512f={}",
        cfg!(target_feature = "avx2"),
        cfg!(target_feature = "avx512f")
    );
    println!();
    println!(
        "{:<26} {:<19} {:>9} {:>9} {:>9}",
        "model", "form", "min ns", "median ns", "max ns"
    );
    for row in driver::run(INSTANCES, Duration::from_millis(20)) {
        println!(
            "{:<26} {:<19} {:>9.3} {:>9.3} {:>9.3}",
            row.model,
            row.mode,
            row.timing.min_ns,
            row.timing.median_ns,
            row.timing.max_ns
        );
    }
}
