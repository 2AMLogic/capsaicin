//! The value types a system matrix can hold.
//!
//! Real values (DC, transient) and complex values (AC small-signal) share
//! one sparsity pattern and one set of stamps; a stamp is written once,
//! generic over [`Scalar`].

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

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
        let denominator = self.re * self.re + self.im * self.im;
        Self::new(self.re / denominator, -self.im / denominator)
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
