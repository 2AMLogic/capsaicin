//! What the generated devices call: the constants of `$vt`, the binding of
//! a parameter value with its errors, the functions of LRM 4.3 whose
//! conventions differ from Rust's, the terms of the chain rule, and the
//! marking of a lane whose current or charge is not a number.
//!
//! The Verilog-AMS language reference manual, version 2.4.0, is the source
//! of every convention here ([`docs/sources.md`]): clause 3.4 for the
//! parameters and their ranges, 4.2.1 for the conversions, 4.3 and its
//! Tables 4-14 and 4-15 for the functions and their domains, 4.3.1 for the
//! equivalences of `min`, `max` and `abs` at a discontinuity, 9.15 for `$vt`
//! and Annex D.2 for its constants. The derivative terms are those of
//! `capsaicin-verilog-a`'s derivative stage, in plain `f64` arithmetic.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::fmt;

pub use capsaicin_verilog_a::{diff::terminal_sum, graph::Domain};

/// Mark an invalid operating point for Newton, retaining any infinities
/// already produced by an overflowing branch.
pub fn invalidate_lane(out: &mut capsaicin::newton::Linearized, lane: usize) {
    for terminal in 0..out.terminals() {
        if out.current(terminal, lane).is_finite() {
            out.set_current(terminal, lane, f64::NAN);
        }
        for other in 0..out.terminals() {
            if out.conductance(terminal, other, lane).is_finite() {
                out.set_conductance(terminal, other, lane, f64::NAN);
            }
        }
    }
}

/// Mark the charge of an invalid lane for the caller, retaining any
/// infinities already produced by an overflowing charge, as
/// [`invalidate_lane`] does for its currents and conductances.
pub fn invalidate_charge(out: &mut capsaicin::newton::Charges, lane: usize) {
    for terminal in 0..out.terminals() {
        if out.charge(terminal, lane).is_finite() {
            out.set_charge(terminal, lane, f64::NAN);
        }
        for other in 0..out.terminals() {
            if out.capacitance(terminal, other, lane).is_finite() {
                out.set_capacitance(terminal, other, lane, f64::NAN);
            }
        }
    }
}

/// Boltzmann's constant and the elementary charge, the `k` and the `q` of
/// `$vt` (LRM 9.15: the thermal voltage `kT/q`), as a generated block
/// carries them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// Boltzmann's constant in J/K.
    pub boltzmann: f64,
    /// The elementary charge in C.
    pub charge: f64,
}

impl Constants {
    /// The LRM's selection when no `PHYSICAL_CONSTANTS_*` macro is defined
    /// (Annex D.2): `P_K_NIST1998` and `P_Q_NIST1998`. The default.
    pub const LRM: Self = Self {
        boltzmann: 1.3806503e-23,
        charge: 1.602176462e-19,
    };
    /// CODATA 2014. The pinned oracle (ngspice 47) agrees with these to
    /// rounding: measured on 2026-12-27 through its built-in diode at
    /// 0.6 V, 27 °C, `is = 1e-14`, `n = 1`, which draws 1.18719629558707e-4 A
    /// with `v GMIN`, and this selection gives 1.1871962955870681e-4 A; the
    /// LRM's selection is 3.2e-5 away and CODATA 2018 is 7.9e-6 away. The
    /// oracle's manual does not state its constants.
    pub const CODATA_2014: Self = Self {
        boltzmann: 1.38064852e-23,
        charge: 1.6021766208e-19,
    };
    /// CODATA 2018: the exact values of the SI since 2019, which
    /// `capsaicin::newton::limiting` uses for its thermal voltage.
    pub const CODATA_2018: Self = Self {
        boltzmann: 1.380649e-23,
        charge: 1.602176634e-19,
    };

    /// `$vt` at `kelvin`: `k T / q`, as the graph computes it.
    pub fn thermal_voltage(self, kelvin: f64) -> f64 {
        self.boltzmann * kelvin / self.charge
    }
}

impl Default for Constants {
    fn default() -> Self {
        Self::LRM
    }
}

/// The value given for a parameter of one instance, by name: an integer, a
/// real or a string (LRM clause 3).
#[derive(Debug, Clone, PartialEq)]
pub enum Argument {
    /// A 32-bit two's complement integer (LRM 3.2).
    Integer(i32),
    /// A real.
    Real(f64),
    /// A string.
    String(String),
}

