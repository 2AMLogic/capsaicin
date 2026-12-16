//! Forward-mode automatic differentiation for the BSIM4 DC core.
//!
//! A [`Dual`] carries a value and its partial derivatives with respect to
//! the three terminal voltages the drain-current equations are written in
//! (`v_gs`, `v_ds`, `v_bs`, source at ground). The model in `dc.rs` is
//! written once, in terms of these, and the conductances it returns are the
//! analytic derivatives of the current it returns: there is no second,
//! hand-derived expression to keep in agreement with the first, and no
//! finite-difference step to tune.
//!
//! Every branch of the model is taken on the value, and the derivative of
//! the branch taken is the derivative reported. At a point where two
//! branches meet with different slopes, the result is the one-sided
//! derivative of the branch selected, which is what the oracle reports too.

/// The index of a terminal voltage in a [`Dual`]'s partials.
pub const GS: usize = 0;
pub const DS: usize = 1;
pub const BS: usize = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual {
    pub v: f64,
    pub d: [f64; 3],
}

impl Dual {
    pub const ZERO: Dual = Dual {
        v: 0.0,
        d: [0.0; 3],
    };

    /// A constant: no dependence on any terminal voltage.
    pub const fn c(v: f64) -> Dual {
        Dual { v, d: [0.0; 3] }
    }

    /// A variable: itself, with unit derivative with respect to `i`.
    pub fn var(v: f64, i: usize) -> Dual {
        let mut d = [0.0; 3];
        d[i] = 1.0;
        Dual { v, d }
    }

    pub fn exp(self) -> Dual {
        let e = self.v.exp();
        Dual {
            v: e,
            d: self.d.map(|x| x * e),
        }
    }

    pub fn ln(self) -> Dual {
        let inv = 1.0 / self.v;
        Dual {
            v: self.v.ln(),
            d: self.d.map(|x| x * inv),
        }
    }

    pub fn sqrt(self) -> Dual {
        let s = self.v.sqrt();
        let k = if s > 0.0 { 0.5 / s } else { 0.0 };
        Dual {
            v: s,
            d: self.d.map(|x| x * k),
        }
    }

    pub fn powi(self, n: i32) -> Dual {
        let v = self.v.powi(n);
        let k = if self.v != 0.0 {
            n as f64 * self.v.powi(n - 1)
        } else {
            0.0
        };
        Dual {
            v,
            d: self.d.map(|x| x * k),
        }
    }

    /// `self^p` for a constant exponent `p`.
    pub fn powf(self, p: f64) -> Dual {
        let v = self.v.powf(p);
        let k = if self.v != 0.0 {
            p * self.v.powf(p - 1.0)
        } else {
            0.0
        };
        Dual {
            v,
            d: self.d.map(|x| x * k),
        }
    }

    pub fn cosh(self) -> Dual {
        let s = self.v.sinh();
        Dual {
            v: self.v.cosh(),
            d: self.d.map(|x| x * s),
        }
    }

    pub fn abs(self) -> Dual {
        if self.v < 0.0 {
            -self
        } else {
            self
        }
    }

    pub fn inv(self) -> Dual {
        let v = 1.0 / self.v;
        Dual {
            v,
            d: self.d.map(|x| -x * v * v),
        }
    }

    pub fn max(self, other: Dual) -> Dual {
        if self.v >= other.v {
            self
        } else {
            other
        }
    }

    pub fn min(self, other: Dual) -> Dual {
        if self.v <= other.v {
            self
        } else {
            other
        }
    }

    pub fn map_derivatives(self, f: impl Fn(f64) -> f64) -> Dual {
        Dual {
            v: self.v,
            d: self.d.map(f),
        }
    }
}

impl std::ops::Add for Dual {
    type Output = Dual;
    fn add(self, rhs: Dual) -> Dual {
        Dual {
            v: self.v + rhs.v,
            d: std::array::from_fn(|i| self.d[i] + rhs.d[i]),
        }
    }
}
impl std::ops::Sub for Dual {
    type Output = Dual;
    fn sub(self, rhs: Dual) -> Dual {
        Dual {
            v: self.v - rhs.v,
            d: std::array::from_fn(|i| self.d[i] - rhs.d[i]),
        }
    }
}
// The product rule adds two terms inside a `Mul` implementation.
#[allow(clippy::suspicious_arithmetic_impl)]
impl std::ops::Mul for Dual {
    type Output = Dual;
    fn mul(self, rhs: Dual) -> Dual {
        Dual {
            v: self.v * rhs.v,
            d: std::array::from_fn(|i| self.d[i] * rhs.v + self.v * rhs.d[i]),
        }
    }
}
impl std::ops::Div for Dual {
    type Output = Dual;
    fn div(self, rhs: Dual) -> Dual {
        let inv = 1.0 / rhs.v;
        let v = self.v * inv;
        Dual {
            v,
            d: std::array::from_fn(|i| (self.d[i] - v * rhs.d[i]) * inv),
        }
    }
}
impl std::ops::Neg for Dual {
    type Output = Dual;
    fn neg(self) -> Dual {
        Dual {
            v: -self.v,
            d: self.d.map(|x| -x),
        }
    }
}

