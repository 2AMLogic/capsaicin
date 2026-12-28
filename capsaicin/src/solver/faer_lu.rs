//! The sparse LU of the `faier` crate, a fork of `faer` 0.24.4 (MIT, version
//! in `capsaicin/Cargo.toml`, imported under the name `faer`), behind
//! [`SparseLu`]. Built only with the `faer` cargo feature, which is off by
//! default: it is the comparison solver of `docs/solver.md`, and no analysis
//! calls it.
//!
//! `faer` analyses the pattern once: a COLAMD column ordering and the
//! symbolic factorization, which predicts the fill of `L` and `U` for any
//! row permutation. The numeric factorization then chooses its pivots anew
//! on every call, so its refactorization reuses the symbolic phase and the
//! workspace but does not keep the pivots of the call before it. The
//! library does not expose the magnitudes of its factors, so no pivot growth
//! is reported for it.
//!
//! [`FaerLu::refactor`](SparseLu::refactor) is allocation-free only while the
//! pivot sequence is unchanged: when the new values alter it, the library
//! may grow the private storage of `U`. That stays so until a `faier`
//! release fixes it ([faier#53](https://github.com/2AMLogic/faier/issues/53)).

use super::{check_solve_lengths, AnalyzeError, FactorizeError, Pattern, SparseLu};
use dyn_stack::{MemBuffer, MemStack, StackReq};
use faer::sparse::linalg::lu::{
    factorize_symbolic_lu, LuColOrdering, LuRef, NumericLu, SymbolicLu,
};
use faer::sparse::linalg::LuError;
use faer::sparse::{SparseColMatRef, SymbolicSparseColMatRef};
use faer::{Conj, MatMut, Par};
use std::sync::Arc;

/// The `faer` sparse LU.
#[derive(Clone, Copy, Debug, Default)]
pub struct FaerLu;

/// The pattern with `faer`'s symbolic factorization and the sizes of the
/// workspaces its numeric phase needs.
#[derive(Debug)]
pub struct Symbolic {
    pattern: Pattern,
    lu: SymbolicLu<u32>,
    factor_scratch: StackReq,
    solve_scratch: StackReq,
}

/// The numeric factors of one value set, with the workspaces that a later
/// factorization and a solve reuse.
pub struct Numeric {
    symbolic: Arc<Symbolic>,
    lu: NumericLu<u32, f64>,
    factor_buffer: MemBuffer,
    solve_buffer: MemBuffer,
}

const PAR: Par = Par::Seq;

impl Symbolic {
    fn symbolic_ref(&self) -> SymbolicSparseColMatRef<'_, u32> {
        let n = self.pattern.n;
        SymbolicSparseColMatRef::new_unsorted_checked(
            n,
            n,
            &self.pattern.col_ptr,
            None,
            &self.pattern.row_idx,
        )
    }

    fn factorize(&self, numeric: &mut Numeric, values: &[f64]) -> Result<(), FactorizeError> {
        assert_eq!(
            values.len(),
            self.pattern.nnz(),
            "value count differs from the pattern"
        );
        let mat = SparseColMatRef::new(self.symbolic_ref(), values);
        self.lu
            .factorize_numeric_lu(
                &mut numeric.lu,
                mat,
                PAR,
                MemStack::new(&mut numeric.factor_buffer),
                Default::default(),
            )
            .map_err(map_error)?;
        Ok(())
    }
}

fn map_error(error: LuError) -> FactorizeError {
    match error {
        LuError::SymbolicSingular { index } => FactorizeError::Singular { column: index },
        LuError::Generic(_) => FactorizeError::OutOfMemory,
    }
}

impl SparseLu for FaerLu {
    type Value = f64;
    type Symbolic = Arc<Symbolic>;
    type Numeric = Numeric;

    fn analyze(pattern: &Pattern) -> Result<Arc<Symbolic>, AnalyzeError> {
        let symbolic_ref = SymbolicSparseColMatRef::new_unsorted_checked(
            pattern.n,
            pattern.n,
            &pattern.col_ptr,
            None,
            &pattern.row_idx,
        );
        let lu = factorize_symbolic_lu(symbolic_ref, LuColOrdering::Colamd, Default::default())
            .map_err(|_| AnalyzeError { index: 0 })?;
        let factor_scratch = lu.factorize_numeric_lu_scratch::<f64>(PAR, Default::default());
        let solve_scratch = lu.solve_in_place_scratch::<f64>(1, PAR);
        Ok(Arc::new(Symbolic {
            pattern: pattern.clone(),
            lu,
            factor_scratch,
            solve_scratch,
        }))
    }

    fn original_column(symbolic: &Self::Symbolic, column: usize) -> usize {
        symbolic.lu.col_perm().arrays().0[column] as usize
    }

    fn factor(symbolic: &Arc<Symbolic>, values: &[f64]) -> Result<Numeric, FactorizeError> {
        let factor_buffer =
            MemBuffer::try_new(symbolic.factor_scratch).map_err(|_| FactorizeError::OutOfMemory)?;
        let solve_buffer =
            MemBuffer::try_new(symbolic.solve_scratch).map_err(|_| FactorizeError::OutOfMemory)?;
        let mut numeric = Numeric {
            symbolic: Arc::clone(symbolic),
            lu: NumericLu::new(),
            factor_buffer,
            solve_buffer,
        };
        symbolic.factorize(&mut numeric, values)?;
        Ok(numeric)
    }

    fn refactor(
        symbolic: &Arc<Symbolic>,
        numeric: &mut Numeric,
        values: &[f64],
    ) -> Result<(), FactorizeError> {
        debug_assert!(Arc::ptr_eq(symbolic, &numeric.symbolic));
        symbolic.factorize(numeric, values)
    }

    fn solve(numeric: &mut Numeric, rhs: &[f64], out: &mut [f64]) {
        let n = numeric.symbolic.pattern.n;
        check_solve_lengths(n, rhs, out);
        out.copy_from_slice(rhs);
        let y = MatMut::from_column_major_slice_mut(out, n, 1).as_dyn_mut();
        LuRef::new_unchecked(&numeric.symbolic.lu, &numeric.lu).solve_in_place_with_conj(
            Conj::No,
            y,
            PAR,
            MemStack::new(&mut numeric.solve_buffer),
        );
    }
}