impl From<i32> for Argument {
    fn from(value: i32) -> Self {
        Self::Integer(value)
    }
}

impl From<f64> for Argument {
    fn from(value: f64) -> Self {
        Self::Real(value)
    }
}

impl From<&str> for Argument {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for Argument {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl fmt::Display for Argument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(i) => write!(f, "{i}"),
            Self::Real(x) => write!(f, "{x}"),
            Self::String(s) => write!(f, "{s:?}"),
        }
    }
}

impl Argument {
    /// The value as the real of parameter `parameter` of `module`: an
    /// integer converts (LRM 4.2.1.2); a string is the wrong type.
    pub fn real(&self, module: &'static str, parameter: &str) -> Result<f64, BindError> {
        match self {
            Self::Integer(i) => Ok(f64::from(*i)),
            Self::Real(x) => Ok(*x),
            Self::String(_) => Err(BindError::wrong_type(module, parameter, self.clone())),
        }
    }

    /// The value as the integer of parameter `parameter` of `module`: a real
    /// rounds to the nearest integer, away from zero at one half, and must
    /// fit 32 bits (LRM 4.2.1.1); a string is the wrong type.
    pub fn integer(&self, module: &'static str, parameter: &str) -> Result<i32, BindError> {
        match self {
            Self::Integer(i) => Ok(*i),
            Self::Real(x) => to_integer_value(*x)
                .ok_or_else(|| BindError::wrong_type(module, parameter, self.clone())),
            Self::String(_) => Err(BindError::wrong_type(module, parameter, self.clone())),
        }
    }

    /// The value as the string of parameter `parameter` of `module`.
    pub fn text(&self, module: &'static str, parameter: &str) -> Result<String, BindError> {
        match self {
            Self::String(s) => Ok(s.clone()),
            _ => Err(BindError::wrong_type(module, parameter, self.clone())),
        }
    }
}

/// A real as an integer, rounded to the nearest integer and away from zero
/// at one half (LRM 4.2.1.1), when it is finite and fits 32 bits.
fn to_integer_value(x: f64) -> Option<i32> {
    let rounded = x.round();
    if !rounded.is_finite() {
        return None;
    }
    i32::try_from(rounded as i128).ok()
}

/// Why a parameter did not bind. Every variant names the parameter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum BindError {
    /// No parameter of the module has the name.
    UnknownParameter {
        /// The module.
        module: &'static str,
        /// The name given.
        parameter: String,
    },
    /// The parameter is a `localparam` (LRM 3.4).
    LocalParameter {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
    },
    /// The parameter is given more than once for one instance.
    Duplicate {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
    },
    /// The value is of a type the parameter does not take, or a real that
    /// does not fit the integer parameter.
    Type {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
        /// The value.
        value: Argument,
    },
    /// The value is outside every `from` interval or inside an `exclude`
    /// (LRM 3.4.2).
    OutOfRange {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
        /// The value.
        value: Argument,
    },
    /// The value is NaN or infinite: the generated code lets no such value
    /// reach `evaluate`.
    NotFinite {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
    },
    /// An interval of the parameter has a lower bound that is not smaller
    /// than its upper bound (LRM 3.4.2).
    InvalidRange {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
    },
    /// A default of the parameter has no value of its type.
    Default {
        /// The module.
        module: &'static str,
        /// The parameter.
        parameter: String,
    },
    /// A column of the block has another length than the temperature column.
    Length {
        /// The module.
        module: &'static str,
        /// The parameter whose column is too long or too short.
        parameter: String,
        /// The length of the temperature column.
        expected: usize,
        /// The length of the column.
        found: usize,
    },
}

