//! Parameter expressions: the language inside `{...}` and after `.param name=`.
//!
//! This is the workspace's one SPICE numeric-expression evaluator. The
//! netlist parser and expander use it for a deck's parameters, and
//! `capsaicin-modelcard` uses it for the expressions in a PDK library, so a
//! number, a function or an operator rule is settled against ngspice here
//! and nowhere else.
//!
//! The grammar follows what ngspice-47 accepts in `.param` expressions,
//! measured on 2026-12-15 and 2026-12-16 (see `docs/netlist-subset.md` for
//! the probe method): C-style operators with `^` and `**` as a
//! left-associative power operator that binds tighter than unary minus, a
//! `?:` conditional, and numbers with SPICE scale factors. Two departures
//! from C: `==` and `!=` bind at the level of the relational operators, not
//! below them, so `0 == 0 > 1` is `(0 == 0) > 1`; and nothing is
//! short-circuited. ngspice refuses an undefined parameter in the operand
//! `&&` and `||` skip and in the untaken branch of `?:`, as it does anywhere
//! else, so both operands and both branches are evaluated and one value is
//! kept.
//!
//! The builtin functions are one table, `BUILTINS`. Those ngspice's
//! `.param` evaluator defines are held to it. `atan2`, `hypot`, `inv`, `stp`,
//! `uramp` and `pwrs` are extensions: ngspice answers `Undefined parameter`
//! to each (measured in `.param` expressions, and in a behavioural source for
//! all but `uramp`, which it defines there), so there is no oracle value for
//! them. Three-argument `limit(x, lo, hi)` clamps here; in ngspice `limit` is
//! statistical whatever its argument count.
//!
//! Statistical functions (`agauss`, `aunif`, `gauss`, `unif` and the
//! two-argument `limit`) evaluate to their nominal value: the mean of a
//! Gaussian or the centre of a uniform distribution. `gauss` and `unif`
//! follow ngspice's forms: the relative one-argument `gauss(rvar)` /
//! `unif(rvar)` are centred on 1.0, and `gauss(nom, rvar, sigma)` /
//! `unif(nom, rvar)` on `nom`. (ngspice evaluates `gauss(rvar)` to exactly
//! 1.0; it is still statistical, since a Monte Carlo run draws from it.)
//! ngspice's two-argument `limit(nom, avar)` is statistical too, with
//! nominal `nom`: measured against ngspice 47 (`limit(5,1)` gave 4.0 or 6.0,
//! in the default mode and under `ngbehavior=hsa` alike), it is `nom` plus or
//! minus `avar`, with the sign drawn at each evaluation. A draw belongs to a
//! Monte Carlo run, not to a resolved parameter set. [`Expr::eval_shifted`]
//! says whether a value depends on such a draw, by evaluating the expression
//! a second time with every draw shifted by one: a mismatch term that a
//! switch multiplies by zero does not move the value, and is seen to be
//! deterministic.

use std::fmt;

use crate::error::{Error, ErrorKind, Result};
use crate::source::{FileId, SourceFile, Span};

/// Maximum nesting depth of parentheses, calls and operators.
pub const MAX_DEPTH: u32 = 256;

/// The micro sign, U+00B5: the one character outside ASCII that ngspice
/// reads as a scale factor. The Greek mu, U+03BC, is unit text like any other.
const MICRO_SIGN: char = 'µ';

/// The scale factor denoted by the letters after a number, following
/// ngspice: `meg` is 1e6 and `mil` is 1e-3, every other suffix is decided
/// by its first letter (the micro sign `µ` reads as `u`), and the remaining
/// letters (unit names such as `F` or `ohm`) are ignored.
pub fn scale_factor(suffix: &str) -> f64 {
    if suffix.starts_with(MICRO_SIGN) {
        return 1e-6;
    }
    let lower = suffix.to_ascii_lowercase();
    match lower.as_str() {
        s if s.starts_with("meg") => 1e6,
        s if s.starts_with("mil") => 1e-3,
        s => match s.chars().next() {
            Some('t') => 1e12,
            Some('g') => 1e9,
            Some('k') => 1e3,
            Some('m') => 1e-3,
            Some('u') => 1e-6,
            Some('n') => 1e-9,
            Some('p') => 1e-12,
            Some('f') => 1e-15,
            Some('a') => 1e-18,
            _ => 1.0,
        },
    }
}

/// Whether a byte may follow a number's digits as unit text: an ASCII
/// letter, or any byte of a character outside ASCII, as in ngspice, where
/// `1kΩ` is 1e3 and `1é` is 1.
fn is_unit_text(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || !byte.is_ascii()
}

/// Scans a number starting at byte `at` and returns its value and the byte
/// just past it, or `None` if no number starts there.
///
/// The grammar is `[digits][.digits][e[+-]digits][letters]`. A number with
/// no digits at all is not a number. The letters are a scale factor and any
/// unit text after it; a digit ends the number, so `1k3` is `1k` followed by
/// `3`. An overflow to infinity is returned as an infinite value; callers
/// decide whether that is an error.
pub fn scan_number(text: &str, at: usize) -> Option<(f64, usize)> {
    let bytes = text.as_bytes();
    let mut i = at;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == at || (i == at + 1 && bytes[at] == b'.') {
        return None;
    }
    let mantissa_end = i;
    let mut number_end = i;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_digit() {
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            number_end = j;
        }
    }
    let mut end = number_end;
    while end < bytes.len() && is_unit_text(bytes[end]) {
        end += 1;
    }
    let value: f64 = text[at..mantissa_end.max(number_end)].parse().ok()?;
    Some((value * scale_factor(&text[number_end..end]), end))
}

/// Parses a whole string as a number with an optional scale factor.
pub fn parse_number(text: &str) -> Option<f64> {
    let (value, end) = scan_number(text, 0)?;
    (end == text.len()).then_some(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

impl BinaryOp {
    /// The operator as it is written in a netlist.
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
            BinaryOp::Pow => "^",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
        }
    }

    /// Binding strength; a larger value binds tighter.
    pub fn precedence(self) -> u8 {
        match self {
            BinaryOp::Or => 2,
            BinaryOp::And => 3,
            // ngspice parses == and != at the level of < <= > >=, all
            // left-associative: `0 == 0 > 1` is 0 there, not 1.
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => 4,
            BinaryOp::Add | BinaryOp::Sub => 6,
            BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => 7,
            BinaryOp::Pow => 9,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Num(f64),
    Ident(String),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

/// An expression node with the span of the text it was parsed from.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

/// An error from parsing or evaluating an expression, before its span is
/// resolved to a line and column.
///
/// The [`Display`](fmt::Display) implementation is `error[kind]: message`;
/// [`ExprError::at`] adds the `path:line:column` of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprError {
    pub kind: ErrorKind,
    pub span: Span,
    pub message: String,
}

impl ExprError {
    /// The same error, with its span resolved in `file`.
    pub fn at(self, file: &SourceFile) -> Error {
        Error::new(self.kind, self.span, file, self.message)
    }
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}]: {}", self.kind, self.message)
    }
}

impl std::error::Error for ExprError {}

