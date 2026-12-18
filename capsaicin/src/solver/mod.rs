//! Sparse LU behind one trait, with a reusable symbolic phase and batched
//! entry points.
//!
//! A circuit shares the sparsity pattern of its MNA matrix across every
//! Newton iteration, time step and sweep variant. The pattern is analysed
//! once ([`SparseLu::analyze`]), the numeric factorization is recomputed per
//! iteration into the stored factors ([`SparseLu::refactor`], allocation-free
//! within the limits it documents), and a batch of
//! matrices that share the pattern is factored and solved through
//! `refactor_batch` and `solve_batch`.
//!
//! Two solvers implement the trait: [`left_looking::LeftLooking`], the
//! in-house left-looking LU with minimum-degree ordering and block triangular
//! form, and [`faer_lu::FaerLu`], the sparse LU of the `faier` crate (a fork
//! of `faer` 0.24.4). The
//! measurement that chooses between them is in `docs/solver.md`.
//!
//! Real values only; complex values for AC share the pattern later.

pub mod btf;
pub mod dense;
pub mod faer_lu;
pub mod left_looking;
pub mod min_degree;

use std::fmt;

#[cfg(test)]
mod tests;

/// The sparsity pattern of a square matrix in compressed sparse column form.
///
/// `col_ptr` has `n + 1` entries and `row_idx[col_ptr[c]..col_ptr[c + 1]]`
/// holds the rows of column `c`, in any order, without duplicates. An entry
/// may be an explicit zero: the MNA matrix keeps a slot for every stamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pattern {
    /// The number of rows and columns.
    pub n: usize,
    /// Column pointers, `n + 1` entries, first 0 and last the number of entries.
    pub col_ptr: Vec<u32>,
    /// The row of each entry, grouped by column.
    pub row_idx: Vec<u32>,
}

impl Pattern {
    /// Validates the column form and returns it as a pattern.
    ///
    /// # Errors
    ///
    /// [`PatternError`] names the first violation: a `col_ptr` that is not
    /// `n + 1` monotone entries from 0, a row out of range, or a duplicate
    /// entry in a column.
    pub fn new(n: usize, col_ptr: Vec<u32>, row_idx: Vec<u32>) -> Result<Self, PatternError> {
        if col_ptr.len() != n + 1 {
            return Err(PatternError::ColPtrLength {
                expected: n + 1,
                got: col_ptr.len(),
            });
        }
        if col_ptr[0] != 0 {
            return Err(PatternError::ColPtrStart(col_ptr[0]));
        }
        for w in col_ptr.windows(2) {
            if w[1] < w[0] {
                return Err(PatternError::ColPtrNotMonotone);
            }
        }
        if col_ptr[n] as usize != row_idx.len() {
            return Err(PatternError::EntryCount {
                expected: col_ptr[n] as usize,
                got: row_idx.len(),
            });
        }
        let mut seen = vec![usize::MAX; n];
        for c in 0..n {
            for &r in &row_idx[col_ptr[c] as usize..col_ptr[c + 1] as usize] {
                let r = r as usize;
                if r >= n {
                    return Err(PatternError::RowOutOfRange { row: r, n });
                }
                if seen[r] == c {
                    return Err(PatternError::DuplicateEntry { row: r, col: c });
                }
                seen[r] = c;
            }
        }
        Ok(Self {
            n,
            col_ptr,
            row_idx,
        })
    }

