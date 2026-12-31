//! What the generated devices call: the constants of `$vt`, the binding of
//! a parameter value with its errors, the multiplier of an instance, the
//! simulation parameters `$simparam` reads, the functions of LRM 4.3 whose
//! conventions differ from Rust's, the terms of the chain rule, and the
//! marking of a lane whose current or charge is not a number.
//!
//! The Verilog-AMS language reference manual, version 2.4.0, is the source
//! for these operations ([`docs/sources.md`]): clause 3.4 for the
//! parameters and their ranges, 4.2.1 for the conversions, 4.3 and its
//! Tables 4-14 and 4-15 for the functions and their domains, 4.3.1 for the
//! equivalences of `min`, `max` and `abs` at a discontinuity, 9.15 for `$vt`
//! and `$simparam`, 9.18 for `$mfactor` and Annex D.2 for its constants.
//! The power domain also accepts `pow(0, 0) = 1` as in ngspice. The derivative
//! terms are those of `capsaicin-verilog-a`'s derivative stage, in `f64` arithmetic.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::fmt;

pub use capsaicin_verilog_a::{
    diff::{
        atan2_slope, hypot_slope, log10_slope, power_slope, product_slope, quotient_slope,
        terminal_sum,
    },
    graph::{Domain, Simparam},
};

/// A stationary exponent can still cross the discontinuity at (0, 0).
/// A fixed exponent contributes no tangent even when a subterm is singular.
pub fn bound_power_slope(x: f64, y: f64, own: f64, dx: f64, dy: f64, exponent_varies: bool) -> f64 {
    if x == 0.0 && y == 0.0 && exponent_varies {
        f64::NAN
    } else {
        power_slope(x, y, own, dx, if exponent_varies { dy } else { 0.0 })
    }
}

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

