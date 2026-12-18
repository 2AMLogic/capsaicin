//! An iteration of the Newton loop allocates nothing.
//!
//! The global allocator counts the allocations made on the test's own
//! thread while counting is on. Every buffer the loop uses is sized when
//! the blocks are placed, so a solve must run from the initial guess to
//! convergence, limiters and dense solver included, without allocating.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use capsaicin::mna::Circuit;
use capsaicin::newton::{OperatingPoint, Options};

mod common;
use common::{Diode, SquareLawFet, KELVIN};

struct Counting;

thread_local! {
    static STATE: Cell<(bool, usize)> = const { Cell::new((false, 0)) };
}

fn counted<T>(f: impl FnOnce() -> T) -> (T, usize) {
    STATE.with(|s| s.set((true, 0)));
    let value = f();
    let count = STATE.with(|s| {
        let count = s.get().1;
        s.set((false, 0));
        count
    });
    (value, count)
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = STATE.try_with(|s| {
            if s.get().0 {
                s.set((true, s.get().1 + 1));
            }
        });
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = STATE.try_with(|s| {
            if s.get().0 {
                s.set((true, s.get().1 + 1));
            }
        });
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn the_counter_sees_an_allocation() {
    let (vector, count) = counted(|| vec![0u8; 1024]);
    assert_eq!(vector.len(), 1024);
    assert!(count >= 1, "the allocator hook counted nothing");
    let (_, again) = counted(|| ());
    assert_eq!(again, 0);
}

/// A junction-limited block, a FET-limited block with its source and gate
/// limits, a diode on the ground, a FET gate on a voltage source, and a
/// current source: several iterations from zero, with limiting.
fn circuit() -> (
    capsaicin::mna::Assembly,
    Diode,
    SquareLawFet,
    Vec<usize>,
    Vec<usize>,
) {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source("v1", "in", "0", 5.0)
        .voltage_source("v2", "gate", "0", 3.0)
        .resistor("r1", "in", "a", 1e3)
        .resistor("r2", "in", "out", 1e3)
        .current_source("i1", "0", "b", 1e-5)
        .nonlinear("d1", ["a", "0"])
        .nonlinear("d2", ["b", "a"])
        .nonlinear("m1", ["out", "gate", "0"]);
    let assembly = circuit.assemble().unwrap();
    let diode = Diode::new(vec![1e-14, 1e-14], vec![1.0, 1.0], KELVIN, true);
    let fet = SquareLawFet::new(vec![1e-3], vec![1.0], true);
    let diodes: Vec<usize> = ["d1", "d2"]
        .iter()
        .map(|name| assembly.nonlinear.find(name).unwrap())
        .collect();
    let fets = vec![assembly.nonlinear.find("m1").unwrap()];
    (assembly, diode, fet, diodes, fets)
}

#[test]
fn a_solve_from_the_initial_guess_allocates_nothing() {
    let (assembly, diode, fet, diodes, fets) = circuit();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&diode, &diodes).unwrap();
    op.block(&fet, &fets).unwrap();
    // The blocks record where they were evaluated; the recording is the
    // test's, not the loop's, and its storage is provided up front.
    diode.evaluated.borrow_mut().reserve(4096);
    fet.evaluated.borrow_mut().reserve(4096);

    let (result, count) = counted(|| op.iterate(1e-12, 1.0));
    assert!(result.is_ok(), "{result:?}");
    assert!(
        result.unwrap() >= 3,
        "the solve took fewer than three iterations"
    );
    assert_eq!(count, 0, "the solve allocated {count} times");

    // Limiting was exercised on the way.
    assert!(
        diode.evaluated.borrow().iter().any(|v| *v < 0.8),
        "the diode was not limited"
    );
}

#[test]
fn a_source_stepping_solve_allocates_nothing() {
    let (assembly, diode, fet, diodes, fets) = circuit();
    let mut op = OperatingPoint::new(&assembly, &Options::default());
    op.block(&diode, &diodes).unwrap();
    op.block(&fet, &fets).unwrap();
    diode.evaluated.borrow_mut().reserve(65536);
    fet.evaluated.borrow_mut().reserve(65536);

    // Every step of the ramp scales the independent sources before it
    // stamps them.
    let (result, count) = counted(|| op.source_stepping());
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(count, 0, "the solve allocated {count} times");
}
