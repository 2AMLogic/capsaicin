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
//!   wins over the constant, and while it is declared but still pending,
//!   the expression waits for it. `temper` is the exception: it is the
//!   circuit temperature whatever parameter bears that name, as ngspice-47
//!   reads it.
//! * the draw flag. A statistical function (`agauss`, `aunif`, `gauss`,
//!   `unif`, `limit(nom, avar)`) evaluates to its nominal value: the mean
//!   of a Gaussian or the centre of a uniform distribution. A draw belongs
//!   to a Monte Carlo run, not to a resolved parameter set, so
//!   [`Value::statistical`] says whether the value depended on one: the
//!   evaluator evaluates the expression a second time with every draw
//!   shifted, and a value that did not move is deterministic. A mismatch
//!   term that a switch multiplies by zero is the case sky130 has: with
//!   `mc_mm_switch = 0` the value is the same for every draw.
//! * `v(a, b)`, the voltage of node `a` relative to node `b`, and `v(a)`,
//!   that of node `a` to ground: the expression of a behavioural resistor
//!   reads them, as those of gf180mcu's 10 V devices do. A scope that knows
//!   node voltages answers through [`Scope::voltage`]; for any other scope
//!   the expression does not evaluate, and [`Expr::node_voltages`] lets a
//!   caller tell beforehand which nodes it asks for. Each reference is
//!   answered from its position in that list, not by the names it was
//!   written with: a scope that carried the nodes on to other names, as the
//!   model-card reader does through a subcircuit call, may have swapped two
//!   of them.

use std::collections::BTreeMap;

use capsaicin_netlist::expr::{self as spice, ExprKind, ParamScope};

use crate::error::Error;

/// A binding of parameter names to values for one evaluation. Parsed
/// expressions pass names in the form returned by
/// [`capsaicin_netlist::expr::normalize_param_name`]. A binding named
/// `temper` is not read: the circuit temperature is the one
/// [`Expr::eval_at_temperature`] is asked for, as it is in ngspice.
pub trait Scope {
    fn lookup(&self, name: &str) -> Option<f64>;

    /// The voltage that the `v(a, b)` at `position` reads, where `position`
    /// is its index in [`Expr::node_voltages`] and `a` and `b` are the
    /// names it was written with; `None` where the caller knows no node
    /// voltages.
    fn voltage(&self, _position: usize, _a: &str, _b: &str) -> Option<f64> {
        None
    }

    /// Whether `name` is declared but has no value yet. No built-in
    /// constant but `temper` answers for such a name, so the expression
    /// does not evaluate until the declaration has.
    fn is_pending(&self, _name: &str) -> bool {
        false
    }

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

/// A parsed numeric expression. Two are equal when they were parsed from
/// the same text (the spans are part of the comparison).
#[derive(Clone, Debug, PartialEq)]
pub struct Expr(spice::Expr);

/// Parses `text` as a plain number: an optional sign, digits, an optional
/// engineering suffix. Anything else is not, a digit after the suffix
/// included: ngspice refuses `1k3`.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    spice::parse_signed_number(text.trim_ascii())
}

impl Expr {
    /// Parses `text`, which may be wrapped in `{...}`.
    pub fn parse(text: &str) -> Result<Self, Error> {
        spice::parse_at(text, 0, 0)
            .map(Self)
            .map_err(|e| Error::new(format!("cannot parse `{text}`: {}", e.message)))
    }

    /// The parameters the expression reads: every name but the built-ins
    /// `pi`, `e`, `temper`, `time` and `hertz`, and not the nodes a
    /// `v(a, b)` names. Each once, in the order met.
    pub fn parameters(&self) -> Vec<&str> {
        let mut names = self.parameter_references();
        names.retain(|name| !matches!(*name, "pi" | "e" | "time" | "hertz"));
        names
    }

