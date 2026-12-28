//! Rank of the unrounded DC matrix.
//!
//! A full-rank matrix modulo a prime is also full rank over the rationals
//! when all stamp denominators are invertible in the field. If a modular
//! pivot vanishes, confirm with rational elimination: the determinant
//! could simply be a multiple of the prime.

use crate::mna::{scalar::StampValue, Assembly};
use num_rational::BigRational;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, AddAssign, Mul, Neg, SubAssign};

/// The largest prime below `2^64`.
const P: u64 = u64::MAX - 58;

/// An integer modulo [`P`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Residue(u64);

impl Residue {
    fn pow(self, mut exponent: u64) -> Self {
        let (mut base, mut result) = (self, Self(1));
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
    fn inverse(self) -> Self {
        debug_assert_ne!(self, Self(0));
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

impl AddAssign for Residue {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Residue {
    fn sub_assign(&mut self, rhs: Self) {
        *self += -rhs;
    }
}

impl StampValue for Residue {
    fn zero() -> Self {
        Self(0)
    }

    fn one() -> Self {
        Self(1)
    }

    // The stamps only pass finite values.
    fn coefficient(value: f64) -> Self {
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
            None => Self(P / 2 + 1).pow(1075 - power),
        };
        let magnitude = Self(mantissa) * two;
        if value.is_sign_negative() {
            -magnitude
        } else {
            magnitude
        }
    }

    fn conductance(ohms: f64) -> Self {
        // A nonzero f64 has a significand of at most 53 bits, smaller
        // than P. Neither it nor any power of two maps to zero.
        Self::coefficient(ohms).inverse()
    }
}

impl StampValue for BigRational {
    fn zero() -> Self {
        Self::from_integer(0.into())
    }

    fn one() -> Self {
        Self::from_integer(1.into())
    }

    fn coefficient(value: f64) -> Self {
        Self::from_float(value).expect("assembly requires finite component values")
    }

    fn conductance(ohms: f64) -> Self {
        Self::coefficient(ohms).recip()
    }
}

trait Field: StampValue + PartialEq + Mul<Output = Self> + SubAssign {
    fn reciprocal(&self) -> Self;
}

impl Field for Residue {
    fn reciprocal(&self) -> Self {
        self.inverse()
    }
}

impl Field for BigRational {
    fn reciprocal(&self) -> Self {
        self.recip()
    }
}

/// An unknown whose column depends on other columns of the DC matrix.
pub(super) fn dependent_unknown(assembly: &Assembly) -> Option<usize> {
    eliminate::<Residue>(assembly)?;
    eliminate::<BigRational>(assembly)
}

fn eliminate<T: Field>(assembly: &Assembly) -> Option<usize> {
    let matrix = assembly.dc_coefficients::<T>();
    let zero = T::zero();
    let mut rows = vec![BTreeMap::new(); assembly.dimension()];
    let mut columns = vec![BTreeSet::new(); assembly.dimension()];
    for (row, column, slot) in assembly.pattern().entries() {
        let value = &matrix.values()[slot as usize];
        if value != &zero {
            rows[row as usize].insert(column as usize, value.clone());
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
        let mut pivot_row = std::mem::take(&mut rows[pivot]);
        let inverse = pivot_row.remove(&column).unwrap().reciprocal();
        // Only the remaining columns of the pivot row can change length.
        for &c in pivot_row.keys() {
            queue.remove(&(columns[c].len(), c));
            columns[c].remove(&pivot);
        }
        columns[column].remove(&pivot);
        for r in std::mem::take(&mut columns[column]) {
            let row = &mut rows[r];
            let factor = row.remove(&column).unwrap() * inverse.clone();
            for (&c, value) in &pivot_row {
                let entry = row.entry(c).or_insert_with(|| zero.clone());
                *entry -= factor.clone() * value.clone();
                if *entry == zero {
                    row.remove(&c);
                    columns[c].remove(&r);
                } else {
                    columns[c].insert(r);
                }
            }
        }
        for &c in pivot_row.keys() {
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
        let image = Residue::coefficient;
        assert_eq!(image(3.0), Residue(3));
        assert_eq!(image(-3.0), -Residue(3));
        assert_eq!(image(0.0), Residue(0));
        assert_eq!(image(-0.0), Residue(0));
        assert_eq!(image(0.375) * Residue(8), Residue(3));
        // A subnormal and the other end of the range.
        let tiny = f64::from_bits(1);
        assert_eq!(image(tiny) * Residue(2).pow(1074), Residue(1));
        assert_eq!(image(2f64.powi(1023)), Residue(2).pow(1023));
        // A third is rounded, so three of them do not make one.
        assert_ne!(image(1.0 / 3.0) * Residue(3), Residue(1));
        assert_eq!(Residue::conductance(3.0) * Residue(3), Residue(1));
    }

    #[test]
    fn a_zero_modular_pivot_can_be_nonzero_over_the_rationals() {
        let assembly = crate::mna::Circuit::new()
            .resistor("r1", "out", "0", 0.999755859375)
            .resistor("r2", "out", "0", 0.0002441406249999968)
            .assemble()
            .unwrap();
        assert_eq!(eliminate::<Residue>(&assembly), Some(0));
        assert_eq!(dependent_unknown(&assembly), None);
    }
}