    /// Builds a pattern from triplets, sorting them into columns and summing
    /// the values of repeated positions. Returns the pattern and its values.
    pub fn from_triplets(n: usize, entries: &[(u32, u32, f64)]) -> (Self, Vec<f64>) {
        let mut sorted = entries.to_vec();
        sorted.sort_by_key(|&(r, c, _)| (c, r));
        let mut col_ptr = Vec::with_capacity(n + 1);
        let mut row_idx = Vec::with_capacity(sorted.len());
        let mut values = Vec::with_capacity(sorted.len());
        col_ptr.push(0);
        let mut next_col = 0;
        let mut i = 0;
        while i < sorted.len() {
            let (r, c, v) = sorted[i];
            let mut sum = v;
            i += 1;
            while i < sorted.len() && sorted[i].0 == r && sorted[i].1 == c {
                sum += sorted[i].2;
                i += 1;
            }
            while next_col < c as usize {
                col_ptr.push(row_idx.len() as u32);
                next_col += 1;
            }
            row_idx.push(r);
            values.push(sum);
        }
        col_ptr.resize(n + 1, row_idx.len() as u32);
        (
            Self {
                n,
                col_ptr,
                row_idx,
            },
            values,
        )
    }

    /// The number of entries.
    pub fn nnz(&self) -> usize {
        self.row_idx.len()
    }
}

/// A malformed sparsity pattern.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PatternError {
    /// `col_ptr` does not have `n + 1` entries.
    ColPtrLength {
        /// The expected length.
        expected: usize,
        /// The length found.
        got: usize,
    },
    /// The first column pointer is not zero.
    ColPtrStart(u32),
    /// A column pointer is smaller than the one before it.
    ColPtrNotMonotone,
    /// The last column pointer differs from the number of row indices.
    EntryCount {
        /// The count the last column pointer names.
        expected: usize,
        /// The number of row indices.
        got: usize,
    },
    /// A row index is not below `n`.
    RowOutOfRange {
        /// The row index.
        row: usize,
        /// The size of the matrix.
        n: usize,
    },
    /// A column holds the same row twice.
    DuplicateEntry {
        /// The repeated row.
        row: usize,
        /// Its column.
        col: usize,
    },
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ColPtrLength { expected, got } => {
                write!(f, "col_ptr has {got} entries, expected {expected}")
            }
            Self::ColPtrStart(v) => write!(f, "col_ptr[0] is {v}, expected 0"),
            Self::ColPtrNotMonotone => write!(f, "col_ptr decreases"),
            Self::EntryCount { expected, got } => {
                write!(f, "col_ptr names {expected} entries, row_idx has {got}")
            }
            Self::RowOutOfRange { row, n } => write!(f, "row {row} is not below n = {n}"),
            Self::DuplicateEntry { row, col } => write!(f, "entry ({row}, {col}) repeats"),
        }
    }
}

impl std::error::Error for PatternError {}

/// The pattern has no full structural rank, so no LU of it exists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnalyzeError {
    /// The column at which the structural rank fell short.
    pub index: usize,
}

impl fmt::Display for AnalyzeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "structurally singular at column {}", self.index)
    }
}

impl std::error::Error for AnalyzeError {}

/// A numeric factorization failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactorizeError {
    /// Column `column` of the permuted matrix had no acceptable pivot.
    Singular {
        /// The column, in the permuted order of the solver.
        column: usize,
    },
    /// A batch names a different number of matrices than the numerics.
    BatchLength {
        /// The number of numeric factors.
        expected: usize,
        /// The number of value sets.
        got: usize,
    },
    /// The solver could not allocate its workspace.
    OutOfMemory,
}

impl fmt::Display for FactorizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Singular { column } => write!(f, "singular at column {column}"),
            Self::BatchLength { expected, got } => {
                write!(f, "{got} value sets for {expected} numeric factors")
            }
            Self::OutOfMemory => write!(f, "out of memory"),
        }
    }
}

impl std::error::Error for FactorizeError {}

/// Sparse LU of one pattern, with a symbolic phase computed once and numeric
/// refactorizations that reuse it.
///
/// The values of a matrix with this pattern are one `f64` per entry of
/// [`Pattern`], in the order of its `row_idx`.
pub trait SparseLu {
    /// The ordering and the symbolic factorization, computed once per pattern.
    type Symbolic;
    /// The numeric factors of one value set, with the workspace that a later
    /// refactorization and solve reuse.
    type Numeric;

