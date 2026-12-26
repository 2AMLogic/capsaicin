//! Exact singularity test of the DC matrix.
//!
//! Round-off can leave a small nonzero pivot where the stamped values make
//! the matrix singular, and elimination in `f64` cannot tell that pivot from
//! the small pivot of a badly scaled circuit. So the circuit's own stamps are
//! accumulated and eliminated without rounding, in the integers modulo a
//! prime `P`: every finite `f64` is an integer times a power of two, and so
//! has an exact image there. A matrix that is singular over the rationals is
//! always reported; a regular one is reported only if `P` divides its
//! determinant.

use crate::mna::{Assembly, Scalar};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// The largest prime below `2^64`.
const P: u64 = u64::MAX - 58;

/// An integer modulo [`P`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Residue(u64);

impl Residue {
    fn pow(self, mut exponent: u64) -> Self {
        let (mut base, mut result) = (self, Self::ONE);
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result * base;
            }
            base = base * base;
            exponent >>= 1;
        }
        result
    }

    // Fermat: x^(P - 1) = 1 for every nonzero x.
    fn recip(self) -> Self {
        self.pow(P - 2)
    }
}

impl Add for Residue {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(((u128::from(self.0) + u128::from(rhs.0)) % u128::from(P)) as u64)
    }
}

impl Mul for Residue {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self((u128::from(self.0) * u128::from(rhs.0) % u128::from(P)) as u64)
    }
}

impl Neg for Residue {
    type Output = Self;

    fn neg(self) -> Self {
        Self((P - self.0) % P)
    }
}

impl Sub for Residue {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl AddAssign for Residue {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Residue {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Scalar for Residue {
    const ZERO: Self = Self(0);
    const ONE: Self = Self(1);

    // The stamps only pass finite values.
    fn from_f64(value: f64) -> Self {
        let bits = value.to_bits();
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & ((1 << 52) - 1);
        // The value is mantissa * 2^(power - 1075).
        let (mantissa, power) = match exponent {
            0 => (fraction, 1),
            _ => (fraction | 1 << 52, exponent),
        };
        let two = match power.checked_sub(1075) {
            Some(up) => Self(2).pow(up),
            None => Self(2).recip().pow(1075 - power),
        };
        let magnitude = Self(mantissa) * two;
        if value.is_sign_negative() {
            -magnitude
        } else {
            magnitude
        }
    }

    fn real(self) -> f64 {
        self.0 as f64
    }

    fn imag(self) -> f64 {
        0.0
    }
}

/// An unknown whose column depends on other columns of the DC matrix, if
/// there is one.
pub(super) fn dependent_unknown(assembly: &Assembly) -> Option<usize> {
    let mut matrix = assembly.matrix::<Residue>();
    assembly.stamp_dc(&mut matrix);
    let mut rows = vec![BTreeMap::new(); assembly.dimension()];
    let mut columns = vec![BTreeSet::new(); assembly.dimension()];
    for (row, column, slot) in assembly.pattern().entries() {
        let value = matrix.values()[slot as usize];
        if value != Residue::ZERO {
            rows[row as usize].insert(column as usize, value);
            columns[column as usize].insert(row as usize);
        }
    }

    // Eliminate the shortest column, on the diagonal where it can be and
    // through its shortest row elsewhere. On the symmetric part of a
    // circuit matrix that is minimum-degree ordering, which keeps fill low.
    let mut queue: BTreeSet<_> = (0..columns.len()).map(|c| (columns[c].len(), c)).collect();
    while let Some((_, column)) = queue.pop_first() {
        let rows_of = &columns[column];
        let shortest = || rows_of.iter().copied().min_by_key(|&r| rows[r].len());
        let Some(pivot) = rows_of.get(&column).copied().or_else(shortest) else {
            return Some(column);
        };
        let pivot_row = std::mem::take(&mut rows[pivot]);
        let inverse = pivot_row[&column].recip();
        // The columns of the pivot row change length.
        for &c in pivot_row.keys().filter(|&&c| c != column) {
            queue.remove(&(columns[c].len(), c));
            columns[c].remove(&pivot);
        }
        columns[column].remove(&pivot);
        for r in std::mem::take(&mut columns[column]) {
            let factor = rows[r][&column] * inverse;
            for (&c, &value) in &pivot_row {
                let entry = rows[r].entry(c).or_insert(Residue::ZERO);
                *entry -= factor * value;
                if *entry == Residue::ZERO {
                    rows[r].remove(&c);
                    columns[c].remove(&r);
                } else {
                    columns[c].insert(r);
                }
            }
        }
        for &c in pivot_row.keys().filter(|&&c| c != column) {
            queue.insert((columns[c].len(), c));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_map_to_residues_exactly() {
        let image = Residue::from_f64;
        assert_eq!(image(3.0), Residue(3));
        assert_eq!(image(-3.0), -Residue(3));
        assert_eq!(image(0.0), Residue::ZERO);
        assert_eq!(image(-0.0), Residue::ZERO);
        assert_eq!(image(0.375) * Residue(8), Residue(3));
        // A subnormal and the other end of the range.
        let tiny = f64::from_bits(1);
        assert_eq!(image(tiny) * Residue(2).pow(1074), Residue::ONE);
        assert_eq!(image(2f64.powi(1023)), Residue(2).pow(1023));
        // A third is rounded, so three of them do not make one.
        assert_ne!(image(1.0 / 3.0) * Residue(3), Residue::ONE);
    }
}