impl Expr {
    /// Binding strength of this node, used by the printer to decide where
    /// parentheses are needed.
    pub fn precedence(&self) -> u8 {
        match &self.kind {
            ExprKind::Ternary(..) => 1,
            ExprKind::Binary(op, _, _) => op.precedence(),
            ExprKind::Unary(..) => 8,
            ExprKind::Num(_) | ExprKind::Ident(_) | ExprKind::Call(..) => 10,
        }
    }

    /// The value of the expression with every identifier looked up in
    /// `scope`.
    ///
    /// Arithmetic follows IEEE 754, as ngspice does: `1/0` is infinity and
    /// `0/0` is not a number. The expander rejects such values when they
    /// reach an element. A statistical function takes its nominal value.
    pub fn eval(&self, scope: &dyn ParamScope, file: &SourceFile) -> Result<f64> {
        evaluate(self, scope, false)
            .map(|(value, _)| value)
            .map_err(|e| e.at(file))
    }

    /// The value of the expression, and the value it takes when every
    /// statistical draw it met is shifted by one: `None` as the second
    /// element when it met none. A parameter whose expression holds a draw
    /// counts, through [`ParamScope::lookup_shifted`].
    pub fn eval_shifted(
        &self,
        scope: &dyn ParamScope,
    ) -> std::result::Result<(f64, Option<f64>), ExprError> {
        let (value, draw) = evaluate(self, scope, false)?;
        if !draw {
            return Ok((value, None));
        }
        // Evaluate again with every draw shifted: a value that does not
        // move does not depend on a draw.
        let (shifted, _) = evaluate(self, scope, true)?;
        Ok((value, Some(shifted)))
    }
}

/// Evaluates `expr`. The second element says whether a statistical draw was
/// met, directly or through a parameter.
fn evaluate(
    expr: &Expr,
    scope: &dyn ParamScope,
    perturbed: bool,
) -> std::result::Result<(f64, bool), ExprError> {
    let mut evaluation = Evaluation {
        scope,
        perturbed,
        draw: false,
    };
    let value = evaluation.expr(expr)?;
    Ok((value, evaluation.draw))
}

struct Evaluation<'a> {
    scope: &'a dyn ParamScope,
    /// Take every statistical function as its nominal value plus one.
    perturbed: bool,
    /// A statistical draw was met.
    draw: bool,
}

impl Evaluation<'_> {
    fn error(&self, expr: &Expr, kind: ErrorKind, message: String) -> ExprError {
        ExprError {
            kind,
            span: expr.span,
            message,
        }
    }

    fn expr(&mut self, expr: &Expr) -> std::result::Result<f64, ExprError> {
        Ok(match &expr.kind {
            ExprKind::Num(v) => *v,
            ExprKind::Ident(name) => {
                let value = self.scope.lookup(name).ok_or_else(|| {
                    self.error(
                        expr,
                        ErrorKind::UndefinedParameter,
                        format!("undefined parameter '{name}'"),
                    )
                })?;
                if let Some(shifted) = self.scope.lookup_shifted(name) {
                    self.draw = true;
                    return Ok(if self.perturbed { shifted } else { value });
                }
                value
            }
            ExprKind::Unary(op, operand) => {
                let v = self.expr(operand)?;
                match op {
                    UnaryOp::Neg => -v,
                    UnaryOp::Not => f64::from(v == 0.0),
                }
            }
            ExprKind::Binary(op, left, right) => {
                let l = self.expr(left)?;
                let r = self.expr(right)?;
                match op {
                    BinaryOp::Add => l + r,
                    BinaryOp::Sub => l - r,
                    BinaryOp::Mul => l * r,
                    BinaryOp::Div => l / r,
                    BinaryOp::Rem => l % r,
                    BinaryOp::Pow => l.powf(r),
                    BinaryOp::Lt => f64::from(l < r),
                    BinaryOp::Le => f64::from(l <= r),
                    BinaryOp::Gt => f64::from(l > r),
                    BinaryOp::Ge => f64::from(l >= r),
                    BinaryOp::Eq => f64::from(l == r),
                    BinaryOp::Ne => f64::from(l != r),
                    BinaryOp::And => f64::from(l != 0.0 && r != 0.0),
                    BinaryOp::Or => f64::from(l != 0.0 || r != 0.0),
                }
            }
            ExprKind::Ternary(cond, then, otherwise) => {
                let c = self.expr(cond)?;
                let t = self.expr(then)?;
                let f = self.expr(otherwise)?;
                if c != 0.0 {
                    t
                } else {
                    f
                }
            }
            ExprKind::Call(name, args) => {
                let Some(builtin) = builtin(name, args.len()) else {
                    return Err(self.call_error(expr, name, args.len()));
                };
                let mut values = [0.0f64; 3];
                for (slot, arg) in values.iter_mut().zip(args) {
                    *slot = self.expr(arg)?;
                }
                let [x, y, z] = values;
                match builtin.2 {
                    Eval::Fixed(eval) => eval(x, y, z),
                    Eval::Draw(nominal) => {
                        self.draw = true;
                        let value = nominal(args.len(), x, y);
                        if self.perturbed {
                            value + 1.0
                        } else {
                            value
                        }
                    }
                }
            }
        })
    }

    /// The error for a call the parser would have refused: an unknown
    /// function, or a known one with an argument count it does not take.
    fn call_error(&self, expr: &Expr, name: &str, n: usize) -> ExprError {
        match function_arities(name) {
            None => self.error(
                expr,
                ErrorKind::UnknownFunction,
                format!("'{name}' is not a parameter and not a known function"),
            ),
            Some(counts) => self.error(
                expr,
                ErrorKind::UnknownFunctionArity,
                format!("{name} takes {}, {n} given", arity_list(&counts)),
            ),
        }
    }
}

/// How a builtin call evaluates.
enum Eval {
    /// From its evaluated arguments.
    Fixed(fn(f64, f64, f64) -> f64),
    /// To the nominal value of a statistical draw, from the argument count
    /// and the first two arguments.
    Draw(fn(usize, f64, f64) -> f64),
}

/// One callable form of a builtin: its name, how many arguments it takes,
/// and how it evaluates. A function that takes several argument counts has
/// one form per count.
struct Builtin(&'static str, usize, Eval);

/// ngspice-47 prints -1 for `sgn(0/0)` and `sgn(sqrt(-1))`: only an exact
/// zero gives 0, and anything that is neither positive nor zero (not-a-number
/// included) gives -1.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x == 0.0 {
        0.0
    } else {
        -1.0
    }
}

fn signed_pow(x: f64, y: f64) -> f64 {
    if x < 0.0 {
        -(-x).powf(y)
    } else {
        x.powf(y)
    }
}

