//! In-house sparse LU: block triangular form, minimum-degree ordering and
//! the left-looking LU of J. R. Gilbert and T. Peierls (Sparse partial
//! pivoting in time proportional to arithmetic operations, SIAM J. Sci.
//! Stat. Comput. 9(5), 1988), in the design T. A. Davis and
//! E. Palamadai Natarajan describe for circuit matrices (Algorithm 907:
//! KLU, a sparse LU factorization for circuit simulation, ACM TOMS 37(3),
//! 2010) and T. A. Davis, Direct Methods for Sparse Linear Systems, 2006,
//! chapters 5 and 7. Written from those publications; no solver source was
//! consulted.
//!
//! The pattern is permuted to block upper triangular form, each diagonal
//! block is ordered by minimum degree with its matched diagonal kept on the
//! diagonal, and every block is factored column by column: the reach of the
//! column in the graph of `L` gives its pattern, and the numeric column is
//! reduced by the earlier columns in that reach. The pivot is the matched
//! diagonal entry unless its magnitude falls below a threshold times the
//! largest magnitude in the reduced column, in which case the largest entry
//! is taken; the magnitude of a complex entry is its modulus. A
//! refactorization keeps the pivots and the pattern of the first
//! factorization and redoes only the arithmetic.
//!
//! The elimination is written once for real and complex values:
//! [`LeftLooking`] and [`ComplexLeftLooking`] share the [`Symbolic`] phase,
//! which looks at the pattern alone.

use super::btf::BlockTriangular;
use super::min_degree::minimum_degree;
use super::{check_solve_lengths, AnalyzeError, FactorizeError, Field, Pattern, SparseLu};
use crate::mna::Complex;
use std::sync::Arc;

/// The pivot threshold: the diagonal entry is taken when it is at least this
/// fraction of the largest entry of the reduced column.
pub const PIVOT_THRESHOLD: f64 = 0.1;

/// The in-house left-looking sparse LU.
#[derive(Clone, Copy, Debug, Default)]
pub struct LeftLooking;

/// The in-house left-looking sparse LU for complex values.
#[derive(Clone, Copy, Debug, Default)]
pub struct ComplexLeftLooking;

/// The ordering and the symbolic analysis of one pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct Symbolic {
    n: usize,
    row_perm: Vec<u32>,
    col_perm: Vec<u32>,
    block_ptr: Vec<u32>,
    blocks: Vec<BlockSymbolic>,
}

/// One diagonal block in its ordered form, with the off-diagonal entries
/// that lie above it.
#[derive(Clone, Debug, PartialEq)]
struct BlockSymbolic {
    n: usize,
    b_ptr: Vec<u32>,
    b_row: Vec<u32>,
    b_val: Vec<u32>,
    off_ptr: Vec<u32>,
    off_col: Vec<u32>,
    off_val: Vec<u32>,
    /// The off-diagonal entries grouped by column: group `g` is the slots
    /// `grp_slot[grp_ptr[g]..grp_ptr[g + 1]]` of `off_val`, with the block row
    /// of each in `grp_row`. Each group is one column of the block's rows of `U`.
    grp_ptr: Vec<u32>,
    grp_slot: Vec<u32>,
    grp_row: Vec<u32>,
    order: Vec<u32>,
}

/// The numeric factors of one value set: the pattern of `L` and `U` as the
/// first factorization found them, their values, the off-diagonal blocks,
/// and the workspace that a refactorization and a solve reuse.
#[derive(Clone, Debug, PartialEq)]
pub struct Numeric<T = f64> {
    symbolic: Arc<Symbolic>,
    blocks: Vec<BlockNumeric<T>>,
    perm_x: Vec<T>,
    quality: FactorQuality,
}

#[derive(Clone, Debug, PartialEq)]
struct BlockNumeric<T> {
    col_ptr: Vec<u32>,
    rows: Vec<u32>,
    vals: Vec<T>,
    u_len: Vec<u32>,
    reach_ptr: Vec<u32>,
    reach: Vec<u32>,
    scatter: Vec<u32>,
    pivot_pos: Vec<u32>,
    off_x: Vec<T>,
    x: Vec<T>,
    mark: Vec<u32>,
    max_u: f64,
    min_ratio: f64,
    work: PivotWork,
}

