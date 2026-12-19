//! The counting global allocator the zero-allocation tests share.
//!
//! The global allocator counts the allocations made on the test's own
//! thread while counting is on: [`counted`] runs its closure in a counting
//! window and returns the number of allocations and reallocations made
//! there. A test binary that includes this module registers the allocator
//! and runs the positive control that proves the counter is active.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static STATE: Cell<(bool, usize)> = const { Cell::new((false, 0)) };
}

pub fn counted<T>(f: impl FnOnce() -> T) -> (T, usize) {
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