impl BindError {
    /// [`BindError::UnknownParameter`].
    pub fn unknown(module: &'static str, parameter: &str) -> Self {
        Self::UnknownParameter {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::LocalParameter`].
    pub fn local(module: &'static str, parameter: &str) -> Self {
        Self::LocalParameter {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::Duplicate`].
    pub fn duplicate(module: &'static str, parameter: &str) -> Self {
        Self::Duplicate {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::Type`].
    pub fn wrong_type(module: &'static str, parameter: &str, value: Argument) -> Self {
        Self::Type {
            module,
            parameter: parameter.to_owned(),
            value,
        }
    }

    /// [`BindError::OutOfRange`].
    pub fn out_of_range(module: &'static str, parameter: &str, value: Argument) -> Self {
        Self::OutOfRange {
            module,
            parameter: parameter.to_owned(),
            value,
        }
    }

    /// [`BindError::NotFinite`].
    pub fn not_finite(module: &'static str, parameter: &str) -> Self {
        Self::NotFinite {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::InvalidRange`].
    pub fn invalid_range(module: &'static str, parameter: &str) -> Self {
        Self::InvalidRange {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::Default`].
    pub fn no_default(module: &'static str, parameter: &str) -> Self {
        Self::Default {
            module,
            parameter: parameter.to_owned(),
        }
    }

    /// [`BindError::Length`].
    pub fn length(module: &'static str, parameter: &str, expected: usize, found: usize) -> Self {
        Self::Length {
            module,
            parameter: parameter.to_owned(),
            expected,
            found,
        }
    }
}

impl std::error::Error for BindError {}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownParameter { module, parameter } => {
                write!(f, "{module} has no parameter '{}'", parameter)
            }
            Self::LocalParameter { module, parameter } => write!(
                f,
                "'{}' of {module} is a localparam and cannot be overridden",
                parameter
            ),
            Self::Duplicate { module, parameter } => write!(
                f,
                "parameter '{}' of {module} is given twice",
                parameter
            ),
            Self::Type {
                module,
                parameter,
                value,
            } => write!(
                f,
                "the value {value} has the wrong type for parameter '{}' of {module}",
                parameter
            ),
            Self::OutOfRange {
                module,
                parameter,
                value,
            } => write!(
                f,
                "the value {value} is out of range for parameter '{}' of {module}",
                parameter
            ),
            Self::NotFinite { module, parameter } => write!(
                f,
                "the value of parameter '{}' of {module} is not finite",
                parameter
            ),
            Self::InvalidRange { module, parameter } => write!(
                f,
                "a range of parameter '{}' of {module} has a lower bound that is not smaller than its upper bound",
                parameter
            ),
            Self::Default { module, parameter } => write!(
                f,
                "the default of parameter '{}' of {module} has no value of its type",
                parameter
            ),
            Self::Length {
                module,
                parameter,
                expected,
                found,
            } => write!(
                f,
                "the column of parameter '{}' of {module} has {found} entries where temperature has {expected}",
                parameter
            ),
        }
    }
}

/// Checks the names in `overrides` against the overridable `parameters` of
/// `module`: every name is one of them, none is in `not_overridable`, and
/// none is given twice.
pub fn check_names(
    module: &'static str,
    overrides: &[(&str, Argument)],
    parameters: &[&str],
    not_overridable: &[&str],
) -> Result<(), BindError> {
    for (name, _) in overrides {
        if !parameters.contains(name) {
            return Err(BindError::unknown(module, name));
        }
        if not_overridable.contains(name) {
            return Err(BindError::local(module, name));
        }
        if overrides.iter().filter(|(other, _)| other == name).count() > 1 {
            return Err(BindError::duplicate(module, name));
        }
    }
    Ok(())
}

/// The value given for `parameter` in `overrides`.
pub fn override_of<'a>(overrides: &'a [(&str, Argument)], parameter: &str) -> Option<&'a Argument> {
    overrides
        .iter()
        .find(|(name, _)| *name == parameter)
        .map(|(_, value)| value)
}

/// A real as an integer for `parameter` of `module` (LRM 4.2.1.1), or
/// [`BindError::Default`] when it is not finite or does not fit.
pub fn to_integer(module: &'static str, parameter: &str, value: f64) -> Result<i32, BindError> {
    to_integer_value(value).ok_or_else(|| BindError::no_default(module, parameter))
}

/// `min` of two reals as the graph defines it (LRM 4.3.1): the second
/// operand on a tie or an unordered comparison. Rust's `f64::min` keeps the
/// operand that is not NaN instead.
pub fn min(left: f64, right: f64) -> f64 {
    if left < right {
        left
    } else {
        right
    }
}

/// `max` of two reals as the graph defines it (LRM 4.3.1).
pub fn max(left: f64, right: f64) -> f64 {
    if left > right {
        left
    } else {
        right
    }
}

/// `atan2(x, y)` with the zero of LRM Table 4-15: zero when both arguments
/// are zero, whatever their signs.
pub fn atan2(x: f64, y: f64) -> f64 {
    if x == 0.0 && y == 0.0 {
        0.0
    } else {
        x.atan2(y)
    }
}

/// The value of a select: `then` unless the condition is zero.
pub fn choose(condition_zero: bool, then: f64, otherwise: f64) -> f64 {
    if condition_zero {
        otherwise
    } else {
        then
    }
}

/// The value of a select over integers: `then` unless the condition is zero.
pub fn choose_i32(condition_zero: bool, then: i32, otherwise: i32) -> i32 {
    if condition_zero {
        otherwise
    } else {
        then
    }
}

/// One term of the chain rule: the derivative of an operand times the local
/// partial derivative. A term whose operand has derivative zero is left out,
/// so a partial that is infinite at a singular point does not reach the sum.
pub fn term(slope: f64, partial: f64) -> f64 {
    if slope != 0.0 {
        slope * partial
    } else {
        0.0
    }
}

/// A chain-rule term written as a quotient, for a partial whose reciprocal
/// can overflow: as [`term`], over `divisor`.
pub fn over(slope: f64, divisor: f64) -> f64 {
    if slope != 0.0 {
        slope / divisor
    } else {
        0.0
    }
}

/// The derivative of `own = hypot(x, y)`: `(x' x + y' y) / own`, and zero
/// when neither argument varies. At the origin a varying argument has no
/// finite derivative, although both terms of the numerator are zero there.
pub fn hypot_slope(x: f64, y: f64, own: f64, dx: f64, dy: f64) -> f64 {
    if own == 0.0 && (dx != 0.0 || dy != 0.0) {
        f64::NAN
    } else {
        over(term(dx, x) + term(dy, y), own)
    }
}

/// The derivative of `abs(x)` by its equivalence of LRM 4.3.1, `(x > 0) ? x
/// : -x`: at zero the negation's.
pub fn abs_slope(x: f64, slope: f64) -> f64 {
    if x > 0.0 {
        slope
    } else {
        -slope
    }
}

/// The derivative of `min(x, y)` by its equivalence of LRM 4.3.1, `(x < y) ?
/// x : y`: on a tie or an unordered comparison the second operand's.
pub fn min_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if x < y {
        dx
    } else {
        dy
    }
}

/// The derivative of `max(x, y)` by its equivalence of LRM 4.3.1, `(x > y) ?
/// x : y`.
pub fn max_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if x > y {
        dx
    } else {
        dy
    }
}

/// The derivative of `x ** y` (LRM Table 4-14) along a direction, with `own`
/// the value of the power and `dx`, `dy` the derivatives of its operands:
/// `y * x ** (y - 1)` in the base and `x ** y * ln(x)` in the exponent. `x **
/// 0` is one for every `x`, so its derivative in the base is zero; `0 ** y`
/// is zero for every positive `y`, so its derivative in the exponent is zero
/// there and undefined at `y = 0`, where the power jumps.
pub fn power_slope(x: f64, y: f64, own: f64, dx: f64, dy: f64) -> f64 {
    let in_base = if dx == 0.0 || y == 0.0 {
        0.0
    } else {
        x.powf(y - 1.0) * y * dx
    };
    let in_exponent = if dy == 0.0 {
        0.0
    } else if x == 0.0 {
        if y == 0.0 {
            f64::NAN
        } else {
            0.0
        }
    } else {
        own * x.ln() * dy
    };
    in_base + in_exponent
}

/// The derivative of `atan2(x, y)`, of which `atan(x)` is the case `y = 1`:
/// `(x' y - y' x) / (x² + y²)`, and no finite value where a varying `x`
/// crosses the negative real axis at `x = 0`, the jump between −π and π.
pub fn atan2_slope(x: f64, y: f64, dx: f64, dy: f64) -> f64 {
    if x == 0.0 && y < 0.0 && dx != 0.0 {
        return f64::NAN;
    }
    let radius = x * x + y * y;
    (term(dx, y) + term(dy, -x)) / radius
}