/// The scratch of a factorization that chooses pivots, kept with the factors
/// so that choosing them again reuses it.
#[derive(Clone, Debug, Default, PartialEq)]
struct PivotWork {
    pos: Vec<i64>,
    pivot: Vec<u32>,
    visited: Vec<u32>,
    topo: Vec<u32>,
    stack: Vec<(u32, u32)>,
    touched: Vec<u32>,
}

/// What the factorization saw of the matrix and its factors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactorQuality {
    pub max_abs_a: f64,
    pub max_abs_u: f64,
    pub min_pivot_ratio: f64,
}

impl FactorQuality {
    /// The pivot growth: the largest magnitude in `U` over the largest in
    /// the matrix. A large growth warns of cancellation in the factors.
    pub fn pivot_growth(&self) -> f64 {
        if self.max_abs_a > 0.0 {
            self.max_abs_u / self.max_abs_a
        } else {
            self.max_abs_u
        }
    }

    /// Whether any pivot of the last factorization is below the threshold,
    /// so [`SparseLu::factor`] should choose new pivots.
    pub fn needs_refactor(&self) -> bool {
        self.min_pivot_ratio < PIVOT_THRESHOLD
    }
}

impl Symbolic {
    /// The dimension of the matrix.
    pub fn n(&self) -> usize {
        self.n
    }

    /// The number of diagonal blocks of the block triangular form.
    pub fn block_count(&self) -> usize {
        self.block_ptr.len() - 1
    }

    /// The size of the largest diagonal block.
    pub fn largest_block(&self) -> usize {
        self.block_ptr
            .windows(2)
            .map(|w| (w[1] - w[0]) as usize)
            .max()
            .unwrap_or(0)
    }

    /// The row permutation: row `row_perm[k]` of `A` is row `k` of the
    /// permuted matrix.
    pub fn row_perm(&self) -> &[u32] {
        &self.row_perm
    }

    /// The column permutation: column `col_perm[k]` of `A` is column `k` of
    /// the permuted matrix.
    pub fn col_perm(&self) -> &[u32] {
        &self.col_perm
    }

    /// Undo the minimum-degree order within the block, then the block
    /// triangular permutation of the original columns.
    fn original_column(&self, column: usize) -> usize {
        let block = self
            .block_ptr
            .partition_point(|&start| start as usize <= column)
            - 1;
        let start = self.block_ptr[block] as usize;
        let local = self.blocks[block].order[column - start] as usize;
        self.col_perm[start + local] as usize
    }

    /// Translates an error of block `block`, whose `Singular` column is the
    /// block-local position in the block's own ordering, to the column of the
    /// whole permuted matrix in the solver's order, as
    /// [`FactorizeError::Singular`] documents: the block's first column plus
    /// the local position.
    fn global(&self, block: usize, error: FactorizeError) -> FactorizeError {
        match error {
            FactorizeError::Singular { column } => FactorizeError::Singular {
                column: self.block_ptr[block] as usize + column,
            },
            other => other,
        }
    }
}

impl<T: Copy> Numeric<T> {
    /// The sizes and pivots of the last factorization.
    pub fn quality(&self) -> FactorQuality {
        self.quality
    }

    /// The number of entries in `L` and `U`, the diagonal included.
    pub fn factor_nnz(&self) -> usize {
        self.blocks.iter().map(|b| b.rows.len()).sum()
    }

    /// Copies of the values of `L` and `U`, block by block.
    pub fn factor_values(&self) -> Vec<T> {
        let mut all = Vec::new();
        for block in &self.blocks {
            all.extend_from_slice(&block.vals);
        }
        all
    }
}

impl SparseLu for LeftLooking {
    type Value = f64;
    type Symbolic = Arc<Symbolic>;
    type Numeric = Numeric<f64>;

    fn analyze(pattern: &Pattern) -> Result<Arc<Symbolic>, AnalyzeError> {
        analyze(pattern)
    }

    fn original_column(symbolic: &Self::Symbolic, column: usize) -> usize {
        symbolic.original_column(column)
    }

    fn factor(symbolic: &Arc<Symbolic>, values: &[f64]) -> Result<Numeric<f64>, FactorizeError> {
        factor(symbolic, values)
    }

    fn refactor(
        symbolic: &Arc<Symbolic>,
        numeric: &mut Numeric<f64>,
        values: &[f64],
    ) -> Result<(), FactorizeError> {
        update_blocks(symbolic, numeric, values, refactor_block)
    }

