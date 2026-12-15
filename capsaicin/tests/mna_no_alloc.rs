//! Re-stamping a circuit allocates nothing.
//!
//! The global allocator counts the allocations made on the test's own
//! thread while counting is on. Stamping only adds to slots that were
//! computed once at setup, so after a matrix exists, clearing it and writing
//! every stamp again must not allocate: not the real system, not the complex
//! one, not the batched stamps.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use capsaicin::mna::{stamp, Ac, Circuit, Complex};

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

/// Every element kind, with at least one instance on the ground node.
fn circuit() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 5.0, Ac::new(1.0, 0.0))
        .resistor("r1", "in", "out", 1e3)
        .resistor("r2", "out", "0", 1e3)
        .capacitor("c1", "out", "0", 1e-6)
        .inductor("l1", "in", "a", 1e-3)
        .inductor("l2", "0", "b", 2e-3)
        .coupling("k1", "l1", "l2", 0.5)
        .voltage_source("vs", "s", "0", 0.0)
        .ccvs("h1", "h", "0", "vs", 10.0)
        .cccs("f1", "f", "0", "vs", 5.0)
        .vcvs("e1", "e", "0", "in", "0", 3.0)
        .vccs("g1", "g", "0", "in", "0", 2e-3)
        .current_source("i1", "0", "g", 1e-3);
    circuit
}

#[test]
fn the_counter_sees_an_allocation() {
    let (vector, count) = counted(|| vec![0u8; 1024]);
    assert_eq!(vector.len(), 1024);
    assert!(count >= 1, "the allocator hook counted nothing");
    let (_, again) = counted(|| ());
    assert_eq!(again, 0);
}

#[test]
fn clearing_and_restamping_allocates_nothing() {
    let assembly = circuit().assemble().unwrap();

    let mut real = assembly.matrix::<f64>();
    let mut complex = assembly.matrix::<Complex>();
    assembly.stamp_dc(&mut real);
    assembly.stamp_ac(1e3, &mut complex);

    // The circuit has two resistors, one capacitor, two inductors, one
    // coupling, two voltage sources, one current source and one of each
    // controlled source.
    let two = [1e-3, 2e-3];
    let one = [1e-3];

    let ((), count) = counted(|| {
        real.clear();
        assembly.stamp_dc(&mut real);
        complex.clear();
        assembly.stamp_ac(1e3, &mut complex);

        stamp::admittances(&assembly.resistors.slots, &two, &mut real);
        stamp::admittances(&assembly.capacitors.slots, &one, &mut real);
        stamp::currents(&assembly.capacitors.current, &one, &mut real);
        stamp::currents(&assembly.current_sources.slots, &one, &mut real);
        stamp::inductors(&assembly.inductors.slots, &two, &two, &mut real);
        stamp::voltage_sources(&assembly.voltage_sources.slots, &two, &mut real);
        stamp::vcvs(&assembly.vcvss.slots, &one, &mut real);
        stamp::vccs(&assembly.vccss.slots, &one, &mut real);
        stamp::ccvs(&assembly.ccvss.slots, &one, &mut real);
        stamp::cccs(&assembly.cccss.slots, &one, &mut real);
        stamp::couplings(&assembly.couplings.slots, &one, &mut real);
        real.add(0, 1.0);
        real.add_rhs(0, 1.0);
    });
    assert_eq!(count, 0, "re-stamping allocated {count} times");
}
