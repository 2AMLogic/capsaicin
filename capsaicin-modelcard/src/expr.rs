//! Numeric expressions in `.param` statements, instance parameters and
//! model cards.
//!
//! The grammar is the usual SPICE numeric-expression subset: numbers with
//! engineering suffixes, parameters, function calls, the arithmetic,
//! relational and logical operators with C precedence, and the `?:`
//! conditional. Braces `{...}` group like parentheses.
//!
//! Where ngspice's `.param` evaluator has the same function, this one
//! follows it: `log` is the natural logarithm, `pwr` takes the magnitude
//! of its base, as `^` and `**` do, `**` associates to the left, and a `-`
//! after an operator negates the next number rather than the operand after
//! it (`2^-(3)+1` is 7; `capsaicin-netlist/src/expr.rs` and
//! `docs/netlist-subset.md` have the measured rule). `atan2`, `hypot`, `inv`,
//! `stp`, `uramp`, `pwrs` and a three-argument `limit` are deliberate
//! extensions: ngspice's `.param` evaluator does not define them (or, for
//! `limit`, defines only the two-argument form), so there is no oracle value.
//!
//! `v(a, b)` is the voltage of node `a` relative to node `b`, and `v(a)`
//! that of node `a` to ground: the expression of a behavioural resistor
//! reads them, as those of gf180mcu's 10 V devices do. A scope that knows
//! node voltages answers through [`Scope::voltage`]; for any other scope
//! the expression does not evaluate, and [`Expr::node_voltages`] lets a
//! caller tell beforehand which nodes it asks for. Each reference is
//! answered from its position in that list, not by the names it was
//! written with: a scope that carried the nodes on to other names, as the
//! model-card reader does through a subcircuit call, may have swapped two
//! of them. The position is fixed when the expression is parsed, since an
//! evaluation skips the branch of a `?:` it does not take and the operand
//! `&&` and `||` short-circuit past.
//!
//! Statistical functions (`agauss`, `aunif`, `gauss`, `unif`,
//! `limit(nom, avar)`) evaluate to their nominal value: the mean of a
//! Gaussian or the centre of a uniform distribution. `gauss` and `unif`
//! follow ngspice's forms: the relative one-argument `gauss(rvar)` /
//! `unif(rvar)` are centred on 1.0, and `gauss(nom, rvar, sigma)` /
//! `unif(nom, rvar)` on `nom`. (ngspice evaluates `gauss(rvar)` to
//! exactly 1.0; it is still reported as statistical here, since a Monte
//! Carlo run draws from it.) ngspice's two-argument `limit(nom, avar)` is
//! statistical too, with nominal `nom`: measured against ngspice 47
//! (`limit(5,1)` gave 4.0 or 6.0, in the default mode and under
//! `ngbehavior=hsa` alike), it is `nom` plus or minus `avar`, with the
//! sign drawn independently at each evaluation (six `limit(5,1)`
//! parameters in one deck mixed both signs within a single run), not
//! chosen by `ngbehavior`. A draw belongs to a Monte Carlo run, not to a
//! resolved parameter set. The evaluator reports whether the value
//! depends on such a draw, by evaluating the expression a second time
//! with every draw shifted: a mismatch term that a switch multiplies by
//! zero does not move the value, and the value is reported as
//! deterministic.

use std::collections::BTreeMap;

use crate::error::Error;

/// A binding of parameter names to values for one evaluation. A binding
/// named `temper` is not read: the circuit temperature is the one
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
    /// took. A draw multiplied by zero, as sky130's mismatch terms are when
    /// `mc_mm_switch = 0`, does not count: the value is then the same for
    /// every draw, and is reported as deterministic.
    pub statistical: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Num(f64),
    Var(Box<str>),
    Call(Box<str>, Vec<Node>),
    /// A `v(a)` or `v(a, b)` over node names: its position among the
    /// voltage references of the expression, and the nodes, `b` ground for
    /// `v(a)`. Any other `v(...)` stays a [`Node::Call`] and fails when it
    /// is evaluated.
    Voltage {
        position: usize,
        a: Box<str>,
        b: Box<str>,
    },
    Neg(Box<Node>),
    Not(Box<Node>),
    Binary(BinOp, Box<Node>, Box<Node>),
    Ternary(Box<Node>, Box<Node>, Box<Node>),
}

impl Node {
    fn reads_variable(&self, matches: fn(&str) -> bool) -> bool {
        match self {
            Self::Num(_) | Self::Voltage { .. } => false,
            Self::Var(name) => matches(name),
            Self::Call(_, args) => args.iter().any(|arg| arg.reads_variable(matches)),
            Self::Neg(inner) | Self::Not(inner) => inner.reads_variable(matches),
            Self::Binary(_, a, b) => a.reads_variable(matches) || b.reads_variable(matches),
            Self::Ternary(c, t, f) => {
                c.reads_variable(matches) || t.reads_variable(matches) || f.reads_variable(matches)
            }
        }
    }
}