    fn repivot(
        symbolic: &Arc<Symbolic>,
        numeric: &mut Numeric<f64>,
        values: &[f64],
    ) -> Result<(), FactorizeError> {
        update_blocks(symbolic, numeric, values, first_factor)
    }

    fn needs_new_pivots(numeric: &Numeric<f64>) -> bool {
        numeric.quality.needs_refactor()
    }

    fn solve(numeric: &mut Numeric<f64>, rhs: &[f64], out: &mut [f64]) {
        solve(numeric, rhs, out);
    }
}

impl SparseLu for ComplexLeftLooking {
    type Value = Complex;
    type Symbolic = Arc<Symbolic>;
    type Numeric = Numeric<Complex>;

    fn analyze(pattern: &Pattern) -> Result<Arc<Symbolic>, AnalyzeError> {
        analyze(pattern)
    }

    fn original_column(symbolic: &Self::Symbolic, column: usize) -> usize {
        symbolic.original_column(column)
    }

    fn factor(
        symbolic: &Arc<Symbolic>,
        values: &[Complex],
    ) -> Result<Numeric<Complex>, FactorizeError> {
        factor(symbolic, values)
    }

    fn refactor(
        symbolic: &Arc<Symbolic>,
        numeric: &mut Numeric<Complex>,
        values: &[Complex],
    ) -> Result<(), FactorizeError> {
        update_blocks(symbolic, numeric, values, refactor_block)
    }

    fn repivot(
        symbolic: &Arc<Symbolic>,
        numeric: &mut Numeric<Complex>,
        values: &[Complex],
    ) -> Result<(), FactorizeError> {
        update_blocks(symbolic, numeric, values, first_factor)
    }

    fn needs_new_pivots(numeric: &Numeric<Complex>) -> bool {
        numeric.quality.needs_refactor()
    }

    fn solve(numeric: &mut Numeric<Complex>, rhs: &[Complex], out: &mut [Complex]) {
        solve(numeric, rhs, out);
    }
}

