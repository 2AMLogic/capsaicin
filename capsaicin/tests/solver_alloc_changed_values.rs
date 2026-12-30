//! The in-house left-looking refactorization keeps the pivots of its last
//! `factor`, so it allocates nothing even when the new values would have
//! chosen different pivots. The data are the 4×4 matrix of the review of
//! PR #82 on which `faer_lu::FaerLu::refactor` allocates (faier#53).
//!
//! The counter measures allocations on the thread that runs the refactor.

use capsaicin::solver::left_looking::LeftLooking;
use capsaicin::solver::{Pattern, SparseLu};

mod counting;
use counting::counted;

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

    let ((), count) = counted(|| LeftLooking::refactor(&symbolic, &mut numeric, &changed).unwrap());
    assert_eq!(
        count, 0,
        "left-looking refactor of changed values allocated"
    );
}