    /// Names that can refer to parameters in a value expression.
    /// `temper` always reads the circuit temperature in this context.
    pub(crate) fn parameter_references(&self) -> Vec<&str> {
        let mut names = self.identifiers();
        names.retain(|name| *name != "temper");
        names
    }

    /// Every name the expression reads, the built-ins' among them: a
    /// parameter declared as `e` or `pi` shadows the constant.
    pub(crate) fn identifiers(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        // The arguments of `v` are nodes, not parameters.
        let mut nodes: Vec<*const spice::Expr> = Vec::new();
        self.0.walk(&mut |node| {
            if let ExprKind::Call(name, args) = &node.kind {
                if name == "v" {
                    nodes.extend(args.iter().map(std::ptr::from_ref));
                }
            }
            if let ExprKind::Ident(name) = &node.kind {
                if !nodes.contains(&std::ptr::from_ref(node)) && !names.contains(&name.as_str()) {
                    names.push(name);
                }
            }
        });
        names
    }

    /// The nodes of every `v(a, b)` in the expression, in the order met:
    /// `(a, b)`, and `(a, "0")` for `v(a)`. The `i`-th is what the `v` at
    /// position `i` reads, whichever branch of the expression it is in.
    pub fn node_voltages(&self) -> Vec<(&str, &str)> {
        let mut nodes = Vec::new();
        self.0.walk(&mut |node| {
            if let ExprKind::Call(name, args) = &node.kind {
                if name == "v" {
                    match args.as_slice() {
                        [a] => nodes.extend(node_name(a).map(|a| (a, "0"))),
                        [a, b] => nodes.extend(node_name(a).zip(node_name(b))),
                        _ => {}
                    }
                }
            }
        });
        nodes
    }

    /// Whether the expression reads the circuit temperature, `temper`.
    pub fn reads_temper(&self) -> bool {
        self.reads_variable(|name| name == "temper")
    }

    pub(crate) fn reads_time_or_hertz(&self) -> bool {
        self.reads_variable(|name| matches!(name, "time" | "hertz"))
    }

    fn reads_variable(&self, matches: fn(&str) -> bool) -> bool {
        let mut reads = false;
        self.0.walk(&mut |node| {
            reads |= matches!(&node.kind, ExprKind::Ident(name) if matches(name));
        });
        reads
    }

    /// Evaluates the expression at 27 °C.
    pub fn eval(&self, scope: &dyn Scope) -> Result<Value, Error> {
        self.eval_at_temperature(scope, 27.0)
    }

    /// Evaluates the expression with `temper` set to `celsius`. A
    /// parameter of `scope` named `temper` is not read: ngspice keeps
    /// `temper` the circuit temperature whatever parameter bears that
    /// name (`tests/temper_oracle.rs`). A parameter named `pi`, `e`,
    /// `time` or `hertz` does replace its built-in.
    pub fn eval_at_temperature(&self, scope: &dyn Scope, celsius: f64) -> Result<Value, Error> {
        let (number, shifted) = self.eval_pair(scope, celsius, spice::ThreeArgLimit::Clamp)?;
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
        limit: spice::ThreeArgLimit,
    ) -> Result<(f64, Option<f64>), Error> {
        self.0
            .eval_shifted_with_limit(
                &Constants {
                    scope,
                    temper: Some(celsius),
                    nodes: self.node_voltages(),
                },
                limit,
            )
            .map_err(|e| Error::new(e.message))
    }

    /// As [`Expr::eval_pair`], in the context ngspice expands a deck in,
    /// where an `.if` condition is read: the names are the parameters of
    /// `scope` and nothing else. A parameter named `temper` is read like
    /// any other, and no constant, `temper` among them, answers for a
    /// name that no parameter has. Measured on ngspice-47 by
    /// `tools/oracle/sg13-mos`.
    pub(crate) fn eval_pair_expanding(
        &self,
        scope: &dyn Scope,
    ) -> Result<(f64, Option<f64>), Error> {
        self.0
            .eval_shifted(&Constants {
                scope,
                temper: None,
                nodes: self.node_voltages(),
            })
            .map_err(|e| Error::new(e.message))
    }
}