/// Every callable form of every builtin, in alphabetical order so that the
/// forms of a name are found by one binary search. A function that takes
/// several argument counts has one form per count.
const BUILTINS: &[Builtin] = &[
    Builtin("abs", 1, Eval::Fixed(|x, _, _| x.abs())),
    Builtin("acos", 1, Eval::Fixed(|x, _, _| x.acos())),
    Builtin("acosh", 1, Eval::Fixed(|x, _, _| x.acosh())),
    Builtin("agauss", 3, Eval::Draw(|_, nom, _| nom)),
    Builtin("asin", 1, Eval::Fixed(|x, _, _| x.asin())),
    Builtin("asinh", 1, Eval::Fixed(|x, _, _| x.asinh())),
    Builtin("atan", 1, Eval::Fixed(|x, _, _| x.atan())),
    Builtin("atan2", 2, Eval::Fixed(|y, x, _| y.atan2(x))),
    Builtin("atanh", 1, Eval::Fixed(|x, _, _| x.atanh())),
    Builtin("aunif", 2, Eval::Draw(|_, nom, _| nom)),
    Builtin("ceil", 1, Eval::Fixed(|x, _, _| x.ceil())),
    Builtin("cos", 1, Eval::Fixed(|x, _, _| x.cos())),
    Builtin("cosh", 1, Eval::Fixed(|x, _, _| x.cosh())),
    Builtin("exp", 1, Eval::Fixed(|x, _, _| x.exp())),
    Builtin("floor", 1, Eval::Fixed(|x, _, _| x.floor())),
    Builtin("gauss", 1, Eval::Draw(|_, _, _| 1.0)),
    Builtin("gauss", 3, Eval::Draw(|_, nom, _| nom)),
    Builtin("hypot", 2, Eval::Fixed(|x, y, _| x.hypot(y))),
    Builtin("int", 1, Eval::Fixed(|x, _, _| x.trunc())),
    Builtin("inv", 1, Eval::Fixed(|x, _, _| 1.0 / x)),
    Builtin("limit", 2, Eval::Draw(|_, nom, _| nom)),
    Builtin("limit", 3, Eval::Fixed(|x, lo, hi| x.max(lo).min(hi))),
    Builtin("ln", 1, Eval::Fixed(|x, _, _| x.ln())),
    // ngspice's `log` is the natural logarithm, as `ln`.
    Builtin("log", 1, Eval::Fixed(|x, _, _| x.ln())),
    Builtin("log10", 1, Eval::Fixed(|x, _, _| x.log10())),
    Builtin("max", 2, Eval::Fixed(|x, y, _| x.max(y))),
    Builtin("min", 2, Eval::Fixed(|x, y, _| x.min(y))),
    Builtin("pow", 2, Eval::Fixed(|x, y, _| x.powf(y))),
    // ngspice's `pwr` raises the magnitude: |x|^y.
    Builtin("pwr", 2, Eval::Fixed(|x, y, _| x.abs().powf(y))),
    // `pwrs` keeps the sign of its base.
    Builtin("pwrs", 2, Eval::Fixed(|x, y, _| signed_pow(x, y))),
    Builtin("sgn", 1, Eval::Fixed(|x, _, _| sign(x))),
    Builtin("sin", 1, Eval::Fixed(|x, _, _| x.sin())),
    Builtin("sinh", 1, Eval::Fixed(|x, _, _| x.sinh())),
    Builtin("sqr", 1, Eval::Fixed(|x, _, _| x * x)),
    Builtin("sqrt", 1, Eval::Fixed(|x, _, _| x.sqrt())),
    Builtin("stp", 1, Eval::Fixed(|x, _, _| f64::from(x > 0.0))),
    Builtin("tan", 1, Eval::Fixed(|x, _, _| x.tan())),
    Builtin("tanh", 1, Eval::Fixed(|x, _, _| x.tanh())),
    Builtin(
        "ternary_fcn",
        3,
        Eval::Fixed(|c, t, f| if c != 0.0 { t } else { f }),
    ),
    Builtin("unif", 1, Eval::Draw(|_, _, _| 1.0)),
    Builtin("unif", 2, Eval::Draw(|_, nom, _| nom)),
    Builtin(
        "uramp",
        1,
        Eval::Fixed(|x, _, _| if x > 0.0 { x } else { 0.0 }),
    ),
];

/// The forms of the builtin `name`, one per argument count it takes, or
/// `None` when no builtin has that name.
fn forms(name: &str) -> Option<&'static [Builtin]> {
    let found = BUILTINS.binary_search_by(|b| b.0.cmp(name)).ok()?;
    let before = BUILTINS[..found]
        .iter()
        .rev()
        .take_while(|b| b.0 == name)
        .count();
    let after = BUILTINS[found + 1..]
        .iter()
        .take_while(|b| b.0 == name)
        .count();
    Some(&BUILTINS[found - before..=found + after])
}

/// The builtin form `name` takes with `n` arguments.
fn builtin(name: &str, n: usize) -> Option<&'static Builtin> {
    forms(name)?.iter().find(|b| b.1 == n)
}

/// The argument counts of the builtin `name`, smallest first, or `None`
/// when no builtin has that name.
pub fn function_arities(name: &str) -> Option<Vec<usize>> {
    let mut counts: Vec<usize> = forms(name)?.iter().map(|b| b.1).collect();
    counts.sort_unstable();
    Some(counts)
}

/// `1 argument`, or `2 arguments`, or `1 or 3 arguments`.
fn arity_list(counts: &[usize]) -> String {
    let plural = |count: usize| {
        if count == 1 {
            "1 argument".to_owned()
        } else {
            format!("{count} arguments")
        }
    };
    match counts {
        [one] => plural(*one),
        _ => format!(
            "{} arguments",
            counts
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" or ")
        ),
    }
}

/// Resolves an identifier to its value during evaluation.
pub trait ParamScope {
    fn lookup(&self, name: &str) -> Option<f64>;

    /// The value `name` takes when every statistical draw it depends on is
    /// shifted by one, or `None` when it depends on none. A parameter whose
    /// expression holds a statistical function reaches an expression only
    /// through `lookup`, so this is how the draw stays visible through it.
    /// It is asked only of a name `lookup` answered.
    fn lookup_shifted(&self, _name: &str) -> Option<f64> {
        None
    }
}

impl ParamScope for std::collections::HashMap<String, f64> {
    fn lookup(&self, name: &str) -> Option<f64> {
        self.get(name).copied()
    }
}

impl<T: ParamScope + ?Sized> ParamScope for &T {
    fn lookup(&self, name: &str) -> Option<f64> {
        (**self).lookup(name)
    }

    fn lookup_shifted(&self, name: &str) -> Option<f64> {
        (**self).lookup_shifted(name)
    }
}

/// A scope with no parameters at all.
pub struct NoParams;

impl ParamScope for NoParams {
    fn lookup(&self, _: &str) -> Option<f64> {
        None
    }
}

/// Parses the expression in `text`, which starts at byte `offset` of `file`.
pub fn parse(text: &str, file: &SourceFile, offset: usize) -> Result<Expr> {
    parse_at(text, file.id, offset).map_err(|e| e.at(file))
}