/// The symbolic phase, which both value types share.
fn analyze(pattern: &Pattern) -> Result<Arc<Symbolic>, AnalyzeError> {
    let n = pattern.n;
    let btf = BlockTriangular::compute(pattern)?;
    let mut inv_row = vec![0u32; n];
    let mut inv_col = vec![0u32; n];
    for (k, &r) in btf.row_perm.iter().enumerate() {
        inv_row[r as usize] = k as u32;
    }
    for (k, &c) in btf.col_perm.iter().enumerate() {
        inv_col[c as usize] = k as u32;
    }

    let nnz = pattern.nnz();
    let mut b_ptr = vec![0u32; n + 1];
    for c in 0..n {
        b_ptr[inv_col[c] as usize + 1] = pattern.col_ptr[c + 1] - pattern.col_ptr[c];
    }
    for i in 1..=n {
        b_ptr[i] += b_ptr[i - 1];
    }
    let mut b_row = vec![0u32; nnz];
    let mut b_val = vec![0u32; nnz];
    let mut fill = b_ptr[..n].to_vec();
    for c in 0..n {
        let pc = inv_col[c] as usize;
        for t in pattern.col_ptr[c] as usize..pattern.col_ptr[c + 1] as usize {
            let slot = fill[pc] as usize;
            b_row[slot] = inv_row[pattern.row_idx[t] as usize];
            b_val[slot] = t as u32;
            fill[pc] += 1;
        }
    }

    let mut block_of = vec![0u32; n];
    for (i, w) in btf.block_ptr.windows(2).enumerate() {
        for b in &mut block_of[w[0] as usize..w[1] as usize] {
            *b = i as u32;
        }
    }
    let mut off: Vec<Vec<(u32, u32, u32)>> = vec![Vec::new(); btf.block_count()];
    for pc in 0..n {
        for t in b_ptr[pc] as usize..b_ptr[pc + 1] as usize {
            let r = b_row[t] as usize;
            if block_of[r] < block_of[pc] {
                off[block_of[r] as usize].push((r as u32, pc as u32, b_val[t]));
            }
        }
    }

    let mut blocks = Vec::with_capacity(btf.block_count());
    for i in 0..btf.block_count() {
        let g0 = btf.block_ptr[i] as usize;
        let g1 = btf.block_ptr[i + 1] as usize;
        let nb = g1 - g0;
        let mut d_ptr = vec![0u32; nb + 1];
        let mut d_row = Vec::new();
        let mut d_val = Vec::new();
        for k in 0..nb {
            let pc = g0 + k;
            for t in b_ptr[pc] as usize..b_ptr[pc + 1] as usize {
                let r = b_row[t] as usize;
                if (g0..g1).contains(&r) {
                    d_row.push((r - g0) as u32);
                    d_val.push(b_val[t]);
                }
            }
            d_ptr[k + 1] = d_row.len() as u32;
        }
        let order = minimum_degree(nb, &d_ptr, &d_row);
        let off = &off[i];
        let mut inv_order = vec![0u32; nb];
        for (k, &o) in order.iter().enumerate() {
            inv_order[o as usize] = k as u32;
        }
        let mut s_ptr = vec![0u32; nb + 1];
        for k in 0..nb {
            s_ptr[inv_order[k] as usize + 1] = d_ptr[k + 1] - d_ptr[k];
        }
        for k in 1..=nb {
            s_ptr[k] += s_ptr[k - 1];
        }
        let mut s_row = vec![0u32; d_row.len()];
        let mut s_val = vec![0u32; d_row.len()];
        let mut fill = s_ptr[..nb].to_vec();
        for k in 0..nb {
            let pc = inv_order[k] as usize;
            for t in d_ptr[k] as usize..d_ptr[k + 1] as usize {
                let slot = fill[pc] as usize;
                s_row[slot] = inv_order[d_row[t] as usize];
                s_val[slot] = d_val[t];
                fill[pc] += 1;
            }
        }
        let mut off_ptr = vec![0u32; nb + 1];
        for &(r, _, _) in off.iter() {
            off_ptr[inv_order[r as usize - g0] as usize + 1] += 1;
        }
        for k in 1..=nb {
            off_ptr[k] += off_ptr[k - 1];
        }
        let mut off_col = vec![0u32; off.len()];
        let mut off_val = vec![0u32; off.len()];
        let mut fill = off_ptr[..nb].to_vec();
        for &(r, c, v) in off.iter() {
            let row = inv_order[r as usize - g0] as usize;
            let slot = fill[row] as usize;
            off_col[slot] = c;
            off_val[slot] = v;
            fill[row] += 1;
        }
        let mut by_col: Vec<(u32, u32, u32)> = Vec::with_capacity(off.len());
        for r in 0..nb {
            let (lo, hi) = (off_ptr[r] as usize, off_ptr[r + 1] as usize);
            for (t, &c) in off_col.iter().enumerate().take(hi).skip(lo) {
                by_col.push((c, t as u32, r as u32));
            }
        }
        by_col.sort_unstable();
        let mut grp_ptr = vec![0u32];
        for (i, e) in by_col.iter().enumerate() {
            if i > 0 && by_col[i - 1].0 != e.0 {
                grp_ptr.push(i as u32);
            }
        }
        if !by_col.is_empty() {
            grp_ptr.push(by_col.len() as u32);
        }
        let grp_slot = by_col.iter().map(|e| e.1).collect();
        let grp_row = by_col.iter().map(|e| e.2).collect();
        blocks.push(BlockSymbolic {
            n: nb,
            b_ptr: s_ptr,
            b_row: s_row,
            b_val: s_val,
            off_ptr,
            off_col,
            off_val,
            grp_ptr,
            grp_slot,
            grp_row,
            order,
        });
    }

    Ok(Arc::new(Symbolic {
        n,
        row_perm: btf.row_perm,
        col_perm: btf.col_perm,
        block_ptr: btf.block_ptr,
        blocks,
    }))
}

/// The most factor entries a block reserves for later pivot sequences.
const RESERVE_LIMIT: usize = 1 << 28;

