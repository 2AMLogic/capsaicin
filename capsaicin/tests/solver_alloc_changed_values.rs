//! The in-house left-looking refactorization keeps the pivots of its last
//! `factor`, so it allocates nothing even when the new values would have
//! chosen different pivots. The data are the 4×4 matrix of the review of
//! PR #82 on which `faer_lu::FaerLu::refactor` allocates (faier#53).
//!
//! This uses the counting allocator of `solver_alloc.rs`. It sees every
//! allocation in the process, so this is the only test in this binary and
//! it runs alone.

use capsaicin::solver::left_looking::LeftLooking;
use capsaicin::solver::{Pattern, SparseLu};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

static BYTES: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn left_looking_refactor_of_changed_values_allocates_nothing() {
    let pattern =
        Pattern::new(4, vec![0, 2, 5, 7, 10], vec![0, 1, 1, 2, 3, 2, 3, 1, 2, 3]).unwrap();
    let initial = [64.0, 3.0, 64.0, 1.0, 1.0, 64.0, 2.0, 2.0, 1.0, 64.0];
    let changed = [
        156.0, 241.0, 444.0, 889.0, 513.0, 923.0, 743.0, 42.0, 983.0, 232.0,
    ];

    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &initial).unwrap();
    LeftLooking::refactor(&symbolic, &mut numeric, &initial).unwrap();

    let before = BYTES.load(Ordering::Relaxed);
    LeftLooking::refactor(&symbolic, &mut numeric, &changed).unwrap();
    let bytes = BYTES.load(Ordering::Relaxed) - before;
    assert_eq!(
        bytes, 0,
        "left-looking refactor of changed values allocated"
    );
}