    /// Analyses a pattern once. Every later factorization of a matrix with
    /// this pattern reuses the result.
    ///
    /// # Errors
    ///
    /// [`AnalyzeError`] when the pattern is structurally singular.
    fn analyze(pattern: &Pattern) -> Result<Self::Symbolic, AnalyzeError>;

    /// Factors a value set, choosing the pivots. This allocates the numeric
    /// factors and their workspace; [`SparseLu::refactor`] reuses them.
    ///
    /// # Errors
    ///
    /// [`FactorizeError::Singular`] when a column has no acceptable pivot.
    fn factor(symbolic: &Self::Symbolic, values: &[f64]) -> Result<Self::Numeric, FactorizeError>;

    /// Factors a value set into existing numeric factors, reusing the
    /// symbolic phase and the stored workspace.
    ///
    /// The in-house [`left_looking::LeftLooking`] does not allocate here.
    /// [`faer_lu::FaerLu`] does not allocate while the pivot sequence is
    /// unchanged, and may allocate when the new values alter it, until a
    /// `faier` release fixes that
    /// ([faier#53](https://github.com/2AMLogic/faier/issues/53)).
    ///
    /// The pivots are those of the last [`SparseLu::factor`]; the in-house
    /// solver reports through [`left_looking::Numeric::quality`] when they
    /// have become unacceptable and a new `factor` is due.
    ///
    /// # Errors
    ///
    /// [`FactorizeError::Singular`] when a pivot is exactly zero.
    fn refactor(
        symbolic: &Self::Symbolic,
        numeric: &mut Self::Numeric,
        values: &[f64],
    ) -> Result<(), FactorizeError>;

    /// Solves `A x = rhs` with the last factorization of `numeric`.
    fn solve(numeric: &mut Self::Numeric, rhs: &[f64], out: &mut [f64]);

    /// Factors a batch of value sets that share one pattern.
    ///
    /// # Errors
    ///
    /// The error of [`SparseLu::factor`] on the first set that fails.
    fn factor_batch<'a>(
        symbolic: &Self::Symbolic,
        values: impl IntoIterator<Item = &'a [f64]>,
    ) -> Result<Vec<Self::Numeric>, FactorizeError> {
        values
            .into_iter()
            .map(|v| Self::factor(symbolic, v))
            .collect()
    }

    /// Refactors a batch in place: one value set per numeric factor.
    ///
    /// # Errors
    ///
    /// [`FactorizeError::BatchLength`] when the counts differ, else the
    /// error of [`SparseLu::refactor`] on the first set that fails.
    fn refactor_batch<'a>(
        symbolic: &Self::Symbolic,
        numerics: &mut [Self::Numeric],
        values: impl IntoIterator<Item = &'a [f64]>,
    ) -> Result<(), FactorizeError> {
        let mut iter = values.into_iter();
        let mut count = 0;
        for numeric in numerics.iter_mut() {
            match iter.next() {
                Some(v) => {
                    count += 1;
                    Self::refactor(symbolic, numeric, v)?;
                }
                None => {
                    return Err(FactorizeError::BatchLength {
                        expected: numerics.len(),
                        got: count,
                    });
                }
            }
        }
        let extra = iter.count();
        if extra != 0 {
            return Err(FactorizeError::BatchLength {
                expected: numerics.len(),
                got: count + extra,
            });
        }
        Ok(())
    }

    /// Solves one right-hand side per numeric factor: `A_i x_i = rhs_i`.
    /// `out[i]` receives `x_i` and is resized to the dimension.
    fn solve_batch<'a>(
        numerics: &mut [Self::Numeric],
        rhs: impl IntoIterator<Item = &'a [f64]>,
        out: &mut [Vec<f64>],
    ) {
        for (numeric, (rhs, out)) in numerics.iter_mut().zip(rhs.into_iter().zip(out.iter_mut())) {
            let n = rhs.len();
            out.clear();
            out.resize(n, 0.0);
            Self::solve(numeric, rhs, out);
        }
    }
}