/// A parsed numeric expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    root: Node,
}

/// Parses `text` as a plain number: an optional sign, digits, an optional
/// engineering suffix. Anything else, including a trailing unit the suffix
/// rule does not cover, is not a plain number.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let mut parser = Parser {
        src: text,
        pos: 0,
        negation: false,
    };
    let negative = parser.eat("-");
    if !negative {
        parser.eat("+");
    }
    if !(parser.digit_at(0) || (parser.char_at(0) == Some('.') && parser.digit_at(1))) {
        return None;
    }
    let value = parser.number().ok()?;
    parser.skip_ws();
    (parser.pos == parser.src.len()).then_some(if negative { -value } else { value })
}

impl Expr {
    /// Parses `text`, which may be wrapped in `{...}`.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut parser = Parser {
            src: text,
            pos: 0,
            negation: false,
        };
        parser.skip_ws();
        let root = parser.ternary(false)?;
        parser.skip_ws();
        if parser.pos != parser.src.len() {
            return Err(Error::new(format!(
                "unexpected `{}` in expression `{text}`",
                &parser.src[parser.pos..]
            )));
        }
        parser.settle_negation()?;
        let mut root = root;
        number_voltages(&mut root, &mut 0);
        Ok(Self { root })
    }

    /// The parameters the expression reads: every name but the built-ins
    /// `pi`, `e`, `temper`, `time` and `hertz`, and not the nodes a
    /// `v(a, b)` names. Each once, in the order met.
    pub fn parameters(&self) -> Vec<&str> {
        let mut names = Vec::new();
        self.collect_parameters(&self.root, &mut names);
        names
    }

    /// The nodes of every `v(a, b)` in the expression, in the order met:
    /// `(a, b)`, and `(a, "0")` for `v(a)`. The `i`-th is what the `v` at
    /// position `i` reads, whichever branch of the expression it is in.
    pub fn node_voltages(&self) -> Vec<(&str, &str)> {
        let mut nodes = Vec::new();
        self.collect_node_voltages(&self.root, &mut nodes);
        nodes
    }

    /// Whether the expression reads the circuit temperature, `temper`.
    pub fn reads_temper(&self) -> bool {
        self.root.reads_variable(|name| name == "temper")
    }

    pub(crate) fn reads_time_or_hertz(&self) -> bool {
        self.root
            .reads_variable(|name| matches!(name, "time" | "hertz"))
    }

    fn collect_parameters<'a>(&self, node: &'a Node, names: &mut Vec<&'a str>) {
        match node {
            Node::Num(_) | Node::Voltage { .. } => {}
            Node::Var(name) => {
                if !matches!(&**name, "pi" | "e" | "temper" | "time" | "hertz")
                    && !names.contains(&&**name)
                {
                    names.push(name);
                }
            }
            // The arguments of `v` are nodes, not parameters.
            Node::Call(name, _) if &**name == "v" => {}
            Node::Call(_, args) => args
                .iter()
                .for_each(|arg| self.collect_parameters(arg, names)),
            Node::Neg(inner) | Node::Not(inner) => self.collect_parameters(inner, names),
            Node::Binary(_, a, b) => {
                self.collect_parameters(a, names);
                self.collect_parameters(b, names);
            }
            Node::Ternary(c, t, f) => {
                self.collect_parameters(c, names);
                self.collect_parameters(t, names);
                self.collect_parameters(f, names);
            }
        }
    }

    fn collect_node_voltages<'a>(&self, node: &'a Node, nodes: &mut Vec<(&'a str, &'a str)>) {
        match node {
            Node::Num(_) | Node::Var(_) => {}
            Node::Voltage { a, b, .. } => nodes.push((a, b)),
            Node::Call(_, args) => args
                .iter()
                .for_each(|arg| self.collect_node_voltages(arg, nodes)),
            Node::Neg(inner) | Node::Not(inner) => self.collect_node_voltages(inner, nodes),
            Node::Binary(_, a, b) => {
                self.collect_node_voltages(a, nodes);
                self.collect_node_voltages(b, nodes);
            }
            Node::Ternary(c, t, f) => {
                self.collect_node_voltages(c, nodes);
                self.collect_node_voltages(t, nodes);
                self.collect_node_voltages(f, nodes);
            }
        }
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
        let mut ctx = Eval {
            scope,
            temper: celsius,
            perturbed: false,
            statistical: false,
        };
        let number = ctx.node(&self.root)?;
        if !ctx.statistical {
            return Ok((number, None));
        }
        // Evaluate again with every draw shifted: a value that does not
        // move does not depend on a draw.
        let mut again = Eval {
            scope,
            temper: celsius,
            perturbed: true,
            statistical: false,
        };
        Ok((number, Some(again.node(&self.root)?)))
    }
}

