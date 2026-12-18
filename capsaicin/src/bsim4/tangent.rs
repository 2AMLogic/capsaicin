//! First-order differentiation of the DC equations with respect to body bias.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A value and its derivative. The value-only instantiation uses the same
/// equations when evaluating current, gate, and drain stencils.
#[derive(Clone, Copy)]
pub(super) struct Tangent<const TRACK: bool> {
    pub(super) value: f64,
    pub(super) slope: f64,
}

impl<const TRACK: bool> Tangent<TRACK> {
    pub(super) fn new(value: f64, slope: f64) -> Self {
        Self {
            value,
            slope: if TRACK { slope } else { 0.0 },
        }
    }

    pub(super) fn chain(self, value: f64, derivative: impl FnOnce() -> f64) -> Self {
        // A constant input stays constant at singular endpoints, such as
        // sqrt(0) when the corresponding model parameter is disabled.
        let slope = if TRACK && self.slope != 0.0 {
            self.slope * derivative()
        } else {
            0.0
        };
        Self::new(value, slope)
    }

    pub(super) fn sqrt(self) -> Self {
        let value = self.value.sqrt();
        self.chain(value, || 0.5 / value)
    }

    pub(super) fn exp(self) -> Self {
        let value = self.value.exp();
        self.chain(value, || value)
    }

    pub(super) fn exp_m1(self) -> Self {
        self.chain(self.value.exp_m1(), || self.value.exp())
    }

    pub(super) fn cosh(self) -> Self {
        self.chain(self.value.cosh(), || self.value.sinh())
    }

    pub(super) fn ln_1p(self) -> Self {
        self.chain(self.value.ln_1p(), || 1.0 / (1.0 + self.value))
    }

    pub(super) fn powf(self, exponent: f64) -> Self {
        self.chain(self.value.powf(exponent), || {
            exponent * self.value.powf(exponent - 1.0)
        })
    }

    pub(super) fn powi(self, exponent: i32) -> Self {
        self.chain(self.value.powi(exponent), || {
            f64::from(exponent) * self.value.powi(exponent - 1)
        })
    }

    pub(super) fn hypot(self, other: Self) -> Self {
        let value = self.value.hypot(other.value);
        Self::new(
            value,
            (self.value / value) * self.slope + (other.value / value) * other.slope,
        )
    }
}

impl<const TRACK: bool> From<f64> for Tangent<TRACK> {
    fn from(value: f64) -> Self {
        Self::new(value, 0.0)
    }
}

impl<const TRACK: bool> Neg for Tangent<TRACK> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.value, -self.slope)
    }
}

macro_rules! impl_binary {
    ($trait:ident, $method:ident, $value:expr, $slope:expr) => {
        impl<const TRACK: bool> $trait for Tangent<TRACK> {
            type Output = Self;

            fn $method(self, rhs: Self) -> Self {
                let value = $value(self.value, rhs.value);
                Self::new(value, $slope(self, rhs, value))
            }
        }

        impl<const TRACK: bool> $trait<f64> for Tangent<TRACK> {
            type Output = Self;

            fn $method(self, rhs: f64) -> Self {
                self.$method(Self::from(rhs))
            }
        }

        impl<const TRACK: bool> $trait<Tangent<TRACK>> for f64 {
            type Output = Tangent<TRACK>;

            fn $method(self, rhs: Tangent<TRACK>) -> Self::Output {
                Tangent::from(self).$method(rhs)
            }
        }
    };
}

impl_binary!(Add, add, |a, b| a + b, |a: Self, b: Self, _| a.slope
    + b.slope);
impl_binary!(Sub, sub, |a, b| a - b, |a: Self, b: Self, _| a.slope
    - b.slope);
impl_binary!(Mul, mul, |a, b| a * b, |a: Self, b: Self, _| {
    a.slope * b.value + a.value * b.slope
});
impl_binary!(Div, div, |a, b| a / b, |a: Self, b: Self, quotient| {
    (a.slope - quotient * b.slope) / b.value
});

impl<const TRACK: bool> AddAssign for Tangent<TRACK> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<const TRACK: bool> SubAssign for Tangent<TRACK> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}