/// The node a bare name names, as an argument of `v`; `None` for any
/// other argument.
fn node_name(arg: &spice::Expr) -> Option<&str> {
    match &arg.kind {
        ExprKind::Ident(name) => Some(name),
        _ => None,
    }
}

/// A library's scope, with the constants a library may use beside it.
struct Constants<'a> {
    scope: &'a dyn Scope,
    /// The circuit temperature, or `None` where the deck is expanded and
    /// only the scope's parameters are read.
    temper: Option<f64>,
    /// [`Expr::node_voltages`] of the expression being evaluated.
    nodes: Vec<(&'a str, &'a str)>,
}

impl ParamScope for Constants<'_> {
    fn lookup(&self, name: &str) -> Option<f64> {
        // The circuit temperature before the scope: a parameter named
        // `temper`, local or global, a subcircuit default or a call's
        // argument, does not replace it in ngspice-47
        // (`tests/temper_oracle.rs`). The other built-ins a parameter of
        // the scope does replace.
        let Some(temper) = self.temper else {
            return self.scope.lookup(name);
        };
        if name == "temper" {
            return Some(temper);
        }
        self.scope
            .lookup(name)
            .or_else(|| constant(name, temper).filter(|_| !self.scope.is_pending(name)))
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        // No draw reaches `temper`: the scope's binding of it is not read.
        if name == "temper" && self.temper.is_some() {
            return None;
        }
        self.scope.lookup_shifted(name)
    }

    fn voltage(&self, a: &str, b: &str) -> Option<f64> {
        // The evaluator passes each name as it stands in the parsed
        // expression, so its address tells one reference from another that
        // is written the same.
        let position = self
            .nodes
            .iter()
            .position(|(node, _)| std::ptr::eq(node.as_ptr(), a.as_ptr()))?;
        self.scope.voltage(position, a, b)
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

    /// ngspice-47 keeps `temper` the circuit temperature whatever parameter
    /// bears that name (`tests/temper_oracle.rs`): a scope cannot supply
    /// it, and the other built-ins it can.
    #[test]
    fn the_library_supplies_constants_unless_a_parameter_has_the_name() {
        let empty = BTreeMap::<String, f64>::new();
        assert_eq!(eval("temper"), 27.0);
        assert_eq!(eval("e").to_string(), "2.718281828459045");
        assert_eq!(eval("time"), 0.0);
        assert_eq!(eval("hertz"), 0.0);
        let err = Expr::parse("nosuch").unwrap().eval(&empty).unwrap_err();
        assert_eq!(err.message(), "undefined parameter 'nosuch'");

        let scope = BTreeMap::from([("temper".to_owned(), 125.0)]);
        let value = Expr::parse("temper").unwrap().eval(&scope).unwrap();
        assert_eq!(value.number, 27.0, "the temperature `eval` asks for");
        let value = Expr::parse("temper*1u")
            .unwrap()
            .eval_at_temperature(&scope, -40.0)
            .unwrap();
        assert_eq!(value.number, -40.0 * 1e-6);
        for (name, builtin) in [
            ("pi", std::f64::consts::PI),
            ("e", std::f64::consts::E),
            ("time", 0.0),
            ("hertz", 0.0),
        ] {
            let scope = BTreeMap::from([(name.to_owned(), 7.0)]);
            let value = Expr::parse(name).unwrap().eval(&scope).unwrap();
            assert_eq!(value.number, 7.0, "{name} replaces its built-in");
            assert_eq!(eval(name), builtin, "{name} alone");
        }
    }

    /// A scope with the parameters of the drift resistor and the voltages
    /// of two nodes, as a caller that knows the biases of an instance
    /// supplies them: the drain at `d` volts, the source at ground and
    /// the circuit at `celsius`, the temperature the expression is
    /// evaluated at.
    struct Nodes {
        parameters: BTreeMap<String, f64>,
        d: f64,
        celsius: f64,
    }

    impl Nodes {
        fn new(d: f64, celsius: f64, dtemp: f64) -> Self {
            Self {
                parameters: BTreeMap::from([
                    ("w".to_owned(), 25e-6),
                    ("nf".to_owned(), 1.0),
                    ("wb".to_owned(), -2.8512e-7),
                    ("dtemp".to_owned(), dtemp),
                    ("l".to_owned(), 0.6e-6),
                    ("lb".to_owned(), -1.0648e-6),
                ]),
                d,
                celsius,
            }
        }

        fn eval(&self, text: &str) -> Value {
            Expr::parse(text)
                .unwrap()
                .eval_at_temperature(self, self.celsius)
                .unwrap()
        }
    }

    impl Scope for Nodes {
        fn lookup(&self, name: &str) -> Option<f64> {
            self.parameters.get(name).copied()
        }

        fn voltage(&self, _: usize, a: &str, b: &str) -> Option<f64> {
            let node = |name: &str| match name {
                "d" => Some(self.d),
                "s" | "0" => Some(0.0),
                _ => None,
            };
            Some(node(a)? - node(b)?)
        }
    }

    /// A scope that answers each `v(a, b)` from the pair of ports at its
    /// position, as the resolver does: `pairs` holds the ports each
    /// reference reads, whatever names it was written with.
    struct Positioned {
        pairs: Vec<(&'static str, &'static str)>,
        potential: fn(&str) -> Option<f64>,
    }

    impl Scope for Positioned {
        fn lookup(&self, _name: &str) -> Option<f64> {
            None
        }

        fn voltage(&self, position: usize, _a: &str, _b: &str) -> Option<f64> {
            let (a, b) = self.pairs[position];
            Some((self.potential)(a)? - (self.potential)(b)?)
        }
    }

    /// The drift resistor of gf180mcu's `nfet_10v0_asym`, which reads the
    /// voltage between two ports, the circuit temperature and parameters.
    const DRIFT: &str = concat!(
        "max(1e-2,(0.17322*1.2*(1+5.5e-4*(temper+dtemp-25)))/(w/nf-wb)",
        "*tanh(4.631e-3*(v(d,s)-1.1181*(l-lb)/(0.6e-6-lb))))"
    );

    #[test]
    fn a_scope_can_supply_node_voltages() {
        // The drain at 10 V, the source at ground and the circuit at 125 °C.
        let nodes = Nodes::new(10.0, 125.0, 0.0);
        // 356.535318... ohms: what ngspice-47 gave the resistor at these
        // biases, from the drop it left at the current it carried.
        let value = nodes.eval(DRIFT);
        let expected = 356.53531847505707;
        assert!((value.number - expected).abs() < 1e-9, "{}", value.number);
        // With `dtemp` 20: 360.252748... ohms, the same value times
        // 1.066 / 1.055.
        let nodes = Nodes::new(10.0, 125.0, 20.0);
        let value = nodes.eval(DRIFT);
        assert!(
            (value.number - 360.2527483359345).abs() < 1e-9,
            "{}",
            value.number
        );
        // `v(a)` is node `a` to ground.
        let value = nodes.eval("v(d)");
        assert_eq!(value.number, 10.0);
        let value = nodes.eval("v(s,d)");
        assert_eq!(value.number, -10.0);
    }

    #[test]
    fn without_node_voltages_an_expression_that_reads_them_does_not_evaluate() {
        let scope = BTreeMap::<String, f64>::new();
        let err = Expr::parse("1+v(d,s)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(
            err.message(),
            "`v(d, s)` reads a node voltage, which is not known here"
        );
        let err = Expr::parse("v(d,s,d)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "`v` takes 1 or 2 argument(s), not 3");
        let err = Expr::parse("v(d+1,s)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "`v` takes node names, not expressions");
        // A number is no node name either; digits alone are one.
        let err = Expr::parse("v(2.5)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "`v` takes node names, not expressions");
        let err = Expr::parse("v(2)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(
            err.message(),
            "`v(2, 0)` reads a node voltage, which is not known here"
        );
    }

    /// Three references written over four names, `a`, `b`, `x` and `y`,
    /// answered from the ports `p` over `q`, `q` over `p` and `r` over
    /// `q`, which stand at 3, 1 and 10 V: 2, -2 and 9 V. The second sits
    /// where an evaluation may skip it, and the third keeps its own
    /// position when it does.
    #[test]
    fn a_voltage_reference_keeps_its_position_past_one_an_evaluation_skips() {
        let scope = Positioned {
            pairs: vec![("p", "q"), ("q", "p"), ("r", "q")],
            potential: |port| match port {
                "p" => Some(3.0),
                "q" => Some(1.0),
                "r" => Some(10.0),
                _ => None,
            },
        };
        assert_eq!(
            Expr::parse("v(a,b) + (c ? v(a,b) : v(x,y))")
                .unwrap()
                .node_voltages(),
            [("a", "b"), ("a", "b"), ("x", "y")]
        );
        for (text, expected) in [
            // The branch not taken leaves the reference after it at its
            // position.
            ("v(a,b) + (1 ? v(a,b) : v(x,y))", 0.0),
            ("v(a,b) + (0 ? v(a,b) : v(x,y))", 11.0),
            ("(v(b,a) ? v(x,y) : 0) + v(a,b)", 7.0),
            ("(!v(b,a) ? v(x,y) : 0) + v(a,b)", 9.0),
            ("max(v(a,b), 0 ? v(a,b) : v(x,y))", 9.0),
            // The same past an operand that `&&` and `||` skip, and one
            // they do not.
            ("v(a,b) + (0 && v(a,b)) + v(x,y)", 11.0),
            ("v(a,b) + (1 || v(a,b)) + v(x,y)", 12.0),
            ("v(a,b) + (0 || v(a,b)) + v(x,y)", 12.0),
        ] {
            let value = Expr::parse(text).unwrap().eval(&scope).unwrap();
            assert_eq!(value.number, expected, "{text}");
        }
    }

    #[test]
    fn an_expression_names_its_parameters_nodes_and_temperature() {
        let expression = Expr::parse(DRIFT).unwrap();
        assert_eq!(
            expression.parameters(),
            ["dtemp", "w", "nf", "wb", "l", "lb"],
            "`temper` is not a parameter, nor are the nodes of `v`"
        );
        assert_eq!(expression.node_voltages(), [("d", "s")]);
        assert!(expression.reads_temper());
        let expression = Expr::parse("a*(v(d)+v(s,d))+b*sqrt(pi)+tem").unwrap();
        assert_eq!(expression.parameters(), ["a", "b", "tem"]);
        assert_eq!(expression.node_voltages(), [("d", "0"), ("s", "d")]);
        assert!(!expression.reads_temper());
        let expression = Expr::parse("1 ? v(x,y) : v(1.5)").unwrap();
        assert_eq!(
            expression.node_voltages(),
            [("x", "y")],
            "an argument that is no name is no node"
        );
        // A node named by digits alone is a name: `1` and `2` are the ports
        // of gf180mcu's `nplus_u_m1`.
        let expression = Expr::parse("v(1,2)").unwrap();
        assert_eq!(expression.parameters(), Vec::<&str>::new());
        assert_eq!(expression.node_voltages(), [("1", "2")]);
        // A number with a fraction is no node name.
        assert!(Expr::parse("v(1.5,2)").unwrap().node_voltages().is_empty());
        assert_eq!(
            Expr::parse("e+hertz+time+1").unwrap().parameters(),
            Vec::<&str>::new()
        );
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
