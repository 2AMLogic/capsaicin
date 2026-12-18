//! Numeric expressions in `.param` statements, instance parameters and
//! model cards.
//!
//! They are parsed and evaluated by the workspace's one SPICE expression
//! evaluator, `capsaicin_netlist::expr`, which owns the grammar, the number
//! scanner and the function table and is measured against ngspice there
//! (`docs/netlist-subset.md`). This module is what a library adds on top:
//!
//! * the constants `pi`, `e` and `temper`, and `time` and `hertz`, which are
//!   0 while no analysis runs. ngspice's `.param` evaluator defines none of
//!   them (measured on ngspice 47: `pi` is an `Undefined parameter`), so
//!   they are extensions here. A parameter of the library with such a name
//!   wins over the constant.
//! * the draw flag. A statistical function (`agauss`, `aunif`, `gauss`,
//!   `unif`, `limit(nom, avar)`) evaluates to its nominal value: the mean
//!   of a Gaussian or the centre of a uniform distribution. A draw belongs
//!   to a Monte Carlo run, not to a resolved parameter set, so
//!   [`Value::statistical`] says whether the value depended on one: the
//!   evaluator evaluates the expression a second time with every draw
//!   shifted, and a value that did not move is deterministic. A mismatch
//!   term that a switch multiplies by zero is the case sky130 has: with
//!   `mc_mm_switch = 0` the value is the same for every draw.

use std::collections::BTreeMap;

use capsaicin_netlist::expr::{self as spice, ParamScope};

use crate::error::Error;

/// A binding of parameter names to values for one evaluation. Parsed
/// expressions pass names in the form returned by
/// [`capsaicin_netlist::expr::normalize_param_name`].
pub trait Scope {
    fn lookup(&self, name: &str) -> Option<f64>;

    /// The value `name` takes when every draw it depends on is shifted, or
    /// `None` when it does not depend on a draw. A parameter whose
    /// expression holds a statistical function reaches an expression only
    /// through `lookup`, so this is how the draw stays visible.
    fn lookup_shifted(&self, _name: &str) -> Option<f64> {
        None
    }
}

impl Scope for BTreeMap<String, f64> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.get(name).copied()
    }
}

/// The result of evaluating an expression.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value {
    pub number: f64,
    /// The value depends on a statistical function, whose nominal value it
    /// took.
    pub statistical: bool,
}

/// A parsed numeric expression.
#[derive(Clone, Debug)]
pub struct Expr(spice::Expr);

/// Parses `text` as a plain number: an optional sign, digits, an optional
/// engineering suffix. Anything else is not, a digit after the suffix
/// included: ngspice refuses `1k3`.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim_ascii();
    let (negative, body) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let value = spice::parse_number(body)?;
    Some(if negative { -value } else { value })
}

impl Expr {
    /// Parses `text`, which may be wrapped in `{...}`.
    pub fn parse(text: &str) -> Result<Self, Error> {
        spice::parse_at(text, 0, 0)
            .map(Self)
            .map_err(|e| Error::new(format!("cannot parse `{text}`: {}", e.message)))
    }

    /// Evaluates the expression at 27 °C.
    pub fn eval(&self, scope: &dyn Scope) -> Result<Value, Error> {
        self.eval_at_temperature(scope, 27.0)
    }

    /// Evaluates the expression with `temper` set to `celsius`.
    pub fn eval_at_temperature(&self, scope: &dyn Scope, celsius: f64) -> Result<Value, Error> {
        let (number, shifted) = self.eval_pair(scope, celsius)?;
        Ok(Value {
            number,
            statistical: shifted.is_some_and(|s| s != number),
        })
    }

    /// The value, and the value with every draw shifted by one when the
    /// expression met a draw, directly or through a parameter.
    pub(crate) fn eval_pair(
        &self,
        scope: &dyn Scope,
        celsius: f64,
    ) -> Result<(f64, Option<f64>), Error> {
        self.0
            .eval_shifted(&Constants {
                scope,
                temper: celsius,
            })
            .map_err(|e| Error::new(e.message))
    }
}

/// A library's scope, with the constants a library may use beside it.
struct Constants<'a> {
    scope: &'a dyn Scope,
    temper: f64,
}

impl ParamScope for Constants<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.scope
            .lookup(name)
            .or_else(|| constant(name, self.temper))
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        self.scope.lookup_shifted(name)
    }
}