/// A bound on the fill of a block under every row pivoting: the symbolic
/// row merge of A. George and E. Ng (An implementation of Gaussian
/// elimination with partial pivoting for sparse systems, SIAM J. Sci. Stat.
/// Comput. 6(2), 1985). Step `k` has as candidate rows those that start at
/// column `k` and those its children left over; their union bounds row `k`
/// of `U`, and all but the pivot bound column `k` of `L`. Returns the
/// entries of `L` and `U` with the diagonal, and those of `U` without it, or
/// `None` past [`RESERVE_LIMIT`].
fn fill_bound(block: &BlockSymbolic) -> Option<(usize, usize)> {
    let n = block.n;
    // The first column of each row.
    let mut first = vec![n; n];
    // The entries of each row, listed under its first column.
    let mut starting: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut candidates = vec![0usize; n];
    for k in 0..n {
        for &row in &block.b_row[block.b_ptr[k] as usize..block.b_ptr[k + 1] as usize] {
            let row = row as usize;
            if first[row] == n {
                first[row] = k;
                candidates[k] += 1;
            }
            starting[first[row]].push(k as u32);
        }
    }
    let mut children: Vec<Vec<Vec<u32>>> = vec![Vec::new(); n];
    let mut mark = vec![n; n];
    let (mut entries, mut upper) = (0usize, 0usize);
    for k in 0..n {
        let mut merged = Vec::new();
        let below = std::mem::take(&mut children[k]);
        let own = std::mem::take(&mut starting[k]);
        for &column in own.iter().chain(below.iter().flatten()) {
            let column = column as usize;
            if column > k && mark[column] != k {
                mark[column] = k;
                merged.push(column as u32);
            }
        }
        let rows = candidates[k].max(1);
        entries = entries.saturating_add(merged.len() + rows);
        upper = upper.saturating_add(merged.len());
        if entries > RESERVE_LIMIT {
            return None;
        }
        if let Some(&parent) = merged.iter().min() {
            candidates[parent as usize] += rows - 1;
            children[parent as usize].push(merged);
        }
    }
    Some((entries, upper))
}

fn factor<T: Field>(symbolic: &Arc<Symbolic>, values: &[T]) -> Result<Numeric<T>, FactorizeError> {
    let mut blocks = Vec::with_capacity(symbolic.blocks.len());
    for (i, block) in symbolic.blocks.iter().enumerate() {
        let mut numeric = BlockNumeric::new(block);
        first_factor(block, values, &mut numeric).map_err(|e| symbolic.global(i, e))?;
        numeric.reserve_fill(block);
        blocks.push(numeric);
    }
    let quality = combine_quality(values, &blocks);
    Ok(Numeric {
        symbolic: Arc::clone(symbolic),
        blocks,
        perm_x: vec![T::ZERO; symbolic.n],
        quality,
    })
}

/// Factors every block of `numeric` in place with `update`, the traversal
/// that [`SparseLu::refactor`] and [`SparseLu::repivot`] share. On an error
/// the factors are incomplete and must be discarded.
fn update_blocks<T: Field>(
    symbolic: &Arc<Symbolic>,
    numeric: &mut Numeric<T>,
    values: &[T],
    mut update: impl FnMut(&BlockSymbolic, &[T], &mut BlockNumeric<T>) -> Result<(), FactorizeError>,
) -> Result<(), FactorizeError> {
    debug_assert!(Arc::ptr_eq(symbolic, &numeric.symbolic));
    for (i, (block, numeric)) in symbolic
        .blocks
        .iter()
        .zip(numeric.blocks.iter_mut())
        .enumerate()
    {
        update(block, values, numeric).map_err(|e| symbolic.global(i, e))?;
    }
    numeric.quality = combine_quality(values, &numeric.blocks);
    Ok(())
}

fn solve<T: Field>(numeric: &mut Numeric<T>, rhs: &[T], out: &mut [T]) {
    let symbolic = numeric.symbolic.as_ref();
    check_solve_lengths(symbolic.n, rhs, out);
    let perm_x = &mut numeric.perm_x[..];
    for (i, (block, numeric)) in symbolic
        .blocks
        .iter()
        .zip(numeric.blocks.iter_mut())
        .enumerate()
        .rev()
    {
        let g0 = symbolic.block_ptr[i] as usize;
        let nb = block.n;
        {
            let BlockNumeric {
                x,
                off_x,
                pivot_pos,
                ..
            } = numeric;
            for r in 0..nb {
                let equation = g0 + block.order[r] as usize;
                let mut acc = rhs[symbolic.row_perm[equation] as usize];
                for t in block.off_ptr[r] as usize..block.off_ptr[r + 1] as usize {
                    acc -= off_x[t] * perm_x[block.off_col[t] as usize];
                }
                x[pivot_pos[r] as usize] = acc;
            }
        }
        solve_block(numeric);
        for k in 0..nb {
            perm_x[g0 + block.order[k] as usize] = numeric.x[k];
        }
    }
    for (p, &c) in symbolic.col_perm.iter().enumerate() {
        out[c as usize] = perm_x[p];
    }
}