/// Parses the expression in `text`, which starts at byte `offset` of the
/// file numbered `file`, without resolving an error's span to a line and a
/// column: the caller that holds no source file locates it itself.
pub fn parse_at(text: &str, file: FileId, offset: usize) -> std::result::Result<Expr, ExprError> {
    let tokens = lex_expression(text, file, offset)?;
    let mut parser = ExprParser {
        tokens,
        pos: 0,
        file,
        depth: 0,
    };
    let expr = parser.ternary(offset)?;
    match parser.peek() {
        ETok::End => Ok(expr),
        tok => Err(parser.error(
            ErrorKind::TrailingTokens,
            parser.pos,
            format!("unexpected {} after expression", tok.describe()),
            offset,
        )),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ETok {
    Num(f64),
    Ident(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Question,
    Colon,
    Op(BinaryOp),
    Not,
    End,
}

impl ETok {
    fn describe(&self) -> String {
        match self {
            ETok::Num(v) => format!("number {v}"),
            ETok::Ident(n) => format!("'{n}'"),
            ETok::LParen => "'('".into(),
            ETok::RParen => "')'".into(),
            ETok::LBrace => "'{'".into(),
            ETok::RBrace => "'}'".into(),
            ETok::Comma => "','".into(),
            ETok::Question => "'?'".into(),
            ETok::Colon => "':'".into(),
            ETok::Op(op) => format!("'{}'", op.symbol()),
            ETok::Not => "'!'".into(),
            ETok::End => "end of expression".into(),
        }
    }
}

#[derive(Clone)]
struct STok {
    tok: ETok,
    start: usize,
    end: usize,
}

impl STok {
    fn span(&self, offset: usize, file: FileId) -> Span {
        Span::new(file, offset + self.start, offset + self.end)
    }
}

fn lex_expression(
    text: &str,
    file: FileId,
    offset: usize,
) -> std::result::Result<Vec<STok>, ExprError> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let n = text.len();
    while i < n {
        let rest = &text[i..];
        let c = rest.chars().next().unwrap_or('\0');
        if c.is_whitespace() {
            i += c.len_utf8();
            continue;
        }
        let start = i;
        let at = |end: usize| Span::new(file, offset + start, offset + end);
        let tok = if c.is_ascii_digit() || c == '.' {
            match scan_number(text, i) {
                // An overflowing literal is infinity, as in ngspice
                // (`1/1e400` is 0); an infinite value reaching an element is
                // still `non_finite_value`.
                Some((v, end)) => {
                    i = end;
                    ETok::Num(v)
                }
                None => {
                    return Err(ExprError {
                        kind: ErrorKind::MalformedNumber,
                        span: at(start + 1),
                        message: "digit or '.' that does not start a number".to_string(),
                    });
                }
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let mut end = i + 1;
            while end < n {
                let ch = text[end..].chars().next().unwrap_or('\0');
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    end += 1;
                } else {
                    break;
                }
            }
            i = end;
            ETok::Ident(text[start..end].to_ascii_lowercase())
        } else {
            i += 1;
            let mut two = |op: BinaryOp| {
                i += 1;
                ETok::Op(op)
            };
            match c {
                '*' if rest.starts_with("**") => two(BinaryOp::Pow),
                '^' => ETok::Op(BinaryOp::Pow),
                '<' if rest.starts_with("<=") => two(BinaryOp::Le),
                '>' if rest.starts_with(">=") => two(BinaryOp::Ge),
                '=' if rest.starts_with("==") => two(BinaryOp::Eq),
                '!' if rest.starts_with("!=") => two(BinaryOp::Ne),
                '&' if rest.starts_with("&&") => two(BinaryOp::And),
                '|' if rest.starts_with("||") => two(BinaryOp::Or),
                '+' => ETok::Op(BinaryOp::Add),
                '-' => ETok::Op(BinaryOp::Sub),
                '*' => ETok::Op(BinaryOp::Mul),
                '/' => ETok::Op(BinaryOp::Div),
                '%' => ETok::Op(BinaryOp::Rem),
                '<' => ETok::Op(BinaryOp::Lt),
                '>' => ETok::Op(BinaryOp::Gt),
                '!' => ETok::Not,
                '(' => ETok::LParen,
                ')' => ETok::RParen,
                '{' => ETok::LBrace,
                '}' => ETok::RBrace,
                ',' => ETok::Comma,
                '?' => ETok::Question,
                ':' => ETok::Colon,
                _ => {
                    return Err(ExprError {
                        kind: ErrorKind::UnexpectedChar,
                        span: at(start + c.len_utf8()),
                        message: format!(
                            "character '{}' is not part of an expression",
                            c.escape_default()
                        ),
                    });
                }
            }
        };
        tokens.push(STok { tok, start, end: i });
    }
    tokens.push(STok {
        tok: ETok::End,
        start: n,
        end: n,
    });
    Ok(tokens)
}

struct ExprParser {
    tokens: Vec<STok>,
    pos: usize,
    file: FileId,
    depth: u32,
}

impl ExprParser {
    fn peek(&self) -> &ETok {
        &self.tokens[self.pos].tok
    }

    fn eat(&mut self, tok: &ETok) -> bool {
        if self.peek() == tok {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn error(&self, kind: ErrorKind, at: usize, message: String, offset: usize) -> ExprError {
        let tok = &self.tokens[at.min(self.tokens.len() - 1)];
        ExprError {
            kind,
            span: tok.span(offset, self.file),
            message,
        }
    }

    fn unexpected(&self, what: &str, offset: usize) -> ExprError {
        self.error(
            ErrorKind::UnexpectedToken,
            self.pos,
            format!("expected {what}, found {}", self.peek().describe()),
            offset,
        )
    }

    fn ternary(&mut self, offset: usize) -> std::result::Result<Expr, ExprError> {
        self.enter(offset)?;
        let result = self.ternary_inner(offset);
        self.depth -= 1;
        result
    }

    fn ternary_inner(&mut self, offset: usize) -> std::result::Result<Expr, ExprError> {
        let cond = self.binary(2, offset)?;
        if self.eat(&ETok::Question) {
            let then = self.ternary(offset)?;
            if !self.eat(&ETok::Colon) {
                return Err(self.unexpected("':' in '?:'", offset));
            }
            let otherwise = self.ternary(offset)?;
            return Ok(Expr {
                span: cond.span.to(otherwise.span),
                kind: ExprKind::Ternary(Box::new(cond), Box::new(then), Box::new(otherwise)),
            });
        }
        Ok(cond)
    }

    /// Parses binary operators with precedence at least `min_prec`.
    fn binary(&mut self, min_prec: u8, offset: usize) -> std::result::Result<Expr, ExprError> {
        let mut left = self.unary(offset)?;
        // Each operator folded into `left` nests the tree one level deeper
        // even though this loop is flat, so it counts against `MAX_DEPTH`.
        let mut entered = 0;
        while let ETok::Op(op) = self.peek() {
            let op = *op;
            if op.precedence() < min_prec {
                break;
            }
            self.enter(offset)?;
            entered += 1;
            self.pos += 1;
            let right = self.binary(op.precedence() + 1, offset)?;
            left = Expr {
                span: left.span.to(right.span),
                kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
            };
        }
        self.depth -= entered;
        Ok(left)
    }

    fn unary(&mut self, offset: usize) -> std::result::Result<Expr, ExprError> {
        let op_tok = self.tokens[self.pos].clone();
        let unary_op = match op_tok.tok {
            ETok::Op(BinaryOp::Sub) => Some(UnaryOp::Neg),
            ETok::Op(BinaryOp::Add) => None,
            ETok::Not => Some(UnaryOp::Not),
            _ => return self.power(offset),
        };
        self.enter(offset)?;
        self.pos += 1;
        let operand = self.unary(offset)?;
        self.depth -= 1;
        Ok(match unary_op {
            Some(op) => Expr {
                span: op_tok.span(offset, self.file).to(operand.span),
                kind: ExprKind::Unary(op, Box::new(operand)),
            },
            None => operand,
        })
    }

    /// `primary ('^' unary-prefix primary)*`, left-associative.
    fn power(&mut self, offset: usize) -> std::result::Result<Expr, ExprError> {
        let mut base = self.primary(offset)?;
        let mut entered = 0;
        while self.eat(&ETok::Op(BinaryOp::Pow)) {
            self.enter(offset)?;
            entered += 1;
            let prefix = match self.peek() {
                ETok::Op(BinaryOp::Sub) => Some(UnaryOp::Neg),
                ETok::Not => Some(UnaryOp::Not),
                _ => None,
            };
            if prefix.is_some() || matches!(self.peek(), ETok::Op(BinaryOp::Add)) {
                self.pos += 1;
            }
            // ngspice-47 reads a run of minus signs after `^` as one negation:
            // `2^- -1`, `2^--1` and `2^- - -1` are all 0.5.
            // Only before a number: ngspice answers `2^--(2)` inconsistently
            // (3 V in `2^--(2)+1`, "wrongly determined negation" alone), so
            // a run before anything else is refused rather than guessed.
            if prefix == Some(UnaryOp::Neg) {
                let mut extra = 0;
                while self.eat(&ETok::Op(BinaryOp::Sub)) {
                    extra += 1;
                }
                if extra > 0 && !matches!(self.peek(), ETok::Num(_)) {
                    return Err(
                        self.unexpected("a number after repeated '-' following '^'", offset)
                    );
                }
            }
            let exponent = self.primary(offset)?;
            let exponent = match prefix {
                Some(op) => Expr {
                    span: exponent.span,
                    kind: ExprKind::Unary(op, Box::new(exponent)),
                },
                None => exponent,
            };
            let end = exponent.span;
            base = Expr {
                span: base.span.to(end),
                kind: ExprKind::Binary(BinaryOp::Pow, Box::new(base), Box::new(exponent)),
            };
        }
        self.depth -= entered;
        Ok(base)
    }

    fn primary(&mut self, offset: usize) -> std::result::Result<Expr, ExprError> {
        self.enter(offset)?;
        let at = self.pos;
        let tok = self.tokens[at].clone();
        let span = tok.span(offset, self.file);
        let expr = match tok.tok {
            ETok::Num(v) => {
                self.pos += 1;
                Expr {
                    span: tok.span(offset, self.file),
                    kind: ExprKind::Num(v),
                }
            }
            ETok::Ident(name) => {
                self.pos += 1;
                if self.eat(&ETok::LParen) {
                    let mut args = Vec::new();
                    if !self.eat(&ETok::RParen) {
                        loop {
                            args.push(self.ternary(offset)?);
                            if !self.eat(&ETok::Comma) {
                                break;
                            }
                        }
                        if !self.eat(&ETok::RParen) {
                            return Err(self.unexpected("')' to close the argument list", offset));
                        }
                    }
                    if forms(&name).is_none() {
                        return Err(self.error(
                            ErrorKind::UnknownFunction,
                            at,
                            format!("'{name}' is not a parameter and not a known function"),
                            offset,
                        ));
                    }
                    if builtin(&name, args.len()).is_none() {
                        let counts = function_arities(&name).expect("a builtin, checked above");
                        return Err(self.error(
                            ErrorKind::UnknownFunctionArity,
                            at,
                            format!("{name} takes {}, {} given", arity_list(&counts), args.len()),
                            offset,
                        ));
                    }
                    Expr {
                        span: span.to(self.tokens[self.pos - 1].span(offset, self.file)),
                        kind: ExprKind::Call(name, args),
                    }
                } else {
                    Expr {
                        span,
                        kind: ExprKind::Ident(name),
                    }
                }
            }
            ETok::LParen => {
                self.pos += 1;
                let inner = self.ternary(offset)?;
                if !self.eat(&ETok::RParen) {
                    return Err(self.unexpected("')'", offset));
                }
                Expr {
                    span: tok
                        .span(offset, self.file)
                        .to(self.tokens[self.pos - 1].span(offset, self.file)),
                    kind: inner.kind,
                }
            }
            ETok::LBrace => {
                self.pos += 1;
                let inner = self.ternary(offset)?;
                if !self.eat(&ETok::RBrace) {
                    return Err(self.unexpected("'}'", offset));
                }
                Expr {
                    span: tok
                        .span(offset, self.file)
                        .to(self.tokens[self.pos - 1].span(offset, self.file)),
                    kind: inner.kind,
                }
            }
            _ => return Err(self.unexpected("a number, parameter or '('", offset)),
        };
        self.depth -= 1;
        Ok(expr)
    }

    fn enter(&mut self, offset: usize) -> std::result::Result<(), ExprError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            let tok = &self.tokens[self.pos];
            return Err(ExprError {
                kind: ErrorKind::ExpressionTooDeep,
                span: tok.span(offset, self.file),
                message: format!("expression nested deeper than {MAX_DEPTH} levels"),
            });
        }
        Ok(())
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_expr(self, f, 0)
    }
}

/// Writes `expr`, parenthesizing it when its binding strength is below
/// `min_prec`.
fn write_expr(expr: &Expr, f: &mut fmt::Formatter<'_>, min_prec: u8) -> fmt::Result {
    let parens = expr.precedence() < min_prec;
    if parens {
        f.write_str("(")?;
    }
    match &expr.kind {
        ExprKind::Num(v) => {
            if v.is_nan() {
                f.write_str("0/0")?;
            } else if v.is_infinite() {
                // A literal that overflows reads back as infinity.
                f.write_str(if *v < 0.0 { "-1e400" } else { "1e400" })?;
            } else if *v < 0.0 {
                f.write_str("-")?;
                write!(f, "{}", v.abs())?;
            } else {
                write!(f, "{v:?}")?;
            }
        }
        ExprKind::Ident(name) => f.write_str(name)?,
        ExprKind::Unary(op, operand) => {
            f.write_str(match op {
                UnaryOp::Neg => "-",
                UnaryOp::Not => "!",
            })?;
            write_expr(operand, f, 8)?;
        }
        ExprKind::Binary(op, left, right) => {
            write_expr(left, f, op.precedence())?;
            write!(f, " {} ", op.symbol())?;
            write_expr(right, f, op.precedence() + 1)?;
        }
        ExprKind::Ternary(cond, then, otherwise) => {
            write_expr(cond, f, 2)?;
            f.write_str(" ? ")?;
            write_expr(then, f, 1)?;
            f.write_str(" : ")?;
            write_expr(otherwise, f, 1)?;
        }
        ExprKind::Call(name, args) => {
            f.write_str(name)?;
            f.write_str("(")?;
            for (i, arg) in args.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write_expr(arg, f, 1)?;
            }
            f.write_str(")")?;
        }
    }
    if parens {
        f.write_str(")")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn eval(text: &str) -> f64 {
        let file = SourceFile::new(0, "<expr>", text.to_string());
        let expr = parse(text, &file, 0).unwrap();
        expr.eval(&NoParams, &file).unwrap()
    }

    fn eval_with(text: &str, params: &[(&str, f64)]) -> f64 {
        let file = SourceFile::new(0, "<expr>", text.to_string());
        let expr = parse(text, &file, 0).unwrap();
        let scope: HashMap<_, _> = params.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        expr.eval(&scope, &file).unwrap()
    }

    fn eval_error(text: &str) -> Error {
        let file = SourceFile::new(0, "<expr>", text.to_string());
        let expr = parse(text, &file, 0).unwrap();
        expr.eval(&NoParams, &file).unwrap_err()
    }

    fn parse_error(text: &str) -> Error {
        let file = SourceFile::new(0, "<expr>", text.to_string());
        parse(text, &file, 0).unwrap_err()
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
    }

    #[test]
    fn scale_factors_match_ngspice() {
        for (text, value) in [
            ("1meg", 1e6),
            ("100meg", 1e8),
            ("1m", 1e-3),
            ("1mil", 1e-3),
            ("10pf", 1e-11),
            ("1kohm", 1e3),
            ("1g", 1e9),
            ("1t", 1e12),
            ("1u", 1e-6),
            ("1n", 1e-9),
            ("1p", 1e-12),
            ("1f", 1e-15),
            ("1a", 1e-18),
            ("2.5v", 2.5),
            ("1e3k", 1e6),
            ("1e-3", 1e-3),
            (".5", 0.5),
            ("1e3", 1e3),
            ("100k", 1e5),
            ("5.", 5.0),
            ("1e+3", 1e3),
            (".5e1", 5.0),
        ] {
            assert_eq!(parse_number(text), Some(value), "{text}");
        }
        for bad in ["1k3", "3n3", "", ".", "1..2", "1 2", "-", "1k-2", "1.2.3"] {
            assert_eq!(parse_number(bad), None, "{bad}");
        }
    }

    /// The micro sign is a scale factor and every other character outside
    /// ASCII is unit text, as in ngspice-47: `1µ` and `1µm` are 1e-6,
    /// `1kΩ` is 1e3 and `1μ`, the Greek mu, leaves 1.
    #[test]
    fn characters_outside_ascii_after_a_number_follow_ngspice() {
        for (text, value) in [
            ("1µ", 1e-6),
            ("1µm", 1e-6),
            ("1µa", 1e-6),
            ("10µf", 10.0 * 1e-6),
            ("1e3µ", 1e-3),
            ("1kΩ", 1e3),
            ("1Ω", 1.0),
            ("1µk", 1e-6),
            ("1é", 1.0),
            ("1μ", 1.0),
            ("1π", 1.0),
        ] {
            let got = parse_number(text).unwrap_or_else(|| panic!("{text} is not a number"));
            assert!(close(got, value), "{text}: {got} vs {value}");
        }
        // A digit after the letters ends the number, in ngspice an error.
        for bad in ["1µ3", "1é2", "1k3"] {
            assert_eq!(parse_number(bad), None, "{bad}");
            assert_eq!(parse_error(bad).kind, ErrorKind::TrailingTokens, "{bad}");
        }
        // Alone, the micro sign is no identifier.
        assert_eq!(parse_error("µ").kind, ErrorKind::UnexpectedChar);
    }

    #[test]
    fn precedence_and_associativity_match_ngspice() {
        let cases = [
            ("-2^2", -4.0),
            ("- 3 ^ 2", -9.0),
            ("2^3^2", 64.0),
            ("2^2^3", 64.0),
            ("2^-2^2", 0.0625),
            // ngspice-47 reads a run of minus signs after `^` as one negation.
            ("2^- -1", 0.5),
            ("2^--1", 0.5),
            ("2^- - -1", 0.5),
            ("4^-2", 0.0625),
            ("(-2)^2", 4.0),
            ("-2**2", -4.0),
            ("2**3", 8.0),
            ("2*-3", -6.0),
            ("3 - -2", 5.0),
            ("10/4", 2.5),
            ("1+2*3^2-1", 18.0),
            ("7/2*2", 7.0),
            ("5 - 3 - 1", 1.0),
            ("2*3%4", 2.0),
            ("10%3%2", 1.0),
            ("-5%3", -2.0),
            ("5%-3", 2.0),
            ("1 < 2 == 1", 1.0),
            ("2 > 1 != 1", 0.0),
            ("1 < 2 < 3", 1.0),
            ("1 < 2 == 3 > 2", 0.0),
            ("(1 < 2) == (3 > 2)", 1.0),
            ("0 == 0 > 1", 0.0),
            ("2 == 2 < 3", 1.0),
            ("3 != 1 > 0", 1.0),
            ("1 && 2 < 3", 1.0),
            ("1 || 0 == 0", 1.0),
            ("(2<3) && (4>3)", 1.0),
            ("0 || 0", 0.0),
            ("1 || 0 && 0", 1.0),
            ("(1 || 0) && 0", 0.0),
            ("!0", 1.0),
            ("!5", 0.0),
            ("2 <= 2", 1.0),
            ("2 >= 3", 0.0),
            ("3 == 3.0", 1.0),
            ("3 != 3", 0.0),
        ];
        for (text, value) in cases {
            assert_eq!(eval(text), value, "{text}");
        }
    }

    /// `?:` follows C on its condition: any non-zero value is true. It
    /// short-circuits nothing, because ngspice-47 refuses an undefined
    /// parameter in the untaken branch (`1 ? 2 : nosuch`), as it does after
    /// `&&` and `||`: both branches are evaluated and one value is kept.
    /// ngspice also differs on an unparenthesized `?:` inside the taken
    /// branch (`1 ? 0 ? 1 : 2 : 3` is 2 here, 1 there, while
    /// `1 ? (0 ? 1 : 2) : 3` is 2 in both); see docs/netlist-subset.md.
    #[test]
    fn ternary_is_true_for_nonzero_and_hides_no_undefined_parameter() {
        assert_eq!(eval("0.3 ? 10 : 20"), 10.0);
        assert_eq!(eval("0 ? 10 : 20"), 20.0);
        assert_eq!(eval("0.0 ? 10 : 20"), 20.0);
        assert_eq!(eval("-1 ? 10 : 20"), 10.0);
        assert_eq!(eval("1 ? 0 ? 1 : 2 : 3"), 2.0);
        assert_eq!(eval("1 ? (0 ? 1 : 2) : 3"), 2.0);
        assert_eq!(eval("0 ? 1 : 0 ? 2 : 3"), 3.0);
        assert_eq!(eval("0 ? 2 : 3 ? 4 : 5"), 4.0);
        assert_eq!(eval("1 ? 10 : 1/0"), 10.0);
        assert_eq!(eval("0 ? 1/0 : 10"), 10.0);
        for text in [
            "1 ? 10 : nosuchparam",
            "0 ? nosuchparam : 10",
            "0 && nosuchparam",
            "1 || nosuchparam",
        ] {
            let err = eval_error(text);
            assert_eq!(err.kind, ErrorKind::UndefinedParameter, "{text}");
            assert_eq!(err.message, "undefined parameter 'nosuchparam'", "{text}");
        }
    }

    /// The values ngspice-47 prints for its `.param` functions, and the
    /// extensions and statistical functions beside them: `atan2`, `hypot`,
    /// `inv`, `stp`, `uramp` and `pwrs` have no oracle value, and a
    /// statistical function evaluates to its nominal value.
    #[test]
    fn functions_match_ngspice() {
        let cases = [
            ("log(10)", 10f64.ln()),
            ("ln(2.718281828459045)", 1.0),
            ("log10(100)", 2.0),
            ("int(-2.7)", -2.0),
            ("int(-0.5)", 0.0),
            ("floor(-2.5)", -3.0),
            ("floor(-0.5)", -1.0),
            ("ceil(-2.5)", -2.0),
            ("ceil(-0.5)", 0.0),
            ("min(3, -2)", -2.0),
            ("max(3,-2)", 3.0),
            ("pwr(-2, 3)", 8.0),
            ("pwr(-2, 0.5)", 2f64.sqrt()),
            ("pow(2,10)", 1024.0),
            ("pow(2,0.5)", 2f64.sqrt()),
            ("sgn(-3)", -1.0),
            ("sgn(0)", 0.0),
            ("sgn(-0)", 0.0),
            ("sqr(-3)", 9.0),
            ("sqrt(16)", 4.0),
            ("exp(0)", 1.0),
            ("exp(1)", std::f64::consts::E),
            ("abs(-2.5)", 2.5),
            ("abs(-1e-30)", 1e-30),
            ("cos(0)", 1.0),
            ("sin(0)", 0.0),
            ("tan(0)", 0.0),
            ("sinh(0)", 0.0),
            ("cosh(0)", 1.0),
            ("tanh(0)", 0.0),
            ("asin(1)", std::f64::consts::FRAC_PI_2),
            ("acos(1)", 0.0),
            ("atan(1)", std::f64::consts::FRAC_PI_4),
            ("asinh(0)", 0.0),
            ("acosh(1)", 0.0),
            ("atanh(0)", 0.0),
            ("limit(5, 0, 3)", 3.0),
            ("limit(-5, 0, 3)", 0.0),
            ("limit(1, 0, 3)", 1.0),
            ("ternary_fcn(1,2,3)", 2.0),
            ("ternary_fcn(0,2,3)", 3.0),
            ("atan2(1,1)", std::f64::consts::FRAC_PI_4),
            ("atan2(1,2)", 0.5f64.atan()),
            ("atan2(-1,2)", -(0.5f64.atan())),
            ("hypot(3,4)", 5.0),
            ("inv(4)", 0.25),
            ("pwrs(-2,3)", -8.0),
            ("pwrs(2,3)", 8.0),
            ("pwrs(-2,0.5)", -2f64.sqrt()),
            ("stp(-1)", 0.0),
            ("stp(0)", 0.0),
            ("stp(1)", 1.0),
            ("uramp(-1)", 0.0),
            ("uramp(2)", 2.0),
            ("agauss(2,0.1,1)", 2.0),
            ("aunif(2,0.1)", 2.0),
            ("gauss(0.1)", 1.0),
            ("gauss(2,0.1,3)", 2.0),
            ("unif(0.1)", 1.0),
            ("unif(2,0.1)", 2.0),
            ("limit(5,1)", 5.0),
        ];
        for (text, value) in cases {
            let got = eval(text);
            assert!(close(got, value), "{text}: {got} vs {value}");
        }
    }

    /// ngspice-47 prints -1 for `sgn` of a not-a-number, not 0.
    #[test]
    fn sgn_of_not_a_number_is_minus_one() {
        assert_eq!(eval("sgn(0/0)"), -1.0);
        assert_eq!(eval("sgn(sqrt(-1))"), -1.0);
    }

    /// Every argument count a builtin takes, and no other.
    #[test]
    fn function_arities_are_checked_when_parsing() {
        assert_eq!(function_arities("sqrt").as_deref(), Some(&[1][..]));
        assert_eq!(function_arities("gauss").as_deref(), Some(&[1, 3][..]));
        assert_eq!(function_arities("limit").as_deref(), Some(&[2, 3][..]));
        assert_eq!(function_arities("nosuch"), None);
        assert_eq!(eval("gauss(2,0.1,3)"), 2.0);
        assert_eq!(eval("limit(5,1)"), 5.0);
        for (text, kind, message) in [
            (
                "gauss(1,2)",
                ErrorKind::UnknownFunctionArity,
                "gauss takes 1 or 3 arguments, 2 given",
            ),
            (
                "max(1,2,3)",
                ErrorKind::UnknownFunctionArity,
                "max takes 2 arguments, 3 given",
            ),
            (
                "sqrt(1,2)",
                ErrorKind::UnknownFunctionArity,
                "sqrt takes 1 argument, 2 given",
            ),
            (
                "nosuch(1)",
                ErrorKind::UnknownFunction,
                "'nosuch' is not a parameter and not a known function",
            ),
        ] {
            let err = parse_error(text);
            assert_eq!(err.kind, kind, "{text}");
            assert_eq!(err.message, message, "{text}");
        }
        // A call the parser refuses can still be evaluated when built by
        // hand, and fails the same way.
        let file = SourceFile::new(0, "e.sp", String::new());
        let span = Span::new(0, 0, 0);
        let call = |name: &str| Expr {
            span,
            kind: ExprKind::Call(name.to_string(), vec![]),
        };
        assert_eq!(
            call("nosuch").eval(&NoParams, &file).unwrap_err().kind,
            ErrorKind::UnknownFunction
        );
        assert_eq!(
            call("sqrt").eval(&NoParams, &file).unwrap_err().kind,
            ErrorKind::UnknownFunctionArity
        );
    }

    /// Every builtin form is found by its name and argument count, through
    /// the one binary search the sorted table allows.
    #[test]
    fn the_builtin_table_is_sorted_and_every_form_is_found() {
        assert!(BUILTINS.iter().map(|b| (b.0, b.1)).is_sorted());
        for b in BUILTINS {
            let found = builtin(b.0, b.1).expect("every form is found");
            assert_eq!((found.0, found.1), (b.0, b.1));
        }
        assert!(builtin("atan2", 1).is_none());
        assert_eq!(function_arities("atan2").as_deref(), Some(&[2][..]));
        assert_eq!(function_arities("limit").as_deref(), Some(&[2, 3][..]));
    }

    /// A scope of parameters, some depending on a draw: `shifted` holds the
    /// value each takes when its draw is moved by one.
    #[derive(Default)]
    struct DrawScope {
        values: HashMap<String, f64>,
        shifted: HashMap<String, f64>,
    }

    impl ParamScope for DrawScope {
        fn lookup(&self, name: &str) -> Option<f64> {
            self.values.get(name).copied()
        }

        fn lookup_shifted(&self, name: &str) -> Option<f64> {
            self.shifted.get(name).copied()
        }
    }

    /// A draw is reported through the change it makes when shifted: by a
    /// statistical function, or by a parameter that depends on one. A draw
    /// the value does not depend on, as a mismatch term under a zero switch,
    /// leaves the value where it was.
    #[test]
    fn a_value_that_depends_on_a_draw_is_found_by_shifting_it() {
        let file = SourceFile::new(0, "e.sp", String::new());
        let scope = DrawScope {
            values: HashMap::from([("mis".to_owned(), 2.0), ("switch".to_owned(), 1.0)]),
            shifted: HashMap::from([("mis".to_owned(), 3.0)]),
        };
        let shifted = |text: &str| parse(text, &file, 0).unwrap().eval_shifted(&scope).unwrap();
        assert_eq!(shifted("1+2"), (3.0, None));
        assert_eq!(shifted("switch"), (1.0, None));
        assert_eq!(shifted("agauss(2,0.1,1)"), (2.0, Some(3.0)));
        assert_eq!(shifted("limit(5,1)"), (5.0, Some(6.0)));
        assert_eq!(shifted("limit(5,1,9)"), (5.0, None));
        assert_eq!(shifted("10+mis"), (12.0, Some(13.0)));
        assert_eq!(shifted("switch*0*mis"), (0.0, Some(0.0)));
        assert_eq!(shifted("0 ? mis : 7"), (7.0, Some(7.0)));
        assert_eq!(shifted("(0 && 0) ? mis : 7"), (7.0, Some(7.0)));
        // Through `&T` the shifted lookup is still seen.
        assert_eq!(
            parse("mis", &file, 0)
                .unwrap()
                .eval_shifted(&&scope)
                .unwrap(),
            (2.0, Some(3.0))
        );
        // `eval` itself takes the nominal value.
        assert_eq!(
            parse("mis", &file, 0).unwrap().eval(&scope, &file).unwrap(),
            2.0
        );
        assert_eq!(
            parse("limit(5,1)", &file, 0)
                .unwrap()
                .eval(&scope, &file)
                .unwrap(),
            5.0
        );
    }

    #[test]
    fn ieee_arithmetic_like_ngspice() {
        assert!(eval("1/0").is_infinite());
        assert!(eval("0/0").is_nan());
        assert_eq!(eval("1e30*10"), 1e31);
    }

    #[test]
    fn identifiers_resolve_through_a_scope_case_insensitively() {
        assert_eq!(eval_with("alpha*ALPHA", &[("alpha", 2.0)]), 4.0);
        assert_eq!(eval_with("q2 + 1", &[("q2", 5.0)]), 6.0);
    }

    #[test]
    fn errors_report_position_and_kind() {
        let file = SourceFile::new(0, "e.sp", "x = {1 + }".to_string());
        let err = parse("1 + ", &file, 4).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedToken);
        assert_eq!(err.to_string(), "e.sp:1:9: error[unexpected_token]: expected a number, parameter or '(', found end of expression");

        let file = SourceFile::new(0, "e.sp", "{nosuch(1)}".to_string());
        assert_eq!(
            parse("nosuch(1)", &file, 1).unwrap_err().kind,
            ErrorKind::UnknownFunction
        );
        let file = SourceFile::new(0, "e.sp", "{max(1,2,3)}".to_string());
        assert_eq!(
            parse("max(1,2,3)", &file, 1).unwrap_err().kind,
            ErrorKind::UnknownFunctionArity
        );
        assert_eq!(eval("1/1e400"), 0.0);
        let file = SourceFile::new(0, "e.sp", "{2^--(2)}".to_string());
        assert!(parse("2^--(2)", &file, 1).is_err());
        let file = SourceFile::new(0, "e.sp", "{1k3}".to_string());
        assert_eq!(
            parse("1k3", &file, 1).unwrap_err().kind,
            ErrorKind::TrailingTokens
        );
        let file = SourceFile::new(0, "e.sp", "{2 @ 3}".to_string());
        assert_eq!(
            parse("2 @ 3", &file, 1).unwrap_err().kind,
            ErrorKind::UnexpectedChar
        );

        let file = SourceFile::new(0, "e.sp", "{a}".to_string());
        let expr = parse("a", &file, 1).unwrap();
        let err = expr.eval(&NoParams, &file).unwrap_err();
        assert_eq!(
            err.to_string(),
            "e.sp:1:2: error[undefined_parameter]: undefined parameter 'a'"
        );
    }

    /// A caller that holds no source file still gets the error's kind, its
    /// span from the offset it gave, and the message.
    #[test]
    fn an_expression_parses_without_a_source_file() {
        let expr = parse_at("1mil + 2", 0, 40).unwrap();
        assert_eq!(expr.span, Span::new(0, 40, 48));
        assert_eq!(expr.eval_shifted(&NoParams).unwrap(), (1e-3 + 2.0, None));

        let err = parse_at("1 +", 3, 40).unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedToken);
        assert_eq!(err.span, Span::new(3, 43, 43));
        assert_eq!(
            err.to_string(),
            "error[unexpected_token]: expected a number, parameter or '(', found end of expression"
        );
        let file = SourceFile::new(3, "l.sp", "x".repeat(43));
        assert_eq!(
            err.at(&file).to_string(),
            "l.sp:1:44: error[unexpected_token]: expected a number, parameter or '(', found end of expression"
        );

        let err = parse_at("nosuch", 0, 0)
            .unwrap()
            .eval_shifted(&NoParams)
            .unwrap_err();
        assert_eq!(err.kind, ErrorKind::UndefinedParameter);
        assert_eq!(err.span, Span::new(0, 0, 6));
        assert_eq!(err.message, "undefined parameter 'nosuch'");
    }

    #[test]
    fn deeply_nested_input_is_rejected_not_crashed() {
        let file = SourceFile::new(0, "e.sp", String::new());
        let deep = format!("{}1{}", "(".repeat(10_000), ")".repeat(10_000));
        let err = parse(&deep, &file, 0).unwrap_err();
        assert_eq!(err.kind, ErrorKind::ExpressionTooDeep);
        let ok = "(".repeat(100).to_string() + "1" + &")".repeat(100);
        assert!(parse(&ok, &file, 0).is_ok());
    }

    #[test]
    fn display_round_trips_through_the_parser() {
        let file = SourceFile::new(0, "e.sp", String::new());
        for text in [
            "1",
            "-2^2",
            "2^3^2",
            "4^-2",
            "a ? b : c",
            "a ? b : c ? d : e",
            "(a || b) && c",
            "a + b * c",
            "(a + b) * c",
            "a - (b - c)",
            "-(a + b)",
            "!a && b",
            "max(a, limit(b, 0, 1))",
            "limit(a, b)",
            "hypot(a, b)",
            "10k + 2.5m",
            "1 < 2 == 1",
            "{a + b} * c",
        ] {
            let expr = parse(text, &file, 0).unwrap();
            let printed = expr.to_string();
            let reparsed = parse(&printed, &file, 0).unwrap();
            assert_eq!(reparsed.to_string(), printed, "{text} -> {printed}");
            assert_eq!(reparsed.eval(&NoParams, &file), expr.eval(&NoParams, &file));
        }
    }
}