/// The residual of an approximate solution, as `‖b − A x‖∞` and relative to
/// the scale of the equation, `‖A‖∞ ‖x‖∞ + ‖b‖∞`.
///
/// A solution or residual with a non-finite entry (a NaN or an infinity, as
/// a solver returns for a singular matrix it did not reject) reports both
/// norms as infinite, so it fails every tolerance check `relative < tol`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Residual {
    /// `‖b − A x‖∞`.
    pub norm_inf: f64,
    /// `‖b − A x‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞)`.
    pub relative: f64,
}

impl Residual {
    /// Evaluates the residual of `x` for the matrix `(pattern, values)` and
    /// right-hand side `rhs`.
    pub fn new(pattern: &Pattern, values: &[f64], x: &[f64], rhs: &[f64]) -> Self {
        let n = pattern.n;
        // The relative residual is unchanged when `A` and `b` are scaled by
        // the same factor, so scale both down by a power of two (exact) until
        // a row sum and the denominator `‖A‖‖x‖ + ‖b‖` cannot overflow for
        // finite inputs. Without it, `s * [[1]]` with `s` near `f64::MAX`
        // overflows the denominator and the quotient collapses to zero.
        let amax = values.iter().fold(0.0f64, |m, v| f64::max(m, v.abs()));
        let bmax = rhs[..n].iter().fold(0.0f64, |m, v| f64::max(m, v.abs()));
        let big = f64::max(amax, bmax);
        let shift = if big.is_finite() && big > 0.0 {
            // 2 * (n + 1) bounds a row sum plus the `‖b‖` term, in units of `big`.
            let e = (big.log2() + ((n + 1) as f64).log2() + 1.0).ceil();
            if e > 0.0 {
                e as i32
            } else {
                0
            }
        } else {
            0
        };
        // `2^k` can itself leave the `f64` range, so scale in two exact steps.
        let scale_by = |v: f64, k: i32| v * 2.0f64.powi(k / 2) * 2.0f64.powi(k - k / 2);
        let c = scale_by(1.0, -shift);
        let mut r: Vec<f64> = rhs[..n].iter().map(|v| v * c).collect();
        let mut row_sum = vec![0.0; n];
        for col in 0..n {
            for t in pattern.col_ptr[col] as usize..pattern.col_ptr[col + 1] as usize {
                let a = values[t] * c;
                let row = pattern.row_idx[t] as usize;
                r[row] -= a * x[col];
                row_sum[row] += a.abs();
            }
        }
        if x[..n].iter().chain(&r).any(|v| !v.is_finite()) {
            return Self::NON_FINITE;
        }
        let a_inf = row_sum.iter().fold(0.0f64, |m, v| f64::max(m, *v));
        let scaled_norm = r.iter().fold(0.0f64, |m, v| f64::max(m, v.abs()));
        let scale = a_inf * x[..n].iter().fold(0.0f64, |m, v| f64::max(m, v.abs()))
            + rhs[..n]
                .iter()
                .fold(0.0f64, |m, v| f64::max(m, (v * c).abs()));
        let relative = if scale > 0.0 {
            scaled_norm / scale
        } else {
            scale_by(scaled_norm, shift)
        };
        let norm_inf = scale_by(scaled_norm, shift);
        if !relative.is_finite() || !norm_inf.is_finite() {
            return Self::NON_FINITE;
        }
        Self { norm_inf, relative }
    }

    /// The largest relative residual of a batch. A non-finite member makes
    /// the result infinite rather than being skipped, as `f64::max` would
    /// skip a NaN.
    pub fn worst_relative(residuals: impl IntoIterator<Item = Residual>) -> f64 {
        residuals.into_iter().fold(0.0f64, |worst, r| {
            if r.relative.is_nan() {
                f64::INFINITY
            } else {
                worst.max(r.relative)
            }
        })
    }

    const NON_FINITE: Self = Self {
        norm_inf: f64::INFINITY,
        relative: f64::INFINITY,
    };
}
