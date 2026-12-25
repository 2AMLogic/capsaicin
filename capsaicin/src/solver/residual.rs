use super::Pattern;
use std::cmp::Ordering;

/// The residual of an approximate solution, as `‖b − A x‖∞` and relative to
/// the scale of the equation, `‖A‖∞ ‖x‖∞ + ‖b‖∞`.
///
/// A non-finite input or an absolute residual that overflows reports both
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
    ///
    /// Products and row sums retain the full binary64 exponent range until
    /// the two norms are formed.
    pub fn new(pattern: &Pattern, values: &[f64], x: &[f64], rhs: &[f64]) -> Self {
        let n = pattern.n;
        let (values, x, rhs) = (&values[..pattern.nnz()], &x[..n], &rhs[..n]);
        if values.iter().chain(x).chain(rhs).any(|v| !v.is_finite()) {
            return Self::NON_FINITE;
        }
        let x_inf = Binary::from_abs(max_abs(x));

        // Link the CSC entries by row so the exact sums need only one row
        // of scratch space at a time. Entry indices fit in the CSC pointers.
        const END: u32 = u32::MAX;
        let mut row_head = vec![END; n];
        let mut row_entries = Vec::with_capacity(pattern.nnz());
        for col in 0..n {
            for entry in pattern.col_ptr[col]..pattern.col_ptr[col + 1] {
                let row = pattern.row_idx[entry as usize] as usize;
                let next = std::mem::replace(&mut row_head[row], entry);
                row_entries.push((col, next));
            }
        }

        let mut numerator = ExactSum::ZERO;
        let mut denominator = ExactSum::ZERO;
        for (&first, &b) in row_head.iter().zip(rhs) {
            let mut positive = ExactSum::ZERO;
            let mut negative = ExactSum::ZERO;
            let mut row_scale = ExactSum::ZERO;
            let b_abs = Binary::from_abs(b);
            if b.is_sign_negative() {
                negative.add(b_abs.significand.into(), b_abs.exponent);
            } else {
                positive.add(b_abs.significand.into(), b_abs.exponent);
            }
            let mut entry = first;
            while entry != END {
                let (col, next) = row_entries[entry as usize];
                let a = values[entry as usize];
                let a_abs = Binary::from_abs(a);
                let x_abs = Binary::from_abs(x[col]);
                let sum = if a.is_sign_negative() == x[col].is_sign_negative() {
                    &mut negative
                } else {
                    &mut positive
                };
                sum.add_product(a_abs, x_abs);
                // max_row(sum_j |a_ij| * ‖x‖∞) equals ‖A‖∞ * ‖x‖∞.
                row_scale.add_product(a_abs, x_inf);
                entry = next;
            }
            numerator = numerator.max(positive.abs_diff(negative));
            denominator = denominator.max(row_scale);
        }
        let b_inf = Binary::from_abs(max_abs(rhs));
        denominator.add(b_inf.significand.into(), b_inf.exponent);

        let (significand, exponent) = numerator.rounded(-1074);
        let norm_inf = scale(significand, exponent);
        if !norm_inf.is_finite() {
            return Self::NON_FINITE;
        }

        // Divide before narrowing to the f64 exponent range. Even when
        // norm_inf rounds to zero, its ratio with the scale can be large.
        let (num, num_exp) = numerator.rounded(ExactSum::MIN_EXPONENT);
        let (den, den_exp) = denominator.rounded(ExactSum::MIN_EXPONENT);
        let relative = if num == 0.0 {
            0.0
        } else {
            scale(num / den, num_exp - den_exp)
        };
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

fn max_abs(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |max, value| max.max(value.abs()))
}

fn scale(value: f64, exponent: i32) -> f64 {
    // A single power of two can overflow or underflow before multiplication.
    let half = exponent / 2;
    value * 2.0f64.powi(half) * 2.0f64.powi(exponent - half)
}

#[derive(Clone, Copy)]
struct Binary {
    significand: u64,
    exponent: i32,
}

impl Binary {
    fn from_abs(value: f64) -> Self {
        let bits = value.to_bits();
        let fraction = bits & ((1 << 52) - 1);
        let exponent = ((bits >> 52) & 0x7ff) as i32;
        if exponent == 0 {
            Self {
                significand: fraction,
                exponent: -1074,
            }
        } else {
            Self {
                significand: (1 << 52) | fraction,
                exponent: exponent - 1075,
            }
        }
    }
}

// A little-endian integer in units of 2^-2148 (the least nonzero product
// of two binary64 inputs). Each product is less than 2^2048 and a sum
// contains at most 2^32 terms (u32 CSC pointers plus one RHS term).
struct ExactSum([u64; 67]);

impl ExactSum {
    const MIN_EXPONENT: i32 = -2148;
    const ZERO: Self = Self([0; 67]);

    fn add_product(&mut self, lhs: Binary, rhs: Binary) {
        self.add(
            u128::from(lhs.significand) * u128::from(rhs.significand),
            lhs.exponent + rhs.exponent,
        );
    }

    fn add(&mut self, significand: u128, exponent: i32) {
        let shift = (exponent - Self::MIN_EXPONENT) as usize;
        let (word, bits) = (shift / 64, shift % 64);
        let shifted = significand << bits;
        self.add_word(word, shifted as u64);
        self.add_word(word + 1, (shifted >> 64) as u64);
        if bits != 0 {
            self.add_word(word + 2, (significand >> (128 - bits)) as u64);
        }
    }

    fn add_word(&mut self, mut word: usize, mut value: u64) {
        while value != 0 {
            let (sum, carry) = self.0[word].overflowing_add(value);
            self.0[word] = sum;
            value = u64::from(carry);
            word += 1;
        }
    }

    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }

    fn max(self, other: Self) -> Self {
        if self.cmp(&other).is_lt() {
            other
        } else {
            self
        }
    }

    fn abs_diff(self, other: Self) -> Self {
        let (mut larger, smaller) = if self.cmp(&other).is_lt() {
            (other, self)
        } else {
            (self, other)
        };
        let mut borrow = false;
        for (large, small) in larger.0.iter_mut().zip(smaller.0) {
            let (difference, next_borrow) = large.borrowing_sub(small, borrow);
            *large = difference;
            borrow = next_borrow;
        }
        larger
    }

    // Round to 53 significant bits, or to a coarser unit for f64 subnormals.
    // Include all discarded bits in the tie-to-even rounding decision.
    fn rounded(&self, min_exponent: i32) -> (f64, i32) {
        let Some(top) = self.0.iter().rposition(|&word| word != 0) else {
            return (0.0, 0);
        };
        let highest = (top * 64) as i32 + self.0[top].ilog2() as i32 + Self::MIN_EXPONENT;
        let exponent = (highest - 52).max(min_exponent);
        let shift = (exponent - Self::MIN_EXPONENT) as usize;
        let (word, bits) = (shift / 64, shift % 64);
        let next = self.0.get(word + 1).copied().unwrap_or(0);
        let pair = (u128::from(next) << 64) | u128::from(self.0[word]);
        let mut significand = (pair >> bits) as u64;
        if shift != 0 {
            let round_word = (shift - 1) / 64;
            let half = 1 << ((shift - 1) % 64);
            let discarded = self.0[round_word];
            let above_half =
                discarded & (half - 1) != 0 || self.0[..round_word].iter().any(|&w| w != 0);
            if discarded & half != 0 && (above_half || significand & 1 != 0) {
                significand += 1;
            }
        }
        (significand as f64, exponent)
    }
}
