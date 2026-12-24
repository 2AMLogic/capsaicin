//! A refactorization and a solve reuse the symbolic phase and the workspace
//! of the numeric factors, so they take no memory from the allocator. This
//! test refactors the same values it factored, so it covers an unchanged
//! pivot sequence only; `solver_alloc_changed_values.rs` covers changed
//! values for the in-house solver, and `FaerLu` may allocate on those
//! (faier#53). `FaerLu` is behind the `faer` feature, so without it the
//! `faer` half of this test is not compiled. The
//! counting allocator below sees every allocation in the process, so this is
//! the only test in this binary and it runs alone.

#[cfg(feature = "faer")]
use capsaicin::solver::faer_lu::FaerLu;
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

fn matrix(n: usize) -> (Pattern, Vec<f64>) {
    let mut entries = Vec::new();
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let next = |state: &mut u64| {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    };
    for c in 0..n as u32 {
        entries.push((c, c, 1.0 + (next(&mut state) % 1000) as f64));
        entries.push((
            next(&mut state) as u32 % n as u32,
            c,
            (next(&mut state) % 100) as f64 - 50.0,
        ));
    }
    Pattern::from_triplets(n, &entries)
}

fn allocated_during<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = BYTES.load(Ordering::Relaxed);
    let out = f();
    (out, BYTES.load(Ordering::Relaxed) - before)
}

#[test]
fn refactor_and_solve_allocate_nothing() {
    let (pattern, values) = matrix(400);
    let rhs = vec![1.0; 400];

    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
    let mut x = vec![0.0; 400];
    LeftLooking::solve(&mut numeric, &rhs, &mut x);
    let ((), bytes) = allocated_during(|| {
        LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
        LeftLooking::solve(&mut numeric, &rhs, &mut x);
    });
    assert_eq!(bytes, 0, "left-looking refactor and solve allocated");

    #[cfg(feature = "faer")]
    {
        let symbolic = FaerLu::analyze(&pattern).unwrap();
        let mut numeric = FaerLu::factor(&symbolic, &values).unwrap();
        FaerLu::refactor(&symbolic, &mut numeric, &values).unwrap();
        let mut y = vec![0.0; 400];
        FaerLu::solve(&mut numeric, &rhs, &mut y);
        let ((), bytes) = allocated_during(|| {
            FaerLu::refactor(&symbolic, &mut numeric, &values).unwrap();
            FaerLu::solve(&mut numeric, &rhs, &mut y);
        });
        assert_eq!(bytes, 0, "faer refactor and solve allocated");
        for (a, b) in x.iter().zip(&y) {
            assert!((a - b).abs() < 1e-9 * a.abs().max(1.0));
        }
    }
}