/// Solves one block in place in its workspace, with column sweeps: `L`
/// forward, then `U` backward.
fn solve_block<T: Field>(numeric: &mut BlockNumeric<T>) {
    let n = numeric.u_len.len();
    let BlockNumeric {
        col_ptr,
        rows,
        vals,
        u_len,
        x,
        ..
    } = numeric;
    for k in 0..n {
        let xk = x[k];
        for t in (col_ptr[k] + u_len[k] + 1) as usize..col_ptr[k + 1] as usize {
            x[rows[t] as usize] -= vals[t] * xk;
        }
    }
    for k in (0..n).rev() {
        let diag = (col_ptr[k] + u_len[k]) as usize;
        let xk = x[k] / vals[diag];
        x[k] = xk;
        for t in col_ptr[k] as usize..diag {
            x[rows[t] as usize] -= vals[t] * xk;
        }
    }
}

fn combine_quality<T: Field>(values: &[T], blocks: &[BlockNumeric<T>]) -> FactorQuality {
    FactorQuality {
        max_abs_a: max_abs(values),
        max_abs_u: blocks.iter().map(|b| b.max_u).fold(0.0, f64::max),
        min_pivot_ratio: blocks
            .iter()
            .map(|b| b.min_ratio)
            .fold(f64::INFINITY, f64::min),
    }
}

fn max_abs<T: Field>(values: &[T]) -> f64 {
    values.iter().fold(0.0f64, |m, v| f64::max(m, v.modulus()))
}

/// The largest magnitude among the entries above a block once its rows are
/// eliminated by `L`: each column of them goes through the forward sweep of
/// the solve. Uses `x` as scratch and allocates nothing.
#[allow(clippy::too_many_arguments)]
fn max_abs_off_u<T: Field>(
    block: &BlockSymbolic,
    col_ptr: &[u32],
    rows: &[u32],
    vals: &[T],
    u_len: &[u32],
    pivot_pos: &[u32],
    off_x: &[T],
    x: &mut [T],
) -> f64 {
    let n = block.n;
    let mut max_u: f64 = 0.0;
    for g in 0..block.grp_ptr.len().saturating_sub(1) {
        let (lo, hi) = (block.grp_ptr[g] as usize, block.grp_ptr[g + 1] as usize);
        let mut first = n;
        for i in lo..hi {
            first = first.min(pivot_pos[block.grp_row[i] as usize] as usize);
        }
        x[first..n].fill(T::ZERO);
        for i in lo..hi {
            x[pivot_pos[block.grp_row[i] as usize] as usize] = off_x[block.grp_slot[i] as usize];
        }
        for k in first..n {
            let xk = x[k];
            max_u = max_u.max(xk.modulus());
            for t in (col_ptr[k] + u_len[k] + 1) as usize..col_ptr[k + 1] as usize {
                x[rows[t] as usize] -= vals[t] * xk;
            }
        }
    }
    max_u
}

impl<T: Field> BlockNumeric<T> {
    /// The storage whose size the block fixes.
    fn new(block: &BlockSymbolic) -> Self {
        let n = block.n;
        Self {
            col_ptr: Vec::with_capacity(n + 1),
            rows: Vec::new(),
            vals: Vec::new(),
            u_len: Vec::with_capacity(n),
            reach_ptr: Vec::with_capacity(n + 1),
            reach: Vec::new(),
            scatter: Vec::with_capacity(block.b_row.len()),
            pivot_pos: Vec::with_capacity(n),
            off_x: Vec::with_capacity(block.off_val.len()),
            x: vec![T::ZERO; n],
            mark: vec![0; n],
            max_u: 0.0,
            min_ratio: f64::INFINITY,
            work: PivotWork {
                pos: Vec::with_capacity(n),
                pivot: Vec::with_capacity(n),
                visited: Vec::with_capacity(n),
                topo: Vec::with_capacity(n),
                stack: Vec::with_capacity(n),
                touched: Vec::with_capacity(n),
            },
        }
    }

    /// Room for the fill of other pivot sequences: the bound of
    /// [`fill_bound`], which no sequence exceeds; the pages stay untouched
    /// until fill reaches them. A block whose bound is past
    /// [`RESERVE_LIMIT`], or cannot be reserved, gets four times the fill of
    /// this sequence where that can be had.
    fn reserve_fill(&mut self, block: &BlockSymbolic) {
        let (entries, reach) = fill_bound(block).unwrap_or((
            self.rows.len().saturating_mul(4),
            self.reach.len().saturating_mul(4),
        ));
        // A reservation that fails leaves a later sequence to allocate.
        let room = entries.saturating_sub(self.rows.len());
        let _ = self.rows.try_reserve_exact(room);
        let _ = self.vals.try_reserve_exact(room);
        let _ = self
            .reach
            .try_reserve_exact(reach.saturating_sub(self.reach.len()));
    }
}

