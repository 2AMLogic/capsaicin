//! `capsaicin-bench`: the reference side of the sweep benchmark.
//!
//! A job file's axes over a benchmark deck define N variants. The runner
//! derives one deck per variant and runs them under the pinned ngspice oracle
//! in the two reference arrangements of [`docs/benchmarks.md`], then reports
//! the timings as JSON with everything a published number must carry.
//!
//! [`docs/benchmarks.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/benchmarks.md

pub mod bench;
pub mod cli;
pub mod deck;
pub mod host;
pub mod job;
pub mod oracle;
pub mod report;
pub mod run;