macro_rules! scalar_ops {
    ($t:ty) => {
        impl std::ops::Add<$t> for Dual {
            type Output = Dual;
            fn add(self, rhs: $t) -> Dual {
                Dual {
                    v: self.v + rhs as f64,
                    d: self.d,
                }
            }
        }
        impl std::ops::Sub<$t> for Dual {
            type Output = Dual;
            fn sub(self, rhs: $t) -> Dual {
                Dual {
                    v: self.v - rhs as f64,
                    d: self.d,
                }
            }
        }
        impl std::ops::Mul<$t> for Dual {
            type Output = Dual;
            fn mul(self, rhs: $t) -> Dual {
                Dual {
                    v: self.v * rhs as f64,
                    d: self.d.map(|x| x * rhs as f64),
                }
            }
        }
        impl std::ops::Div<$t> for Dual {
            type Output = Dual;
            fn div(self, rhs: $t) -> Dual {
                Dual {
                    v: self.v / rhs as f64,
                    d: self.d.map(|x| x / rhs as f64),
                }
            }
        }
        impl std::ops::Add<Dual> for $t {
            type Output = Dual;
            fn add(self, rhs: Dual) -> Dual {
                rhs + self
            }
        }
        impl std::ops::Sub<Dual> for $t {
            type Output = Dual;
            fn sub(self, rhs: Dual) -> Dual {
                Dual::c(self as f64) - rhs
            }
        }
        impl std::ops::Mul<Dual> for $t {
            type Output = Dual;
            fn mul(self, rhs: Dual) -> Dual {
                rhs * self
            }
        }
        impl std::ops::Div<Dual> for $t {
            type Output = Dual;
            fn div(self, rhs: Dual) -> Dual {
                Dual::c(self as f64) / rhs
            }
        }
    };
}
scalar_ops!(f64);

/// `ln(1 + x)`, evaluated without losing the `x` when `x` is small.
pub fn ln1p(x: Dual) -> Dual {
    let k = 1.0 / (1.0 + x.v);
    Dual {
        v: x.v.ln_1p(),
        d: x.d.map(|d| d * k),
    }
}

/// `exp(x)` that saturates instead of overflowing: for `x` above `cut` the
/// value is `exp(x)` only where it matters as a ratio.
pub fn bounded_exp(x: Dual, cut: f64) -> Dual {
    if x.v > cut {
        let e = cut.exp();
        // exp(x) = exp(cut) * exp(x - cut); keep the slope exact.
        let ratio = (x.v - cut).exp();
        let v = e * ratio;
        let dv = v;
        Dual {
            v,
            d: x.d.map(|d| d * dv),
        }
    } else {
        x.exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
    }

    #[test]
    fn derivatives_match_a_central_difference() {
        let f = |gs: f64, ds: f64, bs: f64| -> f64 {
            let x = Dual::var(gs, GS);
            let y = Dual::var(ds, DS);
            let z = Dual::var(bs, BS);
            ((x / y).sqrt() * (z * 2.0).exp()
                + (x + y).ln() * z.cosh()
                + ln1p(x * y * z) / (x.powi(3) + y.powf(1.5)))
            .v
        };
        let (gs, ds, bs) = (0.7, 1.3, -0.4);
        let x = Dual::var(gs, GS);
        let y = Dual::var(ds, DS);
        let z = Dual::var(bs, BS);
        let r = (x / y).sqrt() * (z * 2.0).exp()
            + (x + y).ln() * z.cosh()
            + ln1p(x * y * z) / (x.powi(3) + y.powf(1.5));
        let h = 1e-6;
        let fd = |i: usize| {
            let mut p = [gs, ds, bs];
            p[i] += h;
            let a = f(p[0], p[1], p[2]);
            p[i] -= 2.0 * h;
            let b = f(p[0], p[1], p[2]);
            (a - b) / (2.0 * h)
        };
        assert!(close(r.v, f(gs, ds, bs)));
        for (i, d) in r.d.iter().enumerate() {
            assert!(close(*d, fd(i)), "partial {i}: {d} vs {}", fd(i));
        }
    }

    #[test]
    fn max_and_min_pick_a_branch_with_its_slope() {
        let x = Dual::var(1.0, GS);
        let y = Dual::var(3.0, DS);
        let m = x.max(y);
        assert_eq!((m.v, m.d), (3.0, [0.0, 1.0, 0.0]));
        let m = x.min(y);
        assert_eq!((m.v, m.d), (1.0, [1.0, 0.0, 0.0]));
    }
}