/// Factors one block into `numeric`, choosing the pivots and recording the
/// reach of every column. Allocates only when the fill outgrows the storage.
fn first_factor<T: Field>(
    block: &BlockSymbolic,
    values: &[T],
    numeric: &mut BlockNumeric<T>,
) -> Result<(), FactorizeError> {
    let n = block.n;
    let BlockNumeric {
        col_ptr,
        rows,
        vals,
        u_len,
        reach_ptr,
        reach,
        scatter,
        pivot_pos,
        off_x,
        x,
        mark,
        max_u,
        min_ratio,
        work:
            PivotWork {
                pos,
                pivot,
                visited,
                topo,
                stack,
                touched,
            },
    } = numeric;
    pos.clear();
    pos.resize(n, -1);
    pivot.clear();
    pivot.resize(n, 0);
    visited.clear();
    visited.resize(n, 0);
    x.fill(T::ZERO);
    mark.fill(0);
    col_ptr.clear();
    col_ptr.push(0);
    rows.clear();
    vals.clear();
    u_len.clear();
    reach_ptr.clear();
    reach_ptr.push(0);
    reach.clear();
    stack.clear();
    *min_ratio = f64::INFINITY;

    for k in 0..n {
        let stamp = k as u32 + 1;
        touched.clear();
        for t in block.b_ptr[k] as usize..block.b_ptr[k + 1] as usize {
            let e = block.b_row[t];
            x[e as usize] = values[block.b_val[t] as usize];
            mark[e as usize] = stamp;
            touched.push(e);
        }

        topo.clear();
        stack.clear();
        for &e in touched.iter() {
            let s = pos[e as usize];
            if s < 0 {
                continue;
            }
            let s = s as u32;
            if visited[s as usize] == stamp {
                continue;
            }
            visited[s as usize] = stamp;
            stack.push((s, col_ptr[s as usize] + u_len[s as usize] + 1));
            while let Some(top) = stack.last_mut() {
                let j = top.0;
                if (top.1 as usize) < col_ptr[j as usize + 1] as usize {
                    let t = top.1;
                    top.1 += 1;
                    let r = rows[t as usize];
                    let p = pos[r as usize];
                    if p >= 0 && (p as u32) < k as u32 && visited[p as usize] != stamp {
                        visited[p as usize] = stamp;
                        stack.push((p as u32, col_ptr[p as usize] + u_len[p as usize] + 1));
                    }
                } else {
                    stack.pop();
                    topo.push(j);
                }
            }
        }

        for &j in topo.iter().rev() {
            let j = j as usize;
            let xj = x[pivot[j] as usize];
            for t in (col_ptr[j] + u_len[j] + 1) as usize..col_ptr[j + 1] as usize {
                let e = rows[t] as usize;
                if mark[e] != stamp {
                    mark[e] = stamp;
                    x[e] = T::ZERO;
                    touched.push(e as u32);
                }
                x[e] -= vals[t] * xj;
            }
        }

        let mut colmax: f64 = 0.0;
        let mut largest: f64 = 0.0;
        let mut piv_eq = 0u32;
        for &e in touched.iter() {
            if pos[e as usize] < 0 {
                let mag = x[e as usize].modulus();
                colmax = colmax.max(mag);
                if mag > largest {
                    largest = mag;
                    piv_eq = e;
                }
            }
        }
        if colmax == 0.0 || colmax.is_nan() {
            return Err(FactorizeError::Singular { column: k });
        }
        if pos[k] < 0 && x[k].modulus() >= PIVOT_THRESHOLD * colmax {
            piv_eq = k as u32;
        }
        pos[piv_eq as usize] = k as i64;
        pivot[k] = piv_eq;
        let piv = x[piv_eq as usize];
        *min_ratio = min_ratio.min(piv.modulus() / colmax);

        let ustart = rows.len();
        for &e in touched.iter() {
            let p = pos[e as usize];
            if p >= 0 && p < k as i64 {
                rows.push(p as u32);
                vals.push(x[e as usize]);
            }
        }
        u_len.push((rows.len() - ustart) as u32);
        rows.push(k as u32);
        vals.push(piv);
        for &e in touched.iter() {
            if e != piv_eq && pos[e as usize] < 0 {
                rows.push(e);
                vals.push(x[e as usize] / piv);
            }
        }
        col_ptr.push(rows.len() as u32);
        reach.extend_from_slice(topo);
        reach_ptr.push(reach.len() as u32);
    }

    for k in 0..n {
        for t in (col_ptr[k] + u_len[k] + 1) as usize..col_ptr[k + 1] as usize {
            rows[t] = pos[rows[t] as usize] as u32;
        }
    }
    // `U` entries and the diagonal only: the `L` multipliers are bounded by
    // the pivot threshold and are not part of the pivot growth. The entries
    // above the diagonal block are eliminated by `L` of the block, so the `U`
    // entries there are `L^-1` times them, not the raw entries.
    off_x.clear();
    off_x.extend(block.off_val.iter().map(|&v| values[v as usize]));
    pivot_pos.clear();
    pivot_pos.extend(pos.iter().map(|&p| p as u32));
    *max_u = max_abs_off_u(block, col_ptr, rows, vals, u_len, pivot_pos, off_x, x);
    for k in 0..n {
        let (lo, hi) = (col_ptr[k] as usize, (col_ptr[k] + u_len[k]) as usize);
        for v in &vals[lo..=hi] {
            *max_u = max_u.max(v.modulus());
        }
    }
    scatter.clear();
    scatter.extend(block.b_row.iter().map(|&e| pos[e as usize] as u32));
    Ok(())
}