struct Eval<'a> {
    scope: &'a dyn Scope,
    temper: f64,
    /// Take every statistical function as its nominal value plus one.
    perturbed: bool,
    /// A statistical function was met.
    statistical: bool,
}

impl Eval<'_> {
    fn node(&mut self, node: &Node) -> Result<f64, Error> {
        match node {
            Node::Num(n) => Ok(*n),
            Node::Var(name) => {
                // The circuit temperature before the scope: a parameter
                // named `temper`, local or global, a subcircuit default
                // or a call's argument, does not replace it in ngspice-47
                // (`tests/temper_oracle.rs`). The other built-ins a
                // parameter of the scope does replace.
                if &**name == "temper" {
                    return Ok(self.temper);
                }
                if let Some(v) = self.scope.lookup(name) {
                    if let Some(shifted) = self.scope.lookup_shifted(name) {
                        self.statistical = true;
                        return Ok(if self.perturbed { shifted } else { v });
                    }
                    return Ok(v);
                }
                match &**name {
                    "pi" => Ok(std::f64::consts::PI),
                    "e" => Ok(std::f64::consts::E),
                    "time" | "hertz" => Ok(0.0),
                    _ => Err(Error::new(format!("undefined parameter `{name}`"))),
                }
            }
            Node::Neg(inner) => Ok(-self.node(inner)?),
            Node::Not(inner) => Ok(f64::from(self.node(inner)? == 0.0)),
            Node::Binary(op, a, b) => self.binary(*op, a, b),
            Node::Ternary(c, t, f) => {
                if self.node(c)? != 0.0 {
                    self.node(t)
                } else {
                    self.node(f)
                }
            }
            Node::Voltage { position, a, b } => self.voltage(*position, a, b),
            Node::Call(name, args) if &**name == "v" => Err(not_a_voltage(args)),
            Node::Call(name, args) => self.call(name, args),
        }
    }

    /// `v(a, b)`: the voltage of node `a` relative to node `b`, or of node
    /// `a` to ground for `v(a)`.
    fn voltage(&self, position: usize, a: &str, b: &str) -> Result<f64, Error> {
        self.scope.voltage(position, a, b).ok_or_else(|| {
            Error::new(format!(
                "`v({a}, {b})` reads a node voltage, which is not known here"
            ))
        })
    }

    fn binary(&mut self, op: BinOp, a: &Node, b: &Node) -> Result<f64, Error> {
        let x = self.node(a)?;
        if (op == BinOp::And && x == 0.0) || (op == BinOp::Or && x != 0.0) {
            return Ok(f64::from(op == BinOp::Or));
        }
        let y = self.node(b)?;
        let bool = f64::from;
        Ok(match op {
            BinOp::Add => x + y,
            BinOp::Sub => x - y,
            BinOp::Mul => x * y,
            BinOp::Div => x / y,
            BinOp::Rem => x % y,
            BinOp::Pow => x.abs().powf(y),
            BinOp::Eq => bool(x == y),
            BinOp::Ne => bool(x != y),
            BinOp::Lt => bool(x < y),
            BinOp::Le => bool(x <= y),
            BinOp::Gt => bool(x > y),
            BinOp::Ge => bool(x >= y),
            BinOp::And => bool(x != 0.0 && y != 0.0),
            BinOp::Or => bool(x != 0.0 || y != 0.0),
        })
    }

    fn call(&mut self, name: &str, args: &[Node]) -> Result<f64, Error> {
        let arity = ARITY
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, a)| *a)
            .or_else(|| {
                STATISTICAL
                    .iter()
                    .find(|(n, _, _)| *n == name)
                    .map(|(_, a, _)| a[0])
            });
        let Some(arity) = arity else {
            return Err(Error::new(format!("unknown function `{name}`")));
        };
        // `limit` has a deterministic three-argument form (in `ARITY`) and a
        // statistical two-argument form (in `STATISTICAL`): the argument
        // count picks the table.
        let statistical = STATISTICAL
            .iter()
            .find(|(n, _, _)| *n == name)
            .filter(|_| !(name == "limit" && args.len() == 3));
        let single = [arity];
        let allowed = statistical.map_or(&single[..], |(_, a, _)| *a);
        if !allowed.contains(&args.len()) {
            let list: Vec<String> = allowed.iter().map(ToString::to_string).collect();
            return Err(Error::new(format!(
                "`{name}` takes {} argument(s), not {}",
                list.join(" or "),
                args.len()
            )));
        }
        let mut values = [0.0f64; 3];
        for (slot, arg) in values.iter_mut().zip(args) {
            *slot = self.node(arg)?;
        }
        let [x, y, z] = values;
        if let Some((_, _, nominal)) = statistical {
            self.statistical = true;
            let value = nominal(args.len(), x, y);
            return Ok(if self.perturbed { value + 1.0 } else { value });
        }
        Ok(match name {
            "abs" => x.abs(),
            "acos" => x.acos(),
            "acosh" => x.acosh(),
            "asin" => x.asin(),
            "asinh" => x.asinh(),
            "atan" => x.atan(),
            "atanh" => x.atanh(),
            "atan2" => x.atan2(y),
            "ceil" => x.ceil(),
            "cos" => x.cos(),
            "cosh" => x.cosh(),
            "exp" => x.exp(),
            "floor" => x.floor(),
            "hypot" => x.hypot(y),
            "inv" => 1.0 / x,
            "limit" => x.max(y).min(z),
            // ngspice's `log` is the natural logarithm, as `ln`.
            "log" | "ln" => x.ln(),
            "log10" => x.log10(),
            "max" => x.max(y),
            "min" => x.min(y),
            "pow" => x.powf(y),
            // ngspice's `pwr` raises the magnitude: |x|^y.
            "pwr" => x.abs().powf(y),
            // `pwrs` has no ngspice counterpart; it keeps the sign.
            "pwrs" => {
                if x < 0.0 {
                    -(-x).powf(y)
                } else {
                    x.powf(y)
                }
            }
            "sgn" => {
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            }
            "sin" => x.sin(),
            "sinh" => x.sinh(),
            "sqrt" => x.sqrt(),
            "stp" => f64::from(x > 0.0),
            "tan" => x.tan(),
            "tanh" => x.tanh(),
            "ternary_fcn" => {
                if x != 0.0 {
                    y
                } else {
                    z
                }
            }
            "uramp" => {
                if x > 0.0 {
                    x
                } else {
                    0.0
                }
            }
            _ => unreachable!("every name with an arity is evaluated above"),
        })
    }
}

