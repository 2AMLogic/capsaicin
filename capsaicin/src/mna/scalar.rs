//! The value types a system matrix can hold.
//!
//! Real values (DC, transient) and complex values (AC small-signal) share
//! one sparsity pattern and one set of stamps; a stamp is written once,
//! generic over [`Scalar`].

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A number a matrix entry can hold.
pub trait Scalar:
    Copy
    + std::fmt::Debug
    + PartialEq
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
{
    /// The additive identity.
    const ZERO: Self;
    /// The multiplicative identity.
    const ONE: Self;
    /// The real number `value`.
    fn from_f64(value: f64) -> Self;
    /// The real part.
    fn real(self) -> f64;
    /// The imaginary part, `0.0` for a real number.
    fn imag(self) -> f64;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;

    fn from_f64(value: f64) -> Self {
        value
    }

    fn real(self) -> f64 {
        self
    }

    fn imag(self) -> f64 {
        0.0
    }
}

/// Values used by the linear matrix stamps. The DC rank test also uses
/// these stamps with exact values that need not be `Copy`.
pub(crate) trait StampValue: Clone + AddAssign + Neg<Output = Self> {
    fn zero() -> Self;
    fn one() -> Self;
    fn coefficient(value: f64) -> Self;
    fn conductance(ohms: f64) -> Self;
}

impl<T: Scalar> StampValue for T {
    fn zero() -> Self {
        T::ZERO
    }

    fn one() -> Self {
        T::ONE
    }

    fn coefficient(value: f64) -> Self {
        T::from_f64(value)
    }

    fn conductance(ohms: f64) -> Self {
        T::from_f64(1.0 / ohms)
    }
}

/// A complex number in rectangular form.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    /// The real part.
    pub re: f64,
    /// The imaginary part.
    pub im: f64,
}

impl Complex {
    /// Zero.
    pub const ZERO: Self = Self::new(0.0, 0.0);
    /// One.
    pub const ONE: Self = Self::new(1.0, 0.0);
    /// The imaginary unit.
    pub const I: Self = Self::new(0.0, 1.0);

    /// A complex number from its real and imaginary parts.
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// `magnitude * (cos(phase) + j sin(phase))`, with `phase` in radians.
    pub fn from_polar(magnitude: f64, phase: f64) -> Self {
        Self::new(magnitude * phase.cos(), magnitude * phase.sin())
    }

    /// The multiplicative inverse, `1 / self`.
    pub fn recip(self) -> Self {
        Self::ONE / self
    }

    /// The complex conjugate.
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    /// The magnitude `sqrt(re² + im²)`, computed without spurious overflow.
    pub fn magnitude(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// `true` when both parts are finite.
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl Mul<f64> for Complex {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self::new(self.re * rhs, self.im * rhs)
    }
}

/// Division by the method of R. L. Smith, Algorithm 116: Complex division,
/// Communications of the ACM 5(8), 1962: the parts of the divisor are
/// scaled by the larger of the two, so `re² + im²` is never formed and a
/// divisor near the ends of the `f64` range does not overflow or vanish.
impl Div for Complex {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        if rhs.re.abs() >= rhs.im.abs() {
            let ratio = rhs.im / rhs.re;
            let denominator = rhs.re + rhs.im * ratio;
            Self::new(
                (self.re + self.im * ratio) / denominator,
                (self.im - self.re * ratio) / denominator,
            )
        } else {
            let ratio = rhs.re / rhs.im;
            let denominator = rhs.re * ratio + rhs.im;
            Self::new(
                (self.re * ratio + self.im) / denominator,
                (self.im * ratio - self.re) / denominator,
            )
        }
    }
}

impl Neg for Complex {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

impl AddAssign for Complex {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Complex {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Scalar for Complex {
    const ZERO: Self = Self::ZERO;
    const ONE: Self = Self::ONE;

    fn from_f64(value: f64) -> Self {
        Self::new(value, 0.0)
    }

    fn real(self) -> f64 {
        self.re
    }

    fn imag(self) -> f64 {
        self.im
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: Complex, b: Complex) {
        assert!(
            (a.re - b.re).abs() < 1e-12 && (a.im - b.im).abs() < 1e-12,
            "{a:?} != {b:?}"
        );
    }

    #[test]
    fn rectangular_arithmetic() {
        let a = Complex::new(1.0, 2.0);
        let b = Complex::new(-3.0, 0.5);
        assert_close(a + b, Complex::new(-2.0, 2.5));
        assert_close(a - b, Complex::new(4.0, 1.5));
        assert_close(a * b, Complex::new(-4.0, -5.5));
        assert_close(a * 2.0, Complex::new(2.0, 4.0));
        assert_close(-a, Complex::new(-1.0, -2.0));
        assert_close(a.conj(), Complex::new(1.0, -2.0));
        assert_eq!(Complex::from_f64(3.0), Complex::new(3.0, 0.0));
        assert_eq!(3.0f64.imag(), 0.0);
    }

    #[test]
    fn division_survives_the_ends_of_the_range() {
        let a = Complex::new(1.0, 2.0);
        assert_close(a / Complex::new(3.0, 4.0), Complex::new(0.44, 0.08));
        assert_close(a / Complex::new(0.0, 2.0), Complex::new(1.0, -0.5));
        // `re² + im²` would overflow or underflow at these.
        for scale in [1e200, 1e-200] {
            let z = Complex::new(3.0 * scale, 4.0 * scale);
            assert_close(z / z, Complex::ONE);
            assert_close(z.recip() * z, Complex::ONE);
        }
    }

    #[test]
    fn inverse_and_polar() {
        let a = Complex::new(3.0, 4.0);
        assert_close(a * a.recip(), Complex::ONE);
        assert_close(
            Complex::from_polar(2.0, std::f64::consts::FRAC_PI_2),
            Complex::new(0.0, 2.0),
        );
        assert_eq!(a.magnitude(), 5.0);
        assert_eq!(Complex::I * Complex::I, -Complex::ONE);
    }
}
