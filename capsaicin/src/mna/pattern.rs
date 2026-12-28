//! The sparsity pattern of the system matrix, and the values kept in it.
//!
//! The pattern is computed once per circuit, in compressed sparse column
//! form: for each column, the rows that hold an entry, in ascending order.
//! A matrix entry is addressed by its *slot*, the index of that entry in
//! the value array. Every stamp stores its slots at setup, so writing a
//! value is one addition to a known index: no search, no allocation.
//!
//! The pattern is shared: a [`Matrix`] holds an [`Arc`] to it, and any
//! number of matrices, real or complex, can be built over the same one.

use std::fmt;
use std::ops::AddAssign;
use std::ops::Range;
use std::sync::Arc;

use super::scalar::Scalar;

/// An index that does not exist. A stamp entry whose row or column is the
/// ground node has no slot, and the ground node has no unknown; a write to
/// [`NO_SLOT`] is dropped.
pub const NO_SLOT: u32 = u32::MAX;

/// The positions of the nonzero entries of a square matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    dimension: usize,
    /// `column_ptr[c]..column_ptr[c + 1]` is the range of [`rows`](Self::rows)
    /// that holds column `c`. Its length is `dimension + 1`.
    column_ptr: Vec<u32>,
    /// The row of each entry, column by column, ascending within a column.
    rows: Vec<u32>,
}

impl Pattern {
    /// The pattern that holds exactly `entries`, a list of `(row, column)`
    /// pairs. Repeats are kept once. An entry whose row or column is
    /// [`NO_SLOT`] is dropped.
    pub fn from_entries(dimension: usize, entries: impl IntoIterator<Item = (u32, u32)>) -> Self {
        let mut list: Vec<(u32, u32)> = entries
            .into_iter()
            .filter(|&(row, col)| row != NO_SLOT && col != NO_SLOT)
            .map(|(row, col)| (col, row))
            .collect();
        for &(col, row) in &list {
            assert!(
                (col as usize) < dimension && (row as usize) < dimension,
                "entry ({row}, {col}) is outside a {dimension} x {dimension} matrix"
            );
        }
        list.sort_unstable();
        list.dedup();

        let mut column_ptr = vec![0u32; dimension + 1];
        for &(col, _) in &list {
            column_ptr[col as usize + 1] += 1;
        }
        for col in 0..dimension {
            column_ptr[col + 1] += column_ptr[col];
        }
        let rows = list.iter().map(|&(_, row)| row).collect();
        Self {
            dimension,
            column_ptr,
            rows,
        }
    }

    /// The number of rows and columns.
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// The number of entries.
    pub fn nonzeros(&self) -> usize {
        self.rows.len()
    }

    /// `column_ptr[c]..column_ptr[c + 1]` is the slot range of column `c`.
    pub fn column_ptr(&self) -> &[u32] {
        &self.column_ptr
    }

    /// The row of each entry, column by column, ascending within a column.
    pub fn rows(&self) -> &[u32] {
        &self.rows
    }

    /// The slot range of column `col`.
    pub fn column(&self, col: usize) -> Range<usize> {
        self.column_ptr[col] as usize..self.column_ptr[col + 1] as usize
    }

    /// The row of `slot`.
    pub fn row_of_slot(&self, slot: u32) -> u32 {
        self.rows[slot as usize]
    }

    /// The slot of the entry `(row, col)`, or `None` when the pattern does
    /// not hold it or either index is [`NO_SLOT`].
    pub fn slot(&self, row: u32, col: u32) -> Option<u32> {
        if row == NO_SLOT || col == NO_SLOT {
            return None;
        }
        let range = self.column(col as usize);
        let found = self.rows[range.clone()].binary_search(&row).ok()?;
        Some((range.start + found) as u32)
    }

    /// Like [`slot`](Self::slot), with [`NO_SLOT`] instead of `None`.
    pub(crate) fn slot_or_ground(&self, row: u32, col: u32) -> u32 {
        let slot = self.slot(row, col).unwrap_or(NO_SLOT);
        debug_assert!(
            slot != NO_SLOT || row == NO_SLOT || col == NO_SLOT,
            "entry ({row}, {col}) is missing from the pattern"
        );
        slot
    }