/// Deterministic functions and their arity.
const ARITY: &[(&str, usize)] = &[
    ("abs", 1),
    ("acos", 1),
    ("acosh", 1),
    ("asin", 1),
    ("asinh", 1),
    ("atan", 1),
    ("atanh", 1),
    ("atan2", 2),
    ("ceil", 1),
    ("cos", 1),
    ("cosh", 1),
    ("exp", 1),
    ("floor", 1),
    ("hypot", 2),
    ("inv", 1),
    ("limit", 3),
    ("ln", 1),
    ("log", 1),
    ("log10", 1),
    ("max", 2),
    ("min", 2),
    ("pow", 2),
    ("pwr", 2),
    ("pwrs", 2),
    ("sgn", 1),
    ("sin", 1),
    ("sinh", 1),
    ("sqrt", 1),
    ("stp", 1),
    ("tan", 1),
    ("tanh", 1),
    ("ternary_fcn", 3),
    ("uramp", 1),
];

/// Statistical functions: name, accepted argument counts, and the nominal
/// value as a function of the argument count and the first two arguments.
///
/// The one-argument relative forms `gauss(rvar)` and `unif(rvar)` are
/// centred on 1.0, not 0.0, and `gauss(nom, rvar, sigma)` and
/// `unif(nom, rvar)` on `nom`: measured against ngspice 47 (`.param`
/// evaluator, also under `ngbehavior=hsa`).
type Nominal = fn(usize, f64, f64) -> f64;

const STATISTICAL: &[(&str, &[usize], Nominal)] = &[
    ("agauss", &[3], |_, nom, _| nom),
    ("aunif", &[2], |_, nom, _| nom),
    ("limit", &[2], |_, nom, _| nom),
    ("gauss", &[1, 3], |n, nom, _| if n == 1 { 1.0 } else { nom }),
    ("unif", &[1, 2], |n, nom, _| if n == 1 { 1.0 } else { nom }),
];

/// Numbers the voltage references of `node` from `next`, in the order
/// met: the order of [`Expr::node_voltages`]. Each `v(a)` and `v(a, b)`
/// over node names becomes a [`Node::Voltage`] at its position; the
/// number is set here, where every branch is met, so that an evaluation
/// which skips one still reads the right pair.
fn number_voltages(node: &mut Node, next: &mut usize) {
    match node {
        Node::Num(_) | Node::Var(_) | Node::Voltage { .. } => {}
        Node::Call(name, args) if &**name == "v" => {
            let reference = match args.as_slice() {
                [Node::Var(a)] => Some((a.clone(), Box::<str>::from("0"))),
                [Node::Var(a), Node::Var(b)] => Some((a.clone(), b.clone())),
                _ => None,
            };
            if let Some((a, b)) = reference {
                *node = Node::Voltage {
                    position: *next,
                    a,
                    b,
                };
                *next += 1;
            }
        }
        Node::Call(_, args) => args.iter_mut().for_each(|arg| number_voltages(arg, next)),
        Node::Neg(inner) | Node::Not(inner) => number_voltages(inner, next),
        Node::Binary(_, a, b) => {
            number_voltages(a, next);
            number_voltages(b, next);
        }
        Node::Ternary(c, t, f) => {
            number_voltages(c, next);
            number_voltages(t, next);
            number_voltages(f, next);
        }
    }
}

