//! Runs every toy model in every evaluation form and returns one row per pair.

use super::data::{mosfet_aos, resistor_aos};
use super::modes::{
    mosfet_abi, resistor_abi, run_mosfet_batched, run_mosfet_scalar_abi, run_mosfet_scalar_direct,
    run_resistor_batched, run_resistor_scalar_abi, run_resistor_scalar_direct, MosfetSoa,
    ResistorSoa,
};
use super::timing::{measure, Timing};
use std::hint::black_box;
use std::time::Duration;

/// One timed model and form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub model: &'static str,
    pub mode: &'static str,
    pub timing: Timing,
}

/// The rows of the study for `n` instances per block.
pub fn run(n: usize, round: Duration) -> Vec<Row> {
    let mut rows = Vec::new();

    let mut soa = ResistorSoa::from_instances(&resistor_aos(n, 1));
    rows.push(Row {
        model: "resistor",
        mode: "batched",
        timing: measure(
            || {
                run_resistor_batched(&mut soa);
                black_box(&mut soa);
            },
            n,
            round,
        ),
    });
    let mut direct = resistor_aos(n, 1);
    rows.push(Row {
        model: "resistor",
        mode: "scalar direct",
        timing: measure(
            || {
                run_resistor_scalar_direct(&mut direct);
                black_box(&mut direct);
            },
            n,
            round,
        ),
    });
    let mut opaque = resistor_aos(n, 1);
    let abi = black_box(resistor_abi());
    rows.push(Row {
        model: "resistor",
        mode: "scalar opaque ABI",
        timing: measure(
            || {
                run_resistor_scalar_abi(&abi, &mut opaque);
                black_box(&mut opaque);
            },
            n,
            round,
        ),
    });

    push_mosfet_rows::<false>(&mut rows, "mosfet, arithmetic only", n, round);
    push_mosfet_rows::<true>(&mut rows, "mosfet, exp and ln", n, round);

    rows
}

fn push_mosfet_rows<const SMOOTH: bool>(
    rows: &mut Vec<Row>,
    model: &'static str,
    n: usize,
    round: Duration,
) {
    let mut soa = MosfetSoa::from_instances(&mosfet_aos(n, 2));
    rows.push(Row {
        model,
        mode: "batched",
        timing: measure(
            || {
                run_mosfet_batched::<SMOOTH>(&mut soa);
                black_box(&mut soa);
            },
            n,
            round,
        ),
    });
    let mut direct = mosfet_aos(n, 2);
    rows.push(Row {
        model,
        mode: "scalar direct",
        timing: measure(
            || {
                run_mosfet_scalar_direct::<SMOOTH>(&mut direct);
                black_box(&mut direct);
            },
            n,
            round,
        ),
    });
    let mut opaque = mosfet_aos(n, 2);
    let abi = black_box(mosfet_abi(SMOOTH));
    rows.push(Row {
        model,
        mode: "scalar opaque ABI",
        timing: measure(
            || {
                run_mosfet_scalar_abi(&abi, &mut opaque);
                black_box(&mut opaque);
            },
            n,
            round,
        ),
    });
}