    /// Every entry as `(row, col, slot)`, column by column.
    pub fn entries(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        (0..self.dimension).flat_map(|col| {
            let start = self.column_ptr[col];
            self.rows[self.column(col)]
                .iter()
                .enumerate()
                .map(move |(k, &row)| (row, col as u32, start + k as u32))
        })
    }

    /// `true` when the pattern holds `(row, col)` whenever it holds
    /// `(col, row)`. Resistors, capacitors, inductors, couplings and voltage
    /// sources produce such a pattern; the controlled sources need not.
    pub fn is_structurally_symmetric(&self) -> bool {
        self.entries()
            .all(|(row, col, _)| self.slot(col, row).is_some())
    }
}

/// The values of one system, `A x = b`: the entries of `A` in the slots of
/// a shared [`Pattern`], and `b`.
pub struct Matrix<T> {
    pattern: Arc<Pattern>,
    values: Vec<T>,
    rhs: Vec<T>,
}

impl<T: Scalar> Matrix<T> {
    /// A zero matrix and a zero right-hand side over `pattern`.
    pub fn zeros(pattern: Arc<Pattern>) -> Self {
        Self::filled(pattern, T::ZERO)
    }

    /// The pattern the values are stored in.
    pub fn pattern(&self) -> &Pattern {
        &self.pattern
    }

    /// The number of rows and columns, which is also the length of the
    /// right-hand side.
    pub fn dimension(&self) -> usize {
        self.pattern.dimension()
    }

    /// Sets every value to zero. Allocates nothing.
    pub fn clear(&mut self) {
        self.values.fill(T::ZERO);
        self.rhs.fill(T::ZERO);
    }

    /// The entry `(row, col)`, zero when the pattern does not hold it.
    pub fn get(&self, row: usize, col: usize) -> T {
        match self.pattern.slot(row as u32, col as u32) {
            Some(slot) => self.values[slot as usize],
            None => T::ZERO,
        }
    }

    /// The right-hand side of `unknown`.
    pub fn rhs(&self, unknown: usize) -> T {
        self.rhs[unknown]
    }

    /// Every entry, in slot order, for a solver to refactor in place.
    pub fn values_mut(&mut self) -> &mut [T] {
        &mut self.values
    }

    /// The right-hand side, one value per unknown.
    pub fn rhs_values(&self) -> &[T] {
        &self.rhs
    }

    /// The right-hand side, for an analysis to write its excitation into.
    pub fn rhs_values_mut(&mut self) -> &mut [T] {
        &mut self.rhs
    }

    /// The matrix as a dense row-major table, for tests and reports.
    pub fn to_dense(&self) -> Vec<Vec<T>> {
        (0..self.dimension())
            .map(|row| {
                (0..self.dimension())
                    .map(|col| self.get(row, col))
                    .collect()
            })
            .collect()
    }
}

impl<T: Clone> Matrix<T> {
    pub(crate) fn filled(pattern: Arc<Pattern>, value: T) -> Self {
        Self {
            values: vec![value.clone(); pattern.nonzeros()],
            rhs: vec![value; pattern.dimension()],
            pattern,
        }
    }
}

impl<T: AddAssign> Matrix<T> {
    /// Adds `value` to the entry in `slot`. A [`NO_SLOT`] writes nothing.
    #[inline]
    pub fn add(&mut self, slot: u32, value: T) {
        if slot != NO_SLOT {
            self.values[slot as usize] += value;
        }
    }

    /// Adds `value` to the right-hand side of `unknown`. A [`NO_SLOT`]
    /// writes nothing.
    #[inline]
    pub fn add_rhs(&mut self, unknown: u32, value: T) {
        if unknown != NO_SLOT {
            self.rhs[unknown as usize] += value;
        }
    }
}

impl<T> Matrix<T> {
    /// Every entry, in slot order: column by column, ascending row within
    /// a column.
    pub fn values(&self) -> &[T] {
        &self.values
    }
}

