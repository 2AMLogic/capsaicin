//! What the Newton iteration needs from a linear solver, and a dense LU
//! that meets it.
//!
//! Each iteration factors the Jacobian over the circuit's fixed pattern
//! and solves one right-hand side. [`LinearSolver`] is that and nothing
//! else, so a sparse solver with a symbolic phase computed once per
//! pattern plugs in through an adapter that refactors and solves. The
//! sparse solver is the solver issue (#15); [`DenseLu`] is the in-crate
//! solver until it lands, and the right one for small circuits.

use crate::mna::Matrix;

/// The linear system the iteration assembled has no acceptable pivot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Singular {
    /// The unknown whose column ran out of pivots.
    pub unknown: usize,
}

/// Solves `A x = rhs` for the values `matrix` holds over its pattern.
pub trait LinearSolver {
    /// Factors the matrix and solves `A x = rhs`, writing `x` to `out`.
    /// The pattern is the same at every call; only the values change.
    ///
    /// # Errors
    ///
    /// [`Singular`] when a column has no acceptable pivot.
    fn solve(&mut self, matrix: &Matrix<f64>, rhs: &[f64], out: &mut [f64])
        -> Result<(), Singular>;
}

/// A dense LU factorization with partial pivoting, over the values of a
/// sparse matrix. `O(n^3)` per solve and `O(n^2)` of storage: for small
/// circuits, tests and as a reference. It allocates when it is built and
/// never in [`solve`](LinearSolver::solve).
#[derive(Debug, Clone, PartialEq)]
pub struct DenseLu {
    n: usize,
    /// The factors, row by row, of the permuted matrix.
    lu: Vec<f64>,
    /// `order[k]` is the row of the matrix that sits at position `k`.
    order: Vec<usize>,
    /// The permuted right-hand side, then the solution in progress.
    work: Vec<f64>,
}

impl DenseLu {
    /// A solver for systems of `dimension` unknowns.
    pub fn new(dimension: usize) -> Self {
        Self {
            n: dimension,
            lu: vec![0.0; dimension * dimension],
            order: (0..dimension).collect(),
            work: vec![0.0; dimension],
        }
    }

    /// The number of unknowns.
    pub fn dimension(&self) -> usize {
        self.n
    }
}

impl LinearSolver for DenseLu {
    fn solve(
        &mut self,
        matrix: &Matrix<f64>,
        rhs: &[f64],
        out: &mut [f64],
    ) -> Result<(), Singular> {
        let n = self.n;
        debug_assert_eq!(matrix.dimension(), n);
        debug_assert_eq!(rhs.len(), n);
        debug_assert_eq!(out.len(), n);

        self.lu.fill(0.0);
        for (k, position) in self.order.iter_mut().enumerate() {
            *position = k;
        }
        let values = matrix.values();
        for (row, col, slot) in matrix.pattern().entries() {
            self.lu[row as usize * n + col as usize] = values[slot as usize];
        }

        for k in 0..n {
            let mut pivot_row = k;
            for i in k + 1..n {
                if self.lu[i * n + k].abs() > self.lu[pivot_row * n + k].abs() {
                    pivot_row = i;
                }
            }
            let pivot = self.lu[pivot_row * n + k];
            if !pivot.is_finite() || pivot == 0.0 {
                return Err(Singular { unknown: k });
            }
            if pivot_row != k {
                for j in 0..n {
                    self.lu.swap(k * n + j, pivot_row * n + j);
                }
                self.order.swap(k, pivot_row);
            }
            for i in k + 1..n {
                let factor = self.lu[i * n + k] / pivot;
                self.lu[i * n + k] = factor;
                if factor != 0.0 {
                    for j in k + 1..n {
                        self.lu[i * n + j] -= factor * self.lu[k * n + j];
                    }
                }
            }
        }

        for i in 0..n {
            self.work[i] = rhs[self.order[i]];
        }
        for i in 0..n {
            let mut sum = self.work[i];
            for j in 0..i {
                sum -= self.lu[i * n + j] * self.work[j];
            }
            self.work[i] = sum;
        }
        for i in (0..n).rev() {
            let mut sum = self.work[i];
            for j in i + 1..n {
                sum -= self.lu[i * n + j] * self.work[j];
            }
            self.work[i] = sum / self.lu[i * n + i];
        }
        out.copy_from_slice(&self.work);
        Ok(())
    }
}