/// Refactors one block with the pivots and the pattern of its first
/// factorization. Allocates nothing.
fn refactor_block<T: Field>(
    block: &BlockSymbolic,
    values: &[T],
    numeric: &mut BlockNumeric<T>,
) -> Result<(), FactorizeError> {
    let n = block.n;
    let BlockNumeric {
        col_ptr,
        rows,
        vals,
        u_len,
        reach_ptr,
        reach,
        scatter,
        pivot_pos,
        off_x,
        x,
        mark,
        ..
    } = numeric;
    for (t, &v) in block.off_val.iter().enumerate() {
        off_x[t] = values[v as usize];
    }
    let mut max_u: f64 = 0.0;
    let mut min_ratio = f64::INFINITY;
    for k in 0..n {
        let stamp = k as u32 + 1;
        for t in block.b_ptr[k] as usize..block.b_ptr[k + 1] as usize {
            let p = scatter[t] as usize;
            x[p] = values[block.b_val[t] as usize];
            mark[p] = stamp;
        }
        for &j in reach[reach_ptr[k] as usize..reach_ptr[k + 1] as usize]
            .iter()
            .rev()
        {
            let j = j as usize;
            let xj = x[j];
            for t in (col_ptr[j] + u_len[j] + 1) as usize..col_ptr[j + 1] as usize {
                let p = rows[t] as usize;
                if mark[p] != stamp {
                    mark[p] = stamp;
                    x[p] = T::ZERO;
                }
                x[p] -= vals[t] * xj;
            }
        }
        let diag = (col_ptr[k] + u_len[k]) as usize;
        let piv = x[k];
        let mut colmax = piv.modulus();
        for t in diag + 1..col_ptr[k + 1] as usize {
            colmax = colmax.max(x[rows[t] as usize].modulus());
        }
        if piv == T::ZERO {
            return Err(FactorizeError::Singular { column: k });
        }
        min_ratio = min_ratio.min(piv.modulus() / colmax);
        for t in col_ptr[k] as usize..diag {
            let v = x[rows[t] as usize];
            vals[t] = v;
            max_u = max_u.max(v.modulus());
        }
        vals[diag] = piv;
        max_u = max_u.max(piv.modulus());
        for t in diag + 1..col_ptr[k + 1] as usize {
            let v = x[rows[t] as usize] / piv;
            vals[t] = v;
        }
    }
    // The entries above the diagonal block, eliminated by `L`, as in
    // `first_factor`. The workspace is free again: the columns are done.
    max_u = max_u.max(max_abs_off_u(
        block, col_ptr, rows, vals, u_len, pivot_pos, off_x, x,
    ));
    numeric.max_u = max_u;
    numeric.min_ratio = min_ratio;
    Ok(())
}
