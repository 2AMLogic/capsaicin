//! Solver calls on the fixed clamp matrices and the changing integration matrix.

use super::{deck, Method, TransientAnalysis};
use capsaicin::solver::{
    left_looking::LeftLooking, AnalyzeError, FactorizeError, Pattern, SparseLu,
};
use std::cell::RefCell;
use std::marker::PhantomData;

#[derive(Default)]
struct Factorization {
    first_values: Vec<f64>,
    refactors: usize,
    refactored_with_new_values: bool,
    solves: usize,
}

thread_local! {
    static FACTORS: RefCell<Vec<Factorization>> = const { RefCell::new(Vec::new()) };
}

struct Counting<S>(PhantomData<S>);

impl<S: SparseLu<Value = f64>> SparseLu for Counting<S> {
    type Value = f64;
    type Symbolic = S::Symbolic;
    type Numeric = (S::Numeric, usize);

    fn analyze(pattern: &Pattern) -> Result<Self::Symbolic, AnalyzeError> {
        S::analyze(pattern)
    }

    fn factor(symbolic: &Self::Symbolic, values: &[f64]) -> Result<Self::Numeric, FactorizeError> {
        let numeric = S::factor(symbolic, values)?;
        let index = FACTORS.with_borrow_mut(|factors| {
            factors.push(Factorization {
                first_values: values.to_vec(),
                ..Default::default()
            });
            factors.len() - 1
        });
        Ok((numeric, index))
    }

    fn refactor(
        symbolic: &Self::Symbolic,
        (numeric, index): &mut Self::Numeric,
        values: &[f64],
    ) -> Result<(), FactorizeError> {
        FACTORS.with_borrow_mut(|factors| {
            let factor = &mut factors[*index];
            factor.refactors += 1;
            factor.refactored_with_new_values |= values != factor.first_values;
        });
        S::refactor(symbolic, numeric, values)
    }

    fn needs_new_pivots((numeric, _): &Self::Numeric) -> bool {
        S::needs_new_pivots(numeric)
    }

    fn repivot(
        symbolic: &Self::Symbolic,
        (numeric, index): &mut Self::Numeric,
        values: &[f64],
    ) -> Result<(), FactorizeError> {
        FACTORS.with_borrow_mut(|factors| factors[*index].refactors += 1);
        S::repivot(symbolic, numeric, values)
    }

    fn solve((numeric, index): &mut Self::Numeric, rhs: &[f64], out: &mut [f64]) {
        FACTORS.with_borrow_mut(|factors| factors[*index].solves += 1);
        S::solve(numeric, rhs, out);
    }
}

fn check_clamp_reuse<S: SparseLu<Value = f64>>() {
    let deck = deck(
        "Capacitive divider with a clamped initial condition\n\
         V1 in 0 PULSE(0 1 0 .25n .25n 3n 1n)\n\
         C1 in out 1u\nC2 out 0 3u\nR1 out 0 1G\n\
         .ic v(out)=0\n.tran .1n 3n\n.end\n",
    );
    for method in [Method::Trapezoidal, Method::Gear2] {
        let mut tran = deck.tran.clone();
        tran.method = method;
        let result = TransientAnalysis::<Counting<S>>::with_solver(
            &deck.assembly,
            tran,
            &deck.sources,
            &deck.initial,
        )
        .unwrap()
        .run()
        .unwrap();
        assert_eq!(result.times().last(), Some(&deck.tran.tstop));

        // Each clamp adds entries to the ordinary matrix. The .ic system
        // adds one clamp and the full- and half-length jumps each add two.
        let base_entries = deck.assembly.pattern().rows().len();
        let (steps, clamps): (Vec<_>, Vec<_>) = FACTORS
            .take()
            .into_iter()
            .partition(|factor| factor.first_values.len() == base_entries);
        assert!(steps.iter().any(|f| f.refactored_with_new_values));
        assert_eq!(clamps.len(), 3);
        for (i, clamp) in clamps.iter().enumerate() {
            assert!(
                clamps[..i]
                    .iter()
                    .all(|f| f.first_values != clamp.first_values),
                "{method:?} factored the same clamp matrix twice"
            );
            assert_eq!(clamp.refactors, 0, "{method:?} refactored a fixed matrix");
            // The construction probe, then at least two application solves.
            assert!(
                clamp.solves >= 3,
                "{method:?} solved {} times",
                clamp.solves
            );
        }
    }
}

#[test]
fn clamped_systems_reuse_their_factors() {
    check_clamp_reuse::<LeftLooking>();
    #[cfg(feature = "faer")]
    check_clamp_reuse::<capsaicin::solver::faer_lu::FaerLu>();
}