/// Why a `v(...)` that is no voltage reference does not evaluate.
fn not_a_voltage(args: &[Node]) -> Error {
    if args.is_empty() || args.len() > 2 {
        return Error::new(format!("`v` takes 1 or 2 argument(s), not {}", args.len()));
    }
    Error::new("`v` takes node names, not expressions")
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    /// Whether a `-` after an operator has not yet met the number it negates.
    negation: bool,
}

impl Parser<'_> {
    fn char_at(&self, offset: usize) -> Option<char> {
        self.src[self.pos + offset..].chars().next()
    }

    fn digit_at(&self, offset: usize) -> bool {
        self.char_at(offset).is_some_and(|c| c.is_ascii_digit())
    }

    fn peek(&self) -> Option<char> {
        self.char_at(0)
    }

    fn at(&self, text: &str) -> bool {
        self.src[self.pos..].starts_with(text)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn eat(&mut self, text: &str) -> bool {
        if self.at(text) {
            self.pos += text.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, text: &str) -> Result<(), Error> {
        if self.eat(text) {
            self.skip_ws();
            Ok(())
        } else {
            Err(Error::new(format!(
                "expected `{text}` in expression `{}`",
                self.src
            )))
        }
    }

    /// Parses an expression, or the operand of an operator when
    /// `restricted` (see `unary`).
    fn ternary(&mut self, restricted: bool) -> Result<Node, Error> {
        let cond = self.or(restricted)?;
        self.skip_ws();
        if self.eat("?") {
            self.skip_ws();
            let then = self.ternary(true)?;
            self.expect(":")?;
            let otherwise = self.ternary(true)?;
            Ok(Node::Ternary(
                Box::new(cond),
                Box::new(then),
                Box::new(otherwise),
            ))
        } else {
            Ok(cond)
        }
    }

    fn or(&mut self, restricted: bool) -> Result<Node, Error> {
        self.binary_level(Self::and, "||", BinOp::Or, restricted)
    }

    fn and(&mut self, restricted: bool) -> Result<Node, Error> {
        self.binary_level(Self::comparison, "&&", BinOp::And, restricted)
    }

    fn comparison(&mut self, restricted: bool) -> Result<Node, Error> {
        let mut left = self.sum(restricted)?;
        loop {
            self.skip_ws();
            let op = if self.eat("==") {
                BinOp::Eq
            } else if self.eat("!=") {
                BinOp::Ne
            } else if self.eat("<=") {
                BinOp::Le
            } else if self.eat(">=") {
                BinOp::Ge
            } else if self.eat("<") {
                BinOp::Lt
            } else if self.eat(">") {
                BinOp::Gt
            } else {
                return Ok(left);
            };
            self.skip_ws();
            let right = self.sum(true)?;
            left = Node::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn sum(&mut self, restricted: bool) -> Result<Node, Error> {
        let mut left = self.product(restricted)?;
        loop {
            self.skip_ws();
            let op = match self.peek() {
                Some('+') => BinOp::Add,
                Some('-') => BinOp::Sub,
                _ => return Ok(left),
            };
            self.pos += 1;
            self.skip_ws();
            let right = self.product(true)?;
            left = Node::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn product(&mut self, restricted: bool) -> Result<Node, Error> {
        let mut left = self.unary(restricted)?;
        loop {
            self.skip_ws();
            let op = if self.at("*") && !self.at("**") {
                BinOp::Mul
            } else if self.at("/") {
                BinOp::Div
            } else if self.at("%") {
                BinOp::Rem
            } else {
                return Ok(left);
            };
            self.pos += 1;
            self.skip_ws();
            let right = self.unary(true)?;
            left = Node::Binary(op, Box::new(left), Box::new(right));
        }
    }

    /// Parses `operand { op operand }` for a left-associative operator.
    fn binary_level(
        &mut self,
        operand: fn(&mut Self, bool) -> Result<Node, Error>,
        op_text: &str,
        op: BinOp,
        restricted: bool,
    ) -> Result<Node, Error> {
        let mut left = operand(self, restricted)?;
        loop {
            self.skip_ws();
            if self.eat(op_text) {
                self.skip_ws();
                let right = operand(self, true)?;
                left = Node::Binary(op, Box::new(left), Box::new(right));
            } else {
                return Ok(left);
            }
        }
    }

    /// A unary operator or a power. At the start of an expression `-`
    /// negates its operand; after an operator (`restricted`) it negates the
    /// next number instead, which `primary` applies: ngspice-47 reads
    /// `2^-(3)+1` as `2^3 + (-1)`.
    fn unary(&mut self, restricted: bool) -> Result<Node, Error> {
        self.skip_ws();
        if self.eat("-") {
            self.skip_ws();
            if restricted {
                self.negation = true;
                return self.unary(true);
            }
            return Ok(Node::Neg(Box::new(self.unary(true)?)));
        }
        if self.eat("+") {
            self.skip_ws();
            return self.unary(true);
        }
        if self.eat("!") {
            self.skip_ws();
            return Ok(Node::Not(Box::new(self.unary(true)?)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Node, Error> {
        // ngspice associates `**` and `^` to the left: 2**3**2 is (2**3)**2.
        let mut base = self.primary()?;
        loop {
            self.skip_ws();
            if !(self.eat("**") || self.eat("^")) {
                return Ok(base);
            }
            self.skip_ws();
            let exponent = self.signed_primary()?;
            base = Node::Binary(BinOp::Pow, Box::new(base), Box::new(exponent));
        }
    }

    /// The operand of `**`: any number of signs, then a primary. A `-`
    /// negates the next number, which `primary` applies: `2**-3` and
    /// `2**--3` are both 0.125.
    fn signed_primary(&mut self) -> Result<Node, Error> {
        loop {
            self.skip_ws();
            if self.eat("-") {
                self.negation = true;
            } else if !self.eat("+") {
                break;
            }
        }
        self.primary()
    }

    /// The expression in a bracketed group, after its opening bracket.
    /// The group hides its contents from a waiting negation, which must
    /// have found its number by the closing bracket.
    fn bracketed(&mut self, close: &str) -> Result<Node, Error> {
        let waiting = self.negation;
        self.negation = false;
        let inner = self.ternary(false)?;
        self.expect(close)?;
        self.settle_negation()?;
        self.negation = waiting;
        Ok(inner)
    }

    /// Fails when a `-` after an operator reaches the end of an
    /// expression, an argument or a bracketed group without a number to
    /// negate. ngspice stops on the same input.
    fn settle_negation(&self) -> Result<(), Error> {
        if self.negation {
            return Err(Error::new(format!(
                "expected a number for '-' to negate in expression `{}`",
                self.src
            )));
        }
        Ok(())
    }

    fn primary(&mut self) -> Result<Node, Error> {
        self.skip_ws();
        let Some(c) = self.peek() else {
            return Err(Error::new(format!("expression `{}` ends early", self.src)));
        };
        if c.is_ascii_digit() || (c == '.' && self.digit_at(1)) {
            let value = self.number()?;
            return Ok(if std::mem::take(&mut self.negation) {
                Node::Neg(Box::new(Node::Num(value)))
            } else {
                Node::Num(value)
            });
        }
        if c.is_alphabetic() || c == '_' {
            return self.identifier();
        }
        if self.eat("(") {
            return self.bracketed(")");
        }
        if self.eat("{") {
            return self.bracketed("}");
        }
        Err(Error::new(format!(
            "unexpected `{c}` in expression `{}`",
            self.src
        )))
    }

    fn number(&mut self) -> Result<f64, Error> {
        let start = self.pos;
        while self.digit_at(0) {
            self.pos += 1;
        }
        if self.char_at(0) == Some('.') {
            self.pos += 1;
            while self.digit_at(0) {
                self.pos += 1;
            }
        }
        let exponent = matches!(self.char_at(0), Some('e' | 'E'))
            && (self.digit_at(1)
                || (matches!(self.char_at(1), Some('+' | '-')) && self.digit_at(2)));
        if exponent {
            self.pos += 1;
            if matches!(self.char_at(0), Some('+' | '-')) {
                self.pos += 1;
            }
            while self.digit_at(0) {
                self.pos += 1;
            }
        }
        let end = self.pos;
        let text = &self.src[start..end];
        let value: f64 = text
            .parse()
            .map_err(|_| Error::new(format!("bad number `{text}`")))?;
        Ok(value * self.scale_suffix())
    }

    /// Consumes an engineering suffix and any unit letters after it.
    fn scale_suffix(&mut self) -> f64 {
        let lower = self.src[self.pos..].to_ascii_lowercase();
        let (scale, taken) = if lower.starts_with("meg") {
            (1e6, 3)
        } else {
            let Some(c) = lower.chars().next() else {
                return 1.0;
            };
            let scale = match c {
                't' => 1e12,
                'g' => 1e9,
                'k' => 1e3,
                'm' => 1e-3,
                'u' | '\u{b5}' => 1e-6,
                'n' => 1e-9,
                'p' => 1e-12,
                'f' => 1e-15,
                _ => return 1.0,
            };
            (scale, c.len_utf8())
        };
        self.pos += taken;
        // Unit letters after the suffix carry no meaning: `10pF`, `1kohm`.
        while self.peek().is_some_and(|c| c.is_alphanumeric()) {
            self.pos += 1;
        }
        scale
    }

    /// An argument of `v(...)`: a node name written as digits alone, as the
    /// ports of gf180mcu's resistor subcircuits are (`v(1,2)`), is a name
    /// and not a number.
    fn node_name(&mut self) -> Result<Node, Error> {
        self.skip_ws();
        if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            let start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            if !self
                .peek()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
            {
                return Ok(Node::Var(self.src[start..self.pos].into()));
            }
            self.pos = start;
        }
        self.ternary(false)
    }

    fn identifier(&mut self) -> Result<Node, Error> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        let name = self.src[start..self.pos].to_ascii_lowercase();
        self.skip_ws();
        if self.eat("(") {
            let waiting = self.negation;
            self.negation = false;
            let mut args = Vec::new();
            self.skip_ws();
            if !self.at(")") {
                loop {
                    args.push(if name == "v" {
                        self.node_name()?
                    } else {
                        self.ternary(false)?
                    });
                    self.skip_ws();
                    if self.eat(",") {
                        self.settle_negation()?;
                        continue;
                    }
                    break;
                }
            }
            self.expect(")")?;
            self.settle_negation()?;
            self.negation = waiting;
            return Ok(Node::Call(name.into(), args));
        }
        Ok(Node::Var(name.into()))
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

    #[test]
    fn numbers_with_suffixes() {
        assert_eq!(eval("1u"), 1e-6);
        assert_eq!(
            eval("10u"),
            10.0 * 1e-6,
            "mantissa times scale, as ngspice computes it"
        );
        assert_eq!(eval("2.8e-7"), 2.8e-7);
        assert_eq!(eval("1.5e-007"), 1.5e-7);
        assert_eq!(eval(".5"), 0.5);
        assert_eq!(eval("1meg"), 1e6);
        assert_eq!(eval("1m"), 1e-3);
        assert_eq!(eval("10pF"), 1e-11);
        assert_eq!(eval("1kohm"), 1e3);
        assert_eq!(eval("1E3"), 1e3);
        assert_eq!(eval("5.400000e+1"), 54.0);
        assert_eq!(eval("2\u{b5}"), 2e-6);
    }

    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(eval("1+2*3"), 7.0);
        assert_eq!(eval("(1+2)*3"), 9.0);
        assert_eq!(eval("2**3**2"), 64.0); // left-associative, as ngspice
        assert_eq!(eval("-2**2"), -4.0);
        assert_eq!(eval("2^-1"), 0.5);
        assert_eq!(eval("{2*3}+1"), 7.0);
        assert_eq!(eval("7%4"), 3.0);
        assert_eq!(eval("1 - -2"), 3.0);
        assert_eq!(eval("--3"), 3.0);
        assert_eq!(eval("+4"), 4.0);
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
            assert_eq!(
                err.message(),
                format!("expected a number for '-' to negate in expression `{text}`"),
                "{text}"
            );
        }
    }

    #[test]
    fn comparisons_and_conditionals() {
        assert_eq!(eval("1 < 2"), 1.0);
        assert_eq!(eval("2 <= 1"), 0.0);
        assert_eq!(eval("1 == 1 && 2 != 3"), 1.0);
        assert_eq!(eval("0 || 0"), 0.0);
        assert_eq!(eval("!0"), 1.0);
        assert_eq!(eval("(3==0)?1e-15:3"), 3.0);
        assert_eq!(eval("1 ? 2 : 3 ? 4 : 5"), 2.0);
        assert_eq!(eval("0 ? 2 : 0 ? 4 : 5"), 5.0);
    }

    #[test]
    fn short_circuit_skips_the_untaken_operand() {
        let scope = BTreeMap::<String, f64>::new();
        for text in ["0 && undefined", "1 || undefined", "0 ? undefined : 7"] {
            let value = Expr::parse(text).unwrap().eval(&scope).unwrap();
            assert!(value.number.is_finite(), "{text}");
        }
        let err = Expr::parse("1 ? undefined : 7")
            .unwrap()
            .eval(&scope)
            .unwrap_err();
        assert_eq!(err.message(), "undefined parameter `undefined`");
    }

    #[test]
    fn functions() {
        assert_eq!(eval("sqrt(16)"), 4.0);
        let scope = BTreeMap::from([
            ("l".to_owned(), 4.0),
            ("w".to_owned(), 0.25),
            ("mult".to_owned(), 1.0),
        ]);
        let value = Expr::parse("sqrt(l*w*mult)").unwrap().eval(&scope).unwrap();
        assert_eq!(value.number, 1.0);
        assert_eq!(eval("AGAUSS(0,1.0,1)"), 0.0);
        assert_eq!(eval("min(3,2)"), 2.0);
        assert_eq!(eval("max(3,2)"), 3.0);
        assert_eq!(eval("limit(5,1,3)"), 3.0);
        assert_eq!(eval("pwr(-2,3)"), 8.0);
        assert_eq!(eval("pwrs(-2,3)"), -8.0);
        assert_eq!(eval("pwrs(2,3)"), 8.0);
        assert_eq!(eval("log(e)"), 1.0);
        assert_eq!(eval("log10(100)"), 2.0);
        assert_eq!(eval("ln(e)"), 1.0);
        assert_eq!(eval("sgn(-3)"), -1.0);
        assert_eq!(eval("stp(-1)"), 0.0);
        assert_eq!(eval("uramp(-1)"), 0.0);
        assert_eq!(eval("uramp(2)"), 2.0);
        assert_eq!(eval("inv(4)"), 0.25);
        assert_eq!(eval("ternary_fcn(1,2,3)"), 2.0);
        assert_eq!(eval("hypot(3,4)"), 5.0);
        assert_eq!(eval("exp(0)"), 1.0);
        assert_eq!(eval("abs(-2)"), 2.0);
        assert_eq!(eval("floor(2.7)"), 2.0);
        assert_eq!(eval("ceil(2.1)"), 3.0);
        assert_eq!(eval("atan2(1,1)"), std::f64::consts::FRAC_PI_4);
        assert_eq!(eval("cos(0)"), 1.0);
        assert_eq!(eval("temper"), 27.0);
        assert_eq!(eval("pi").to_string(), "3.141592653589793");
    }

    /// ngspice-47 keeps `temper` the circuit temperature whatever parameter
    /// bears that name (`tests/temper_oracle.rs`): a scope cannot supply
    /// it, and the other built-ins it can.
    #[test]
    fn a_scope_cannot_supply_temper() {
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
        // A node named by digits alone is a name: `1` and `2` are the ports
        // of gf180mcu's `nplus_u_m1`.
        let expression = Expr::parse("v(1,2)").unwrap();
        assert_eq!(expression.parameters(), Vec::<&str>::new());
        assert_eq!(expression.node_voltages(), [("1", "2")]);
        // A number with a fraction is no node name.
        assert!(Expr::parse("v(1.5,2)").unwrap().node_voltages().is_empty());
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
        assert_eq!(
            Expr::parse("e+hertz+time+1").unwrap().parameters(),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn statistical_functions_take_their_nominal_value() {
        let scope = BTreeMap::<String, f64>::new();
        let value = Expr::parse("agauss(2,0.1,1)")
            .unwrap()
            .eval(&scope)
            .unwrap();
        assert_eq!(
            value,
            Value {
                number: 2.0,
                statistical: true
            }
        );
        let value = Expr::parse("aunif(2,0.1)").unwrap().eval(&scope).unwrap();
        assert_eq!(
            value,
            Value {
                number: 2.0,
                statistical: true
            }
        );
        // Pinned to ngspice 47: the relative forms are centred on 1.0.
        for (text, number) in [
            ("gauss(0.1)", 1.0),
            ("unif(0.1)", 1.0),
            ("gauss(2,0.1,3)", 2.0),
            ("unif(2,0.1)", 2.0),
        ] {
            let value = Expr::parse(text).unwrap().eval(&scope).unwrap();
            assert_eq!(
                value,
                Value {
                    number,
                    statistical: true
                },
                "{text}"
            );
        }
        // `limit(nom, avar)` is `nom +- avar` with the sign drawn at each
        // evaluation in ngspice 47 (4.0 or 6.0 for `limit(5,1)`): nominal
        // `nom`, statistical.
        let value = Expr::parse("limit(5,1)").unwrap().eval(&scope).unwrap();
        assert_eq!(
            value,
            Value {
                number: 5.0,
                statistical: true
            }
        );
        let value = Expr::parse("limit(5,1,3)").unwrap().eval(&scope).unwrap();
        assert_eq!(
            value,
            Value {
                number: 3.0,
                statistical: false
            }
        );
        let err = Expr::parse("gauss(1,2)").unwrap().eval(&scope).unwrap_err();
        assert!(err.to_string().contains("1 or 3"), "{err}");
        let value = Expr::parse("1+2").unwrap().eval(&scope).unwrap();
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

    #[test]
    fn errors_carry_the_offence() {
        let scope = BTreeMap::<String, f64>::new();
        let err = Expr::parse("1+foo").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "undefined parameter `foo`");
        let err = Expr::parse("wiggle(1)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "unknown function `wiggle`");
        let err = Expr::parse("sqrt(1,2)").unwrap().eval(&scope).unwrap_err();
        assert_eq!(err.message(), "`sqrt` takes 1 argument(s), not 2");
        for bad in ["1+", "(1", "1 2", "", "2 3", "*3", "1?", "1 ? 2"] {
            assert!(Expr::parse(bad).is_err(), "{bad:?} should not parse");
        }
    }
}