/// Why a generated instance or a column of instances could not bind.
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
    /// The default of the parameter reads a simulation parameter with
    /// `$simparam`, which is not supplied, and the call has no fallback
    /// (LRM 9.15).
    MissingSimparam {
        /// The module.
        module: &'static str,
        /// The parameter whose default reads it.
        parameter: String,
        /// The simulation parameter.
        simparam: String,
    },
    /// A voltage probe observes a private net with no stamp or active
    /// short to determine its potential.
    UndeterminedPotential {
        /// The module.
        module: &'static str,
        /// The private net.
        net: &'static str,
        /// Source file ID of the voltage probe.
        file: u32,
        /// Byte offset of the probe in that file.
        byte: u32,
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

    /// [`BindError::MissingSimparam`].
    pub fn missing_simparam(module: &'static str, parameter: &str, simparam: &str) -> Self {
        Self::MissingSimparam {
            module,
            parameter: parameter.to_owned(),
            simparam: simparam.to_owned(),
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
            Self::UndeterminedPotential { module, net, file, byte } => write!(
                f, "{module}: a voltage probe reads the undetermined potential of internal net '{net}' (source file {file}, byte {byte})"
            ),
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
            Self::MissingSimparam {
                module,
                parameter,
                simparam,
            } => write!(
                f,
                "the default of parameter '{parameter}' of {module} reads the simulation parameter '{simparam}', which is not supplied, and the call has no fallback"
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
/// `module` and the `multiplier` names: every name is one of either, none is
/// in `not_overridable`, and none is given twice.
pub fn check_names(
    module: &'static str,
    overrides: &[(&str, Argument)],
    parameters: &[&str],
    not_overridable: &[&str],
    multiplier: &[&str],
) -> Result<(), BindError> {
    for (name, _) in overrides {
        if !parameters.contains(name) && !multiplier.contains(name) {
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

/// The multiplier of an instance (LRM 9.18): the real given in `overrides`
/// under `$mfactor` or one of its `names`, a positive number; 1.0 when none
/// is given. Given twice under different names, or not a positive finite
/// real, it is an error naming `$mfactor`.
pub fn multiplier(
    module: &'static str,
    overrides: &[(&str, Argument)],
    names: &[&str],
) -> Result<f64, BindError> {
    let given: Vec<&Argument> = overrides
        .iter()
        .filter(|(name, _)| names.contains(name))
        .map(|(_, value)| value)
        .collect();
    let Some(value) = given.first().copied() else {
        return Ok(1.0);
    };
    if given.len() > 1 {
        return Err(BindError::duplicate(module, "$mfactor"));
    }
    let multiplier = value.real(module, "$mfactor")?;
    if !multiplier.is_finite() {
        return Err(BindError::not_finite(module, "$mfactor"));
    }
    // Table 9-29: the allowed values of $mfactor are the positive reals.
    if multiplier <= 0.0 {
        return Err(BindError::out_of_range(module, "$mfactor", value.clone()));
    }
    Ok(multiplier)
}

/// The value of a `$simparam` call (LRM 9.15): the simulation parameter
/// `name` names, when `simparams` carries it, else its `fallback`, and NaN
/// when it carries neither: the block then marks the lane invalid through
/// [`has_simparameter`].
pub fn simparameter(simparams: &[Simparam], name: &str, fallback: Option<f64>) -> f64 {
    match simparams.iter().find(|found| found.name == name) {
        Some(found) => found.value,
        None => fallback.unwrap_or(f64::NAN),
    }
}

/// Whether `simparams` carries the simulation parameter `name`: what a
/// `$simparam` call without a fallback needs.
pub fn has_simparameter(simparams: &[Simparam], name: &str) -> bool {
    simparams.iter().any(|found| found.name == name)
}

/// The derivative of a `$simparam` call along one direction: zero when the
/// simulation parameter is supplied, as that value does not vary with the
/// voltages, else the `fallback`'s.
pub fn simparameter_slope(simparams: &[Simparam], name: &str, fallback: f64) -> f64 {
    if has_simparameter(simparams, name) {
        0.0
    } else {
        fallback
    }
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

/// Shorts between the retained terminals of a lane. Indices at or above
/// `terminals` are private endpoints used only by shorts. A path through
/// those endpoints connects its visible terminals, even when no individual
/// short directly joins two of them. A probe-only terminal that the lane
/// reads needs a path to a terminal with a physical connection, and its probe
/// supplies the error position if the chosen topology leaves it undetermined.
/// One that the lane does not read is tied to terminal 0, so it costs no
/// unknown of its own.
pub fn project_shorts(
    module: &'static str,
    terminals: usize,
    shorts: impl Iterator<Item = (usize, usize)>,
    probes: &[(usize, &'static str, u32, u32, bool)],
) -> Result<Vec<(usize, usize)>, BindError> {
    let mut parents: Vec<_> = (0..terminals).collect();
    fn root(parents: &mut [usize], mut at: usize) -> usize {
        while parents[at] != at {
            parents[at] = parents[parents[at]];
            at = parents[at];
        }
        at
    }
    for (a, b) in shorts {
        parents.extend(parents.len()..=a.max(b));
        let a = root(&mut parents, a);
        let b = root(&mut parents, b);
        parents[a.max(b)] = a.min(b);
    }
    // A component containing any retained terminal has a retained
    // representative, because we joined each larger root to the smaller.
    let mut roots: Vec<_> = (0..terminals).map(|at| root(&mut parents, at)).collect();
    if !probes.is_empty() {
        let mut held = vec![true; terminals];
        for &(at, ..) in probes {
            held[at] = false;
        }
        for (at, &component) in roots.iter().enumerate() {
            if held[at] {
                held[component] = true;
            }
        }
        for &(at, net, file, byte, read) in probes {
            if read && !held[roots[at]] {
                return Err(BindError::UndeterminedPotential {
                    module,
                    net,
                    file,
                    byte,
                });
            }
        }
        // Ports precede the internal nets and are never probe-only, so
        // terminal 0 is held.
        for component in &mut roots {
            if !held[*component] {
                *component = 0;
            }
        }
    }
    Ok(roots
        .into_iter()
        .enumerate()
        .filter(|(at, root)| at != root)
        .collect())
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