/// `pi`, `e` and `temper`; `time` and `hertz` are 0 while no analysis runs.
fn constant(name: &str, temper: f64) -> Option<f64> {
    match name {
        "pi" => Some(std::f64::consts::PI),
        "e" => Some(std::f64::consts::E),
        "temper" => Some(temper),
        "time" | "hertz" => Some(0.0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(text: &str) -> f64 {
        Expr::parse(text)
            .unwrap()
            .eval(&BTreeMap::<String, f64>::new())
            .unwrap()
            .number
    }

    fn error(text: &str) -> String {
        Expr::parse(text)
            .and_then(|e| e.eval(&BTreeMap::<String, f64>::new()))
            .unwrap_err()
            .message()
            .to_owned()
    }

    /// Where the two evaluators this crate and `capsaicin-netlist` used to
    /// carry disagreed, ngspice-47 decided, and both crates follow it now:
    /// `1a` is atto and the micro sign is `u`; `atan2` and `hypot` are
    /// extensions ngspice's `.param` does not define, and are the same
    /// functions in both crates.
    #[test]
    fn overflow_is_infinity_and_repeated_minus_before_a_group_needs_a_number_after_it() {
        assert_eq!(eval("1/1e400"), 0.0);
        assert_eq!(parse_number("1e400"), Some(f64::INFINITY));
        assert_eq!(eval("2^--1"), 0.5);
        assert!(Expr::parse("2^--(2)").is_err());
        // A `-` after an operator negates the next number, here the `1`.
        assert_eq!(eval("2^--(2)+1"), 3.0);
    }

    /// What ngspice-47 printed for the power probes of
    /// `capsaicin-netlist/tests/probes/expressions.sp` (series `n` and
    /// `m`), at that probe's tolerance. After an operator `-` negates the
    /// next number, not the operand after it, and `^` raises the magnitude
    /// of its base.
    #[test]
    fn power_expressions_match_ngspice() {
        let close = |got: f64, expected: f64| {
            (got - expected).abs() <= 1e-12 * got.abs().max(expected.abs()).max(1.0)
        };
        for (id, text, oracle) in [
            ("n01", "2^-3+1", "1.125000000000000e+00"),
            ("n02", "2^-(3)+1", "7.000000000000001e+00"),
            ("n03", "2^(-(3))+1", "1.125000000000000e+00"),
            ("n04", "2**-(3)+1", "7.000000000000001e+00"),
            ("n05", "2^-(3)-1", "9.000000000000000e+00"),
            ("n06", "2^-(3)*2", "-1.60000000000000e+01"),
            ("n07", "2^-(3)^2", "1.562500000000000e-02"),
            ("n08", "2^-3^2", "1.562500000000000e-02"),
            ("n09", "1+-(3)+1", "3.000000000000000e+00"),
            ("n10", "0 ? 2^-(3) : 3", "-3.00000000000000e+00"),
            ("n11", "2^-abs(-3)+1", "7.000000000000001e+00"),
            ("m01", "(-4)^0.5", "2.000000000000000e+00"),
            ("m02", "(-4)**0.5", "2.000000000000000e+00"),
            ("m03", "(-4)^3", "6.400000000000000e+01"),
            ("m04", "(-4)^-1", "2.500000000000000e-01"),
            ("m05", "-4^0.5", "-2.00000000000000e+00"),
            ("m06", "(2-6)^0.5", "2.000000000000000e+00"),
        ] {
            let expected: f64 = oracle.parse().unwrap();
            let got = eval(text);
            assert!(
                close(got, expected),
                "{id}: {text} = {got:e} here, {expected:e} in ngspice"
            );
        }
        for (text, value) in [
            ("2^-(3)^2^-(1)+1", -0.984375),
            ("2^--3", 0.125),
            ("2^-(3)?1:2", -1.0),
            ("2*-(3)+1", 5.0),
            ("2^-(3)+1*2", 6.0),
            ("min(2^-(3)+1, 5)", 5.0),
            ("2^(-3)+1", 1.125),
            ("-(3)+1", -2.0),
            ("(-4)^1.5", 8.0),
            ("(0-4)^3", 64.0),
        ] {
            assert_eq!(eval(text), value, "{text}");
        }
        let scope = BTreeMap::from([("a".to_owned(), 3.0), ("m".to_owned(), -4.0)]);
        let value = Expr::parse("2^-a*2").unwrap().eval(&scope).unwrap();
        assert_eq!(value.number, -16.0);
        let value = Expr::parse("m^0.5").unwrap().eval(&scope).unwrap();
        assert_eq!(value.number, 2.0);
        assert_eq!(eval("(-3)^0.37"), eval("3^0.37"));
        assert!(eval("pow(-4, 0.5)").is_nan());
    }

    /// No number left for a `-` that follows an operator: ngspice stops on
    /// each of these with `wrongly determined negation`.
    #[test]
    fn a_minus_after_an_operator_needs_a_number_after_it() {
        for text in [
            "2^-(3)",
            "1+2^-(3)",
            "2^-(3+1)",
            "1+-(3)",
            "2*-a",
            "2^-(3)+(1)",
            "(2^-(3))",
            "abs(2^-(3))",
            "min(2^-(3), 1)",
            "1 ? 2 : 2^-(3)",
        ] {
            let err = Expr::parse(text).unwrap_err();
            assert!(
                err.message().starts_with(&format!(
                    "cannot parse `{text}`: expected a number for '-' to negate"
                )),
                "{text}: {}",
                err.message()
            );
        }
    }

    #[test]
    fn the_inputs_the_two_evaluators_disagreed_on_agree_with_ngspice() {
        assert_eq!(eval("1a"), 1e-18);
        assert_eq!(eval("1mil"), 1e-3);
        assert_eq!(eval("1µ"), 1e-6);
        assert_eq!(eval("atan2(1,1)"), std::f64::consts::FRAC_PI_4);
        assert_eq!(eval("hypot(3,4)"), 5.0);
        assert_eq!(parse_number("1a"), Some(1e-18));
        assert_eq!(parse_number("1µ"), Some(1e-6));
    }

    #[test]
    fn plain_numbers_carry_a_sign_and_a_suffix() {
        for (text, value) in [
            ("-1.5e-7", -1.5e-7),
            ("+4u", 4e-6),
            (" 2.5 ", 2.5),
            ("1meg", 1e6),
            ("10pF", 1e-11),
            ("1E3", 1e3),
            ("5.400000e+1", 54.0),
        ] {
            assert_eq!(parse_number(text), Some(value), "{text}");
        }
        for text in ["", "-", "+", "a", "1 2", "1k3", "1.2.3"] {
            assert_eq!(parse_number(text), None, "{text}");
        }
    }

    #[test]
    fn braces_wrap_and_group_like_parentheses() {
        assert_eq!(eval("{2*3}+1"), 7.0);
        assert_eq!(eval(" ( {1+2} ) * 3 "), 9.0);
        assert_eq!(eval("1.5e-007"), 1.5e-7);
        assert_eq!(eval(".5"), 0.5);
    }

    #[test]
    fn names_are_case_insensitive() {
        assert_eq!(eval("AGAUSS(0,1.0,1)"), 0.0);
        assert_eq!(eval("LOG(E)"), 1.0);
        assert_eq!(eval("Pi").to_string(), "3.141592653589793");
    }

    /// The constants a library may use, and the scope winning over them.
    #[test]
    fn the_library_supplies_constants_unless_a_parameter_has_the_name() {
        let empty = BTreeMap::<String, f64>::new();
        assert_eq!(eval("temper"), 27.0);
        assert_eq!(eval("e").to_string(), "2.718281828459045");
        assert_eq!(eval("time"), 0.0);
        assert_eq!(eval("hertz"), 0.0);

        let scope = BTreeMap::from([("temper".to_owned(), 125.0)]);
        let value = Expr::parse("temper").unwrap().eval(&scope).unwrap();
        assert_eq!(value.number, 125.0);
        let value = Expr::parse("temper")
            .unwrap()
            .eval_at_temperature(&empty, -40.0)
            .unwrap();
        assert_eq!(value.number, -40.0);
        let err = Expr::parse("nosuch").unwrap().eval(&empty).unwrap_err();
        assert_eq!(err.message(), "undefined parameter 'nosuch'");
    }

    #[test]
    fn statistical_functions_take_their_nominal_value() {
        let scope = BTreeMap::<String, f64>::new();
        let value = |text: &str| Expr::parse(text).unwrap().eval(&scope).unwrap();
        // Pinned to ngspice 47: the relative forms are centred on 1.0.
        for (text, number) in [
            ("agauss(2,0.1,1)", 2.0),
            ("aunif(2,0.1)", 2.0),
            ("gauss(0.1)", 1.0),
            ("unif(0.1)", 1.0),
            ("gauss(2,0.1,3)", 2.0),
            ("unif(2,0.1)", 2.0),
            // `limit(nom, avar)` is `nom +- avar` there, drawn at each
            // evaluation: nominal `nom`, statistical.
            ("limit(5,1)", 5.0),
        ] {
            assert_eq!(
                value(text),
                Value {
                    number,
                    statistical: true
                },
                "{text}"
            );
        }
        // Three arguments clamp, an extension ngspice's `limit` does not know.
        assert_eq!(
            value("limit(5,1,3)"),
            Value {
                number: 3.0,
                statistical: false
            }
        );
        assert_eq!(
            value("1+2"),
            Value {
                number: 3.0,
                statistical: false
            }
        );
    }

    /// A draw that reaches the value only through a global parameter, and
    /// only when a switch lets it.
    #[test]
    fn a_draw_through_a_parameter_is_flagged() {
        struct Draw(bool);

        impl Scope for Draw {
            fn lookup(&self, name: &str) -> Option<f64> {
                (name == "mis").then_some(2.0)
            }

            fn lookup_shifted(&self, name: &str) -> Option<f64> {
                (self.0 && name == "mis").then_some(3.0)
            }
        }

        let value = Expr::parse("1+mis").unwrap().eval(&Draw(true)).unwrap();
        assert_eq!(
            value,
            Value {
                number: 3.0,
                statistical: true
            }
        );
        let value = Expr::parse("1+mis").unwrap().eval(&Draw(false)).unwrap();
        assert_eq!(
            value,
            Value {
                number: 3.0,
                statistical: false
            }
        );
    }

    #[test]
    fn a_draw_switched_off_by_zero_is_deterministic() {
        for switch in [0.0, 1.0] {
            let scope = BTreeMap::from([
                ("mc_mm_switch".to_owned(), switch),
                ("l".to_owned(), 0.15),
                ("w".to_owned(), 1.0),
                ("mult".to_owned(), 1.0),
                ("slope".to_owned(), 3.356e-3),
            ]);
            let text = "0.4112+MC_MM_SWITCH*AGAUSS(0,1.0,1)*(slope/sqrt(l*w*mult))";
            let value = Expr::parse(text).unwrap().eval(&scope).unwrap();
            assert_eq!(value.statistical, switch != 0.0, "switch = {switch}");
            if switch == 0.0 {
                assert_eq!(value.number, 0.4112);
            }
        }
    }

    /// ngspice refuses an undefined parameter behind `&&`, `||` and in the
    /// untaken branch of `?:`, as anywhere else. Nothing is skipped here.
    #[test]
    fn nothing_hides_an_undefined_parameter() {
        for text in [
            "0 && undefined",
            "1 || undefined",
            "0 ? undefined : 7",
            "1 ? 7 : undefined",
        ] {
            assert_eq!(error(text), "undefined parameter 'undefined'", "{text}");
        }
    }

    #[test]
    fn errors_carry_the_offence() {
        let scope = BTreeMap::<String, f64>::new();
        let err = Expr::parse("1+foo").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "undefined parameter 'foo'");
        for (text, message) in [
            (
                "wiggle(1)",
                "cannot parse `wiggle(1)`: 'wiggle' is not a parameter and not a known function",
            ),
            (
                "sqrt(1,2)",
                "cannot parse `sqrt(1,2)`: sqrt takes 1 argument, 2 given",
            ),
            (
                "gauss(1,2)",
                "cannot parse `gauss(1,2)`: gauss takes 1 or 3 arguments, 2 given",
            ),
        ] {
            assert_eq!(Expr::parse(text).unwrap_err().message(), message, "{text}");
        }
        for bad in [
            "1+", "(1", "1 2", "", "2 3", "*3", "1?", "1 ? 2", "1k3", "a b",
        ] {
            assert!(Expr::parse(bad).is_err(), "{bad:?} should not parse");
        }
        assert_eq!(
            Expr::parse("1+").unwrap_err().message(),
            "cannot parse `1+`: expected a number, parameter or '(', found end of expression"
        );
    }
}
