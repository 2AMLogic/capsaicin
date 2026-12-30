//! A refactorization and a solve reuse the symbolic phase and the workspace
//! of the numeric factors, so they take no memory from the allocator. This
//! test measures allocations on the calling thread, where the solvers run.
//! Both real solvers refactor unchanged values here. The in-house solver
//! also refactors changed complex values here and changed real values in
//! `solver_alloc_changed_values.rs`. `FaerLu`, tested with the `faer`
//! feature, may allocate on changed values (faier#53).

use capsaicin::ac::AcAnalysis;
use capsaicin::mna::{Ac, Circuit, Complex};
#[cfg(feature = "faer")]
use capsaicin::solver::faer_lu::FaerLu;
use capsaicin::solver::left_looking::{ComplexLeftLooking, LeftLooking};
use capsaicin::solver::{Pattern, SparseLu};

mod counting;
use counting::counted;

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

#[test]
fn refactor_and_solve_allocate_nothing() {
    let (pattern, values) = matrix(400);
    let rhs = vec![1.0; 400];

    let symbolic = LeftLooking::analyze(&pattern).unwrap();
    let mut numeric = LeftLooking::factor(&symbolic, &values).unwrap();
    LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
    let mut x = vec![0.0; 400];
    LeftLooking::solve(&mut numeric, &rhs, &mut x);
    let ((), count) = counted(|| {
        LeftLooking::refactor(&symbolic, &mut numeric, &values).unwrap();
        LeftLooking::solve(&mut numeric, &rhs, &mut x);
    });
    assert_eq!(count, 0, "left-looking refactor and solve allocated");

    // Complex values, refactorized at other values than the factored ones,
    // as an AC sweep does.
    let complex = |shift: f64| -> Vec<Complex> {
        values.iter().map(|&v| Complex::new(v, shift * v)).collect()
    };
    let (first, second) = (complex(0.5), complex(2.0));
    let rhs_c = vec![Complex::ONE; 400];
    let symbolic = ComplexLeftLooking::analyze(&pattern).unwrap();
    let mut numeric = ComplexLeftLooking::factor(&symbolic, &first).unwrap();
    let mut z = vec![Complex::ZERO; 400];
    let ((), count) = counted(|| {
        ComplexLeftLooking::refactor(&symbolic, &mut numeric, &second).unwrap();
        ComplexLeftLooking::solve(&mut numeric, &rhs_c, &mut z);
    });
    assert_eq!(count, 0, "complex refactor and solve allocated");

    // A whole frequency point of the AC analysis after the first.
    let mut circuit = Circuit::new();
    circuit
        .voltage_source_ac("v1", "in", "0", 0.0, Ac::ONE)
        .resistor("r1", "in", "a", 1e3)
        .inductor("l1", "a", "out", 1e-6)
        .capacitor("c1", "out", "0", 1e-9);
    let assembly = circuit.assemble().unwrap();
    let mut analysis = AcAnalysis::new(&assembly).unwrap();
    let mut out = vec![Complex::ZERO; assembly.dimension()];
    analysis.solve_at(1e3, &mut out).unwrap();
    let ((), count) = counted(|| analysis.solve_at(2e3, &mut out).unwrap());
    assert_eq!(count, 0, "a further frequency point allocated");

    #[cfg(feature = "faer")]
    {
        let symbolic = FaerLu::analyze(&pattern).unwrap();
        let mut numeric = FaerLu::factor(&symbolic, &values).unwrap();
        FaerLu::refactor(&symbolic, &mut numeric, &values).unwrap();
        let mut y = vec![0.0; 400];
        FaerLu::solve(&mut numeric, &rhs, &mut y);
        let ((), count) = counted(|| {
            FaerLu::refactor(&symbolic, &mut numeric, &values).unwrap();
            FaerLu::solve(&mut numeric, &rhs, &mut y);
        });
        assert_eq!(count, 0, "faer refactor and solve allocated");
        for (a, b) in x.iter().zip(&y) {
            assert!((a - b).abs() < 1e-9 * a.abs().max(1.0));
        }
    }
}