impl<T: Scalar> Clone for Matrix<T> {
    fn clone(&self) -> Self {
        Self {
            pattern: Arc::clone(&self.pattern),
            values: self.values.clone(),
            rhs: self.rhs.clone(),
        }
    }
}

impl<T: Scalar> fmt::Debug for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.dimension();
        writeln!(f, "Matrix {n} x {n}, {} entries:", self.pattern.nonzeros())?;
        for row in 0..n {
            write!(f, "  [")?;
            for col in 0..n {
                write!(f, " {:?},", self.get(row, col))?;
            }
            writeln!(f, "] | {:?}", self.rhs[row])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern() -> Pattern {
        Pattern::from_entries(
            4,
            [
                (2, 0),
                (0, 0),
                (1, 0),
                (0, 0),
                (3, 1),
                (0, 2),
                (NO_SLOT, 1),
                (2, NO_SLOT),
            ],
        )
    }

    #[test]
    fn entries_are_sorted_deduplicated_and_counted() {
        let p = pattern();
        assert_eq!(p.dimension(), 4);
        assert_eq!(p.nonzeros(), 5);
        assert_eq!(p.column_ptr(), &[0, 3, 4, 5, 5]);
        assert_eq!(p.rows(), &[0, 1, 2, 3, 0]);
    }

    #[test]
    fn slots_are_found_or_absent() {
        let p = pattern();
        assert_eq!(p.slot(0, 0), Some(0));
        assert_eq!(p.slot(2, 0), Some(2));
        assert_eq!(p.slot(3, 1), Some(3));
        assert_eq!(p.slot(0, 3), None);
        assert_eq!(p.slot(1, 1), None);
        assert_eq!(p.slot(NO_SLOT, 0), None);
        assert_eq!(p.row_of_slot(4), 0);
        assert_eq!(p.column(1), 3..4);
        assert_eq!(p.column(3), 5..5);
    }

    #[test]
    fn entries_iterate_by_column() {
        let p = pattern();
        let listed: Vec<_> = p.entries().collect();
        assert_eq!(
            listed,
            vec![(0, 0, 0), (1, 0, 1), (2, 0, 2), (3, 1, 3), (0, 2, 4)]
        );
    }

    #[test]
    fn symmetry_is_structural() {
        let symmetric = Pattern::from_entries(3, [(0, 1), (1, 0), (0, 2), (2, 0), (1, 1)]);
        assert!(symmetric.is_structurally_symmetric());
        assert!(!pattern().is_structurally_symmetric());
        assert!(Pattern::from_entries(0, []).is_structurally_symmetric());
    }

    #[test]
    fn an_empty_pattern_has_no_entries() {
        let p = Pattern::from_entries(0, []);
        assert_eq!(p.column_ptr(), &[0]);
        assert_eq!(p.nonzeros(), 0);
    }

    #[test]
    #[should_panic(expected = "outside a 2 x 2 matrix")]
    fn an_entry_outside_the_matrix_is_an_error() {
        Pattern::from_entries(2, [(2, 0)]);
    }

    #[test]
    fn values_are_written_through_slots() {
        let p = Arc::new(pattern());
        let mut m = Matrix::<f64>::zeros(Arc::clone(&p));
        assert_eq!(m.values(), &[0.0; 5]);
        m.add(0, 1.5);
        m.add(0, 0.5);
        m.add(NO_SLOT, 100.0);
        m.add_rhs(1, 2.0);
        m.add_rhs(NO_SLOT, 100.0);
        assert_eq!(m.get(0, 0), 2.0);
        assert_eq!(m.get(0, 1), 0.0);
        assert_eq!(m.rhs(1), 2.0);
        assert_eq!(m.rhs(0), 0.0);

        let mut c = Matrix::<super::super::scalar::Complex>::zeros(Arc::clone(&p));
        c.add(3, super::super::scalar::Complex::I);
        assert_eq!(c.get(3, 1), super::super::scalar::Complex::I);
        assert_eq!(c.pattern(), m.pattern());

        m.clear();
        assert_eq!(m.values(), &[0.0; 5]);
        assert_eq!(m.rhs_values(), &[0.0; 4]);
        assert_eq!(m.to_dense(), vec![vec![0.0; 4]; 4]);
    }
}
