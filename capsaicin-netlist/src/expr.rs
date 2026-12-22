//! Parameter expressions: the language inside `{...}` and after `.param name=`.
//!
//! The grammar follows what ngspice-47 accepts in `.param` expressions,
//! measured on 2026-12-15 and 2026-12-16 (see `docs/netlist-subset.md` for
//! the probe method): C-style operators with `^` and `**` as a
//! left-associative power operator that binds tighter than unary minus and
//! raises the magnitude of its base, a lazy `?:`, and the function set
//! `abs acos acosh asin asinh atan atanh ceil cos cosh exp floor int limit
//! ln log log10 max min pow pwr sgn sin sinh sqr sqrt tan tanh`. Numbers
//! carry SPICE scale factors. Two departures from C: `==` and `!=` bind at
//! the level of the relational operators, not below them, so `0 == 0 > 1`
//! is `(0 == 0) > 1`; and a `-` after an operator negates the next number
//! rather than the operand after it, so `2^-(3)+1` is `2^3 + (-1)`.

use std::fmt;

use crate::error::{Error, ErrorKind, Result};
use crate::source::{SourceFile, Span};

/// Maximum nesting depth of parentheses, calls and operators.
pub const MAX_DEPTH: u32 = 256;

/// The scale factor denoted by the letters after a number, following
/// ngspice: `meg` is 1e6, every other suffix is decided by its first letter
/// and the remaining letters (unit names such as `F` or `ohm`) are ignored.
pub fn scale_factor(suffix: &str) -> f64 {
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

/// Scans a number starting at byte `at` and returns its value and the byte
/// just past it, or `None` if no number starts there.
///
/// The grammar is `[digits][.digits][e[+-]digits][letters]`. A number with
/// no digits at all is not a number. An overflow to infinity is returned as
/// an infinite value; callers decide whether that is an error.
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
    while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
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

impl UnaryOp {
    fn symbol(self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
        }
    }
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

impl Expr {
    /// Magnitude of a literal that can take a minus directly after an operator.
    fn negated_literal(&self) -> Option<f64> {
        let ExprKind::Unary(UnaryOp::Neg, operand) = &self.kind else {
            return None;
        };
        match operand.kind {
            ExprKind::Num(v) if v.is_finite() && v.is_sign_positive() => Some(v),
            _ => None,
        }
    }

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
    /// `0/0` is not a number. `^` raises the magnitude of its base, as
    /// ngspice does: `(-4)^0.5` is 2. The expander rejects non-finite values
    /// when they reach an element. Only the taken branch of a `?:` is
    /// evaluated.
    pub fn eval(&self, scope: &dyn ParamScope, file: &SourceFile) -> Result<f64> {
        let err = |msg: String| Error::new(ErrorKind::UndefinedParameter, self.span, file, msg);
        Ok(match &self.kind {
            ExprKind::Num(v) => *v,
            ExprKind::Ident(name) => scope
                .lookup(name)
                .ok_or_else(|| err(format!("undefined parameter '{name}'")))?,
            ExprKind::Unary(op, operand) => {
                let v = operand.eval(scope, file)?;
                match op {
                    UnaryOp::Neg => -v,
                    UnaryOp::Not => f64::from(v == 0.0),
                }
            }
            ExprKind::Binary(op, left, right) => {
                let l = left.eval(scope, file)?;
                let r = right.eval(scope, file)?;
                match op {
                    BinaryOp::Add => l + r,
                    BinaryOp::Sub => l - r,
                    BinaryOp::Mul => l * r,
                    BinaryOp::Div => l / r,
                    BinaryOp::Rem => l % r,
                    BinaryOp::Pow => l.abs().powf(r),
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
                if cond.eval(scope, file)? != 0.0 {
                    then.eval(scope, file)?
                } else {
                    otherwise.eval(scope, file)?
                }
            }
            ExprKind::Call(name, args) => {
                let mut values = [0.0f64; 3];
                for (slot, arg) in values.iter_mut().zip(args) {
                    *slot = arg.eval(scope, file)?;
                }
                call_function(name, &values, args.len())
            }
        })
    }
}

/// Applies a builtin. `args` holds the evaluated arguments, `n` their count.
fn call_function(name: &str, args: &[f64; 3], n: usize) -> f64 {
    let a = args[0];
    match (name, n) {
        ("abs", 1) => a.abs(),
        ("acos", 1) => a.acos(),
        ("acosh", 1) => a.acosh(),
        ("asin", 1) => a.asin(),
        ("asinh", 1) => a.asinh(),
        ("atan", 1) => a.atan(),
        ("atanh", 1) => a.atanh(),
        ("ceil", 1) => a.ceil(),
        ("cos", 1) => a.cos(),
        ("cosh", 1) => a.cosh(),
        ("exp", 1) => a.exp(),
        ("floor", 1) => a.floor(),
        ("int", 1) => a.trunc(),
        ("ln", 1) | ("log", 1) => a.ln(),
        ("log10", 1) => a.log10(),
        ("sgn", 1) => {
            if a > 0.0 {
                1.0
            } else if a < 0.0 {
                -1.0
            } else {
                a
            }
        }
        ("sin", 1) => a.sin(),
        ("sinh", 1) => a.sinh(),
        ("sqr", 1) => a * a,
        ("sqrt", 1) => a.sqrt(),
        ("tan", 1) => a.tan(),
        ("tanh", 1) => a.tanh(),
        ("max", 2) => a.max(args[1]),
        ("min", 2) => a.min(args[1]),
        ("pow", 2) => a.powf(args[1]),
        ("pwr", 2) => a.abs().powf(args[1]),
        ("limit", 3) => a.max(args[1]).min(args[2]),
        _ => f64::NAN,
    }
}

/// The number of arguments a builtin takes, or `None` for an unknown name.
pub fn function_arity(name: &str) -> Option<usize> {
    match name {
        "abs" | "acos" | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "ceil" | "cos"
        | "cosh" | "exp" | "floor" | "int" | "ln" | "log" | "log10" | "sgn" | "sin" | "sinh"
        | "sqr" | "sqrt" | "tan" | "tanh" => Some(1),
        "max" | "min" | "pow" | "pwr" => Some(2),
        "limit" => Some(3),
        _ => None,
    }
}

/// Resolves an identifier to its value during evaluation.
pub trait ParamScope {
    fn lookup(&self, name: &str) -> Option<f64>;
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
    let tokens = lex_expression(text, file, offset)?;
    let mut parser = ExprParser {
        tokens,
        pos: 0,
        file,
        depth: 0,
        negation: false,
    };
    let expr = parser.ternary(offset, false)?;
    match parser.peek() {
        ETok::End => {}
        tok => {
            return Err(Error::new(
                ErrorKind::TrailingTokens,
                Span::new(
                    file.id,
                    offset + parser.tokens[parser.pos].start,
                    offset + parser.tokens[parser.pos].end,
                ),
                file,
                format!("unexpected {} after expression", tok.describe()),
            ));
        }
    }
    parser.settle_negation(offset)?;
    Ok(expr)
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
    fn span(&self, offset: usize, file: &SourceFile) -> Span {
        Span::new(file.id, offset + self.start, offset + self.end)
    }
}

fn lex_expression(text: &str, file: &SourceFile, offset: usize) -> Result<Vec<STok>> {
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
        let tok = if c.is_ascii_digit() || c == '.' {
            match scan_number(text, i) {
                Some((v, end)) if v.is_finite() => {
                    i = end;
                    ETok::Num(v)
                }
                Some(_) => {
                    return Err(Error::new(
                        ErrorKind::NumberOutOfRange,
                        Span::new(file.id, offset + start, offset + start + 1),
                        file,
                        "number too large for a double".to_string(),
                    ));
                }
                None => {
                    return Err(Error::new(
                        ErrorKind::MalformedNumber,
                        Span::new(file.id, offset + start, offset + start + 1),
                        file,
                        "digit or '.' that does not start a number".to_string(),
                    ));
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
                    return Err(Error::new(
                        ErrorKind::UnexpectedChar,
                        Span::new(file.id, offset + start, offset + start + c.len_utf8()),
                        file,
                        format!(
                            "character '{}' is not part of an expression",
                            c.escape_default()
                        ),
                    ));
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

struct ExprParser<'a> {
    tokens: Vec<STok>,
    pos: usize,
    file: &'a SourceFile,
    depth: u32,
    /// Whether a `-` after an operator has not yet met the number it negates.
    negation: bool,
}

impl<'a> ExprParser<'a> {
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

    fn error(&self, kind: ErrorKind, at: usize, message: String, offset: usize) -> Error {
        let tok = &self.tokens[at.min(self.tokens.len() - 1)];
        Error::new(kind, tok.span(offset, self.file), self.file, message)
    }

    fn unexpected(&self, what: &str, offset: usize) -> Error {
        self.error(
            ErrorKind::UnexpectedToken,
            self.pos,
            format!("expected {what}, found {}", self.peek().describe()),
            offset,
        )
    }

    /// Parses an expression, or the operand of an operator when
    /// `restricted` (see `unary`).
    fn ternary(&mut self, offset: usize, restricted: bool) -> Result<Expr> {
        self.enter(offset)?;
        let result = self.ternary_inner(offset, restricted);
        self.depth -= 1;
        result
    }

    fn ternary_inner(&mut self, offset: usize, restricted: bool) -> Result<Expr> {
        let cond = self.binary(2, offset, restricted)?;
        if self.eat(&ETok::Question) {
            let then = self.ternary(offset, true)?;
            if !self.eat(&ETok::Colon) {
                return Err(self.unexpected("':' in '?:'", offset));
            }
            let otherwise = self.ternary(offset, true)?;
            return Ok(Expr {
                span: cond.span.to(otherwise.span),
                kind: ExprKind::Ternary(Box::new(cond), Box::new(then), Box::new(otherwise)),
            });
        }
        Ok(cond)
    }

    /// Parses binary operators with precedence at least `min_prec`.
    fn binary(&mut self, min_prec: u8, offset: usize, restricted: bool) -> Result<Expr> {
        let mut left = self.unary(offset, restricted)?;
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
            let right = self.binary(op.precedence() + 1, offset, true)?;
            left = Expr {
                span: left.span.to(right.span),
                kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
            };
        }
        self.depth -= entered;
        Ok(left)
    }

    /// A unary operator or a power. At the start of an expression `-`
    /// negates its operand; after an operator (`restricted`) it negates the
    /// next number instead, which `primary` applies: ngspice-47 reads
    /// `2^-(3)+1` as `2^3 + (-1)`.
    fn unary(&mut self, offset: usize, restricted: bool) -> Result<Expr> {
        let op_tok = self.tokens[self.pos].clone();
        if restricted && op_tok.tok == ETok::Op(BinaryOp::Sub) {
            self.pos += 1;
            self.negation = true;
            // A sign on a literal belongs to that primary. Charging a unary
            // level around the whole power chain would make the depth depend
            // on whether the sign arrived here directly or was deferred.
            if matches!(self.peek(), ETok::Num(_)) {
                return self.power(offset);
            }
            self.enter(offset)?;
            let operand = self.unary(offset, true);
            self.depth -= 1;
            return operand;
        }
        let unary_op = match op_tok.tok {
            ETok::Op(BinaryOp::Sub) => Some(UnaryOp::Neg),
            ETok::Op(BinaryOp::Add) => None,
            ETok::Not => Some(UnaryOp::Not),
            _ => return self.power(offset),
        };
        self.enter(offset)?;
        self.pos += 1;
        let operand = self.unary(offset, true)?;
        self.depth -= 1;
        Ok(match unary_op {
            Some(op) => Expr {
                span: op_tok.span(offset, self.file).to(operand.span),
                kind: ExprKind::Unary(op, Box::new(operand)),
            },
            None => operand,
        })
    }

    /// `primary ('^' exponent)*`, left-associative.
    fn power(&mut self, offset: usize) -> Result<Expr> {
        let mut base = self.primary(offset)?;
        let mut entered = 0;
        while self.eat(&ETok::Op(BinaryOp::Pow)) {
            self.enter(offset)?;
            entered += 1;
            let exponent = self.exponent(offset)?;
            let end = exponent.span;
            base = Expr {
                span: base.span.to(end),
                kind: ExprKind::Binary(BinaryOp::Pow, Box::new(base), Box::new(exponent)),
            };
        }
        self.depth -= entered;
        Ok(base)
    }

    /// The operand of `^`: the signs an operator may be followed by, an
    /// optional `!`, and a primary. A `-` negates the next number, so
    /// `2^-3` and `2^--3` are both 0.125.
    fn exponent(&mut self, offset: usize) -> Result<Expr> {
        loop {
            match self.peek() {
                ETok::Op(BinaryOp::Sub) => {
                    self.pos += 1;
                    self.negation = true;
                }
                ETok::Op(BinaryOp::Add) => self.pos += 1,
                _ => break,
            }
        }
        let not = self.eat(&ETok::Not);
        let operand = self.primary(offset)?;
        Ok(if not {
            Expr {
                span: operand.span,
                kind: ExprKind::Unary(UnaryOp::Not, Box::new(operand)),
            }
        } else {
            operand
        })
    }

    fn primary(&mut self, offset: usize) -> Result<Expr> {
        self.enter(offset)?;
        let tok = self.tokens[self.pos].clone();
        let span = tok.span(offset, self.file);
        let expr = match tok.tok {
            ETok::Num(v) => {
                self.pos += 1;
                let num = Expr {
                    span,
                    kind: ExprKind::Num(v),
                };
                if std::mem::take(&mut self.negation) {
                    Expr {
                        span,
                        kind: ExprKind::Unary(UnaryOp::Neg, Box::new(num)),
                    }
                } else {
                    num
                }
            }
            ETok::Ident(name) => {
                self.pos += 1;
                if self.eat(&ETok::LParen) {
                    let waiting = self.negation;
                    self.negation = false;
                    let mut args = Vec::new();
                    if !self.eat(&ETok::RParen) {
                        loop {
                            args.push(self.ternary(offset, false)?);
                            if !self.eat(&ETok::Comma) {
                                break;
                            }
                            self.settle_negation(offset)?;
                        }
                        if !self.eat(&ETok::RParen) {
                            return Err(self.unexpected("')' to close the argument list", offset));
                        }
                    }
                    self.settle_negation(offset)?;
                    let arity = function_arity(&name).ok_or_else(|| {
                        Error::new(
                            ErrorKind::UnknownFunction,
                            span,
                            self.file,
                            format!("'{name}' is not a parameter and not a known function"),
                        )
                    })?;
                    if arity != args.len() {
                        return Err(Error::new(
                            ErrorKind::UnknownFunctionArity,
                            span,
                            self.file,
                            format!(
                                "{name} takes {arity} argument{}, {} given",
                                if arity == 1 { "" } else { "s" },
                                args.len()
                            ),
                        ));
                    }
                    self.negation = waiting;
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
                let inner = self.bracketed(offset, ETok::RParen, "')'")?;
                Expr {
                    span: tok
                        .span(offset, self.file)
                        .to(self.tokens[self.pos - 1].span(offset, self.file)),
                    kind: inner.kind,
                }
            }
            ETok::LBrace => {
                self.pos += 1;
                let inner = self.bracketed(offset, ETok::RBrace, "'}'")?;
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

    /// The expression inside a bracketed group, after its opening token.
    /// The group hides its contents from a waiting negation, which must
    /// have found its number by the closing token.
    fn bracketed(&mut self, offset: usize, close: ETok, what: &str) -> Result<Expr> {
        let waiting = self.negation;
        self.negation = false;
        let inner = self.ternary(offset, false)?;
        if !self.eat(&close) {
            return Err(self.unexpected(what, offset));
        }
        self.settle_negation(offset)?;
        self.negation = waiting;
        Ok(inner)
    }

    /// Fails when a `-` after an operator reaches the end of an
    /// expression, an argument or a bracketed group without a number to
    /// negate. ngspice stops on the same input.
    fn settle_negation(&mut self, offset: usize) -> Result<()> {
        if self.negation {
            return Err(self.unexpected("a number for '-' to negate", offset));
        }
        Ok(())
    }

    fn enter(&mut self, offset: usize) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            let tok = &self.tokens[self.pos];
            return Err(Error::new(
                ErrorKind::ExpressionTooDeep,
                tok.span(offset, self.file),
                self.file,
                format!("expression nested deeper than {MAX_DEPTH} levels"),
            ));
        }
        Ok(())
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_expr(self, f, 0, true)
    }
}

/// Writes `expr`, parenthesizing it when its binding strength is below
/// `min_prec`.
///
/// `leading` is true where a `-` negates its whole operand: at the start of
/// an expression and just inside a bracket or argument. After an operator a
/// `-` negates only the next number (see `ExprParser::unary`). A signed
/// literal there binds even to the base of a power. Other negations need
/// parentheses to keep their operand together.
fn write_expr(expr: &Expr, f: &mut fmt::Formatter<'_>, min_prec: u8, leading: bool) -> fmt::Result {
    if !leading {
        if let Some(magnitude) = expr.negated_literal() {
            return write!(f, "-{magnitude:?}");
        }
    }
    let negation = matches!(expr.kind, ExprKind::Unary(UnaryOp::Neg, _));
    let parens = expr.precedence() < min_prec || (negation && !leading);
    let leading = leading || parens;
    if parens {
        f.write_str("(")?;
    }
    match &expr.kind {
        ExprKind::Num(v) => {
            if !v.is_finite() {
                f.write_str("0/0")?;
            } else if *v < 0.0 {
                f.write_str("-")?;
                write!(f, "{}", v.abs())?;
            } else {
                write!(f, "{v:?}")?;
            }
        }
        ExprKind::Ident(name) => f.write_str(name)?,
        ExprKind::Unary(op, operand) => {
            f.write_str(op.symbol())?;
            write_expr(operand, f, 8, false)?;
        }
        ExprKind::Binary(op, left, right) => {
            // A grouped left operand starts a separate chain in the parser.
            // Flattening it can exhaust the depth limit even when precedence
            // alone would allow the parentheses to be dropped. A binary
            // node's span extends past its right operand only when a closing
            // delimiter was consumed by `primary`.
            if matches!(&left.kind, ExprKind::Binary(_, _, last) if left.span.end > last.span.end) {
                write!(f, "({left})")?;
            } else {
                write_expr(left, f, op.precedence(), leading)?;
            }
            write!(f, " {} ", op.symbol())?;
            // An exponent accepts signs before `!`, then requires a primary.
            // Use that spelling to avoid adding a group at the depth limit.
            if let (BinaryOp::Pow, ExprKind::Unary(UnaryOp::Not, operand)) = (op, &right.kind) {
                if let Some(magnitude) = operand.negated_literal() {
                    write!(f, "-!{magnitude:?}")?;
                } else {
                    f.write_str("!")?;
                    write_expr(operand, f, 10, true)?;
                }
            } else {
                write_expr(right, f, op.precedence() + 1, false)?;
            }
        }
        ExprKind::Ternary(cond, then, otherwise) => {
            write_expr(cond, f, 2, leading)?;
            f.write_str(" ? ")?;
            write_expr(then, f, 1, false)?;
            f.write_str(" : ")?;
            write_expr(otherwise, f, 1, false)?;
        }
        ExprKind::Call(name, args) => {
            f.write_str(name)?;
            f.write_str("(")?;
            for (i, arg) in args.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write_expr(arg, f, 1, true)?;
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

    #[test]
    fn precedence_and_associativity_match_ngspice() {
        let cases = [
            ("-2^2", -4.0),
            ("- 3 ^ 2", -9.0),
            ("2^3^2", 64.0),
            ("2^2^3", 64.0),
            ("2^-2^2", 0.0625),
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

    /// After an operator, `-` negates the next number, not the operand
    /// that follows it (measured on ngspice-47; `tests/probes/expressions.sp`
    /// holds the series `n` against the oracle). Where a number follows
    /// directly the two readings agree: `2^-3+1` is 1.125.
    #[test]
    fn a_minus_after_an_operator_negates_the_next_number() {
        for (text, value) in [
            ("2^-(3)+1", 7.0),
            ("2**-(3)+1", 7.0),
            ("2^-(3)-1", 9.0),
            ("2^-(3)*2", -16.0),
            ("2^-(3)/2", -4.0),
            ("2^-(3)^2", 0.015625),
            ("2^-(3)^2^-(1)+1", -0.984375),
            ("2^--3", 0.125),
            ("2^-(3)?1:2", -1.0),
            ("0 ? 2^-(3) : 3", -3.0),
            ("1+-(3)+1", 3.0),
            ("2*-(3)+1", 5.0),
            ("2^-(3)+1*2", 6.0),
            ("2^-!0+1", 3.0),
            ("2^-abs(-3)+1", 7.0),
            ("min(2^-(3)+1, 5)", 5.0),
        ] {
            assert_eq!(eval(text), value, "{text}");
        }
        assert_eq!(eval_with("2^-a+1", &[("a", 3.0)]), 7.0);
        assert_eq!(eval_with("2^-a*2", &[("a", 3.0)]), -16.0);
        // The readings that stay with the operand.
        for (text, value) in [
            ("2^-3+1", 1.125),
            ("2^(-(3))+1", 1.125),
            ("2^(-3)+1", 1.125),
            ("2^-3^2", 0.015625),
            ("-(3)+1", -2.0),
            ("2^-3k+1", 1.0),
        ] {
            assert_eq!(eval(text), value, "{text}");
        }
        // No number left for the sign: ngspice stops on each of these.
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
            let file = SourceFile::new(0, "e.sp", format!("{{{text}}}"));
            let err = parse(text, &file, 1).unwrap_err();
            assert_eq!(err.kind, ErrorKind::UnexpectedToken, "{text}");
        }
        let file = SourceFile::new(0, "e.sp", "{2^-(3)}".to_string());
        let err = parse("2^-(3)", &file, 1).unwrap_err();
        assert_eq!(
            err.to_string(),
            "e.sp:1:8: error[unexpected_token]: expected a number for '-' to negate, found end of expression"
        );
    }

    /// `^` raises the magnitude of its base, as `pwr` does: `(-4)^0.5` is
    /// 2 in ngspice-47 (`tests/probes/expressions.sp`, series `m`). `pow`
    /// keeps the sign of its base and is not a number for this input.
    #[test]
    fn power_raises_the_magnitude_of_its_base() {
        for (text, value) in [
            ("(-4)^0.5", 2.0),
            ("(-4)**0.5", 2.0),
            ("(-4)^3", 64.0),
            ("(-4)^-1", 0.25),
            ("(-4)^1.5", 8.0),
            ("(-1)^0.5", 1.0),
            ("-4^0.5", -2.0),
            ("(2-6)^0.5", 2.0),
            ("(0-4)^3", 64.0),
            ("(-0)^0.5", 0.0),
        ] {
            assert_eq!(eval(text), value, "{text}");
        }
        assert_eq!(eval("(-3)^0.37"), eval("3^0.37"));
        assert_eq!(eval_with("m^0.5", &[("m", -4.0)]), 2.0);
        assert!(eval("pow(-4, 0.5)").is_nan());
    }

    /// `?:` follows C: the condition is any non-zero value, only the taken
    /// branch is evaluated, and the operator is right-associative.
    /// ngspice-47 agrees on every case here except an unparenthesized `?:`
    /// inside the taken branch (`1 ? 0 ? 1 : 2 : 3` is 2 here, 1 in ngspice
    /// while `1 ? (0 ? 1 : 2) : 3` is 2 there); see docs/netlist-subset.md.
    #[test]
    fn ternary_is_lazy_and_true_for_nonzero() {
        assert_eq!(eval("0.3 ? 10 : 20"), 10.0);
        assert_eq!(eval("0 ? 10 : 20"), 20.0);
        assert_eq!(eval("0.0 ? 10 : 20"), 20.0);
        assert_eq!(eval("-1 ? 10 : 20"), 10.0);
        assert_eq!(eval("1 ? 0 ? 1 : 2 : 3"), 2.0);
        assert_eq!(eval("1 ? (0 ? 1 : 2) : 3"), 2.0);
        assert_eq!(eval("0 ? 1 : 0 ? 2 : 3"), 3.0);
        assert_eq!(eval("0 ? 2 : 3 ? 4 : 5"), 4.0);
        assert_eq!(eval("1 ? 10 : nosuchparam"), 10.0);
        assert_eq!(eval("0 ? nosuchparam : 10"), 10.0);
    }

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
        ];
        for (text, value) in cases {
            let got = eval(text);
            assert!(
                (got - value).abs() <= 1e-12 * value.abs().max(1.0),
                "{text}: {got} vs {value}"
            );
        }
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
        let file = SourceFile::new(0, "e.sp", "{1e400}".to_string());
        assert_eq!(
            parse("1e400", &file, 1).unwrap_err().kind,
            ErrorKind::NumberOutOfRange
        );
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

    #[test]
    fn deeply_nested_input_is_rejected_not_crashed() {
        let file = SourceFile::new(0, "e.sp", String::new());
        let deep = format!("{}1{}", "(".repeat(10_000), ")".repeat(10_000));
        let err = parse(&deep, &file, 0).unwrap_err();
        assert_eq!(err.kind, ErrorKind::ExpressionTooDeep);
        let ok = "(".repeat(100).to_string() + "1" + &")".repeat(100);
        assert!(parse(&ok, &file, 0).is_ok());
    }

    type Family = fn(usize) -> String;

    fn skeleton(expr: &Expr) -> String {
        let join = |parts: &[String]| format!("({})", parts.join(" "));
        match &expr.kind {
            ExprKind::Num(v) => v.to_string(),
            ExprKind::Ident(name) => name.clone(),
            ExprKind::Unary(op, a) => join(&[format!("{op:?}"), skeleton(a)]),
            ExprKind::Binary(op, a, b) => join(&[format!("{op:?}"), skeleton(a), skeleton(b)]),
            ExprKind::Ternary(a, b, c) => {
                join(&["?:".into(), skeleton(a), skeleton(b), skeleton(c)])
            }
            ExprKind::Call(name, args) => join(
                &[name.clone()]
                    .into_iter()
                    .chain(args.iter().map(skeleton))
                    .collect::<Vec<_>>(),
            ),
        }
    }

    fn assert_round_trip(expr: &Expr, text: &str, file: &SourceFile) {
        let printed = expr.to_string();
        let reparsed = parse(&printed, file, 0)
            .unwrap_or_else(|e| panic!("{text} printed as {printed} must parse: {e}"));
        assert_eq!(
            skeleton(&reparsed),
            skeleton(expr),
            "{text} printed as {printed}"
        );
        assert_eq!(reparsed.to_string(), printed, "{text} printed as {printed}");
    }

    #[test]
    fn a_prefix_on_an_exponent_prints_without_parentheses() {
        let file = SourceFile::new(0, "e.sp", String::new());
        for (text, printed) in [
            ("4^-2", "4.0 ^ -2.0"),
            ("4**-2", "4.0 ^ -2.0"),
            ("a^!b", "a ^ !b"),
            ("a^-2^c", "a ^ -2.0 ^ c"),
            // A `-` before anything but a number waits for a later number
            // (`a^-b` is refused), so the printer keeps it bracketed.
            ("2**(-x)", "2.0 ^ (-x)"),
            ("a^(-b)^c", "a ^ (-b) ^ c"),
            ("a^(-(b))", "a ^ (-b)"),
            ("-x**(-y)", "-x ^ (-y)"),
            ("a^(-(b^c))", "a ^ (-b ^ c)"),
            ("a^(-(-b))", "a ^ (-(-b))"),
            ("a^(-(!b))", "a ^ (-!b)"),
            ("a^(-(a+b))", "a ^ (-(a + b))"),
            ("a^(-sqrt(b))", "a ^ (-sqrt(b))"),
            ("(-a)^b", "(-a) ^ b"),
        ] {
            let expr = parse(text, &file, 0).unwrap();
            assert_round_trip(&expr, text, &file);
            assert_eq!(expr.to_string(), printed, "{text}");
        }
    }

    #[test]
    fn grouped_left_chain_round_trips_when_the_flat_chain_is_too_deep() {
        let file = SourceFile::new(0, "e.sp", String::new());
        // The enclosing expression and the final primary each use one level.
        let tail = "-a".repeat(MAX_DEPTH as usize - 2);
        let grouped = format!("{{a-b}}{tail}");
        let flat = format!("a-b{tail}");

        let expr = parse(&grouped, &file, 0).unwrap();
        assert_eq!(
            parse(&flat, &file, 0).unwrap_err().kind,
            ErrorKind::ExpressionTooDeep
        );
        assert_round_trip(&expr, &grouped, &file);
    }

    /// Each family nests one or more levels deeper per step. Every member
    /// the parser accepts must round-trip, the first rejection must be the
    /// depth limit, and nothing deeper may be accepted after it.
    #[test]
    fn nesting_at_the_depth_limit_round_trips_and_beyond_it_is_rejected() {
        let file = SourceFile::new(0, "e.sp", String::new());
        let families: [(&str, Family); 13] = [
            ("deferred minus on a power base", |n| {
                format!("{}2^-(3)+1^2", "1+".repeat(n))
            }),
            ("powers of a signed literal after an operator", |n| {
                format!("2^-(3)+1{}", "^2".repeat(n))
            }),
            ("logical not of a signed exponent", |n| {
                format!("2{}", "^-!3".repeat(n))
            }),
            ("negated exponents", |n| format!("a{}", " ^-2".repeat(n))),
            ("negated negated exponents", |n| {
                format!("a{}", " ^(-(-a))".repeat(n))
            }),
            ("exponents", |n| format!("a{}", " ^a".repeat(n))),
            ("sums", |n| format!("a{}", " +a".repeat(n))),
            ("products of negated terms", |n| {
                format!("a{}", " *(-a)".repeat(n))
            }),
            ("negations", |n| {
                format!("{}a{}", "-(".repeat(n), ")".repeat(n))
            }),
            ("logical nots", |n| format!("{}a", "!".repeat(n))),
            ("parentheses", |n| {
                format!("{}a{}", "(".repeat(n), ")".repeat(n))
            }),
            ("negated parenthesised bases", |n| {
                format!("{}a{}", "(-".repeat(n), ")^(-a)".repeat(n))
            }),
            ("products of not-toggled powers", |n| {
                format!("-a**(-a){}", " *!!(-a)*!!a**(-a)".repeat(n))
            }),
        ];
        for (name, family) in families {
            let mut limit = None;
            for n in 0..=600 {
                let text = family(n);
                match parse(&text, &file, 0) {
                    Ok(expr) => {
                        assert!(
                            limit.is_none(),
                            "{name}: depth {n} accepted after depth {} was rejected",
                            limit.unwrap_or(0)
                        );
                        assert_round_trip(&expr, &text, &file);
                    }
                    Err(err) => {
                        assert_eq!(err.kind, ErrorKind::ExpressionTooDeep, "{name} {n}: {err}");
                        limit.get_or_insert(n);
                    }
                }
            }
            let limit = limit.unwrap_or_else(|| panic!("{name}: never reached the depth limit"));
            assert!(limit > 0, "{name}: rejected at depth 0");
        }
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
            "10k + 2.5m",
            "1 < 2 == 1",
            "{a + b} * c",
            "2^-(3)+1",
            "(-4)^0.5",
            "2*(-(3+1))+1",
            "1?(-abs(3)):4",
            "0?4:(-abs(3))",
            "1+2*(-(3+1))",
            "(-(3+1))^2",
            "max(-(3+1), -(2))",
        ] {
            let expr = parse(text, &file, 0).unwrap();
            let printed = expr.to_string();
            let reparsed = parse(&printed, &file, 0).unwrap();
            assert_eq!(reparsed.to_string(), printed, "{text} -> {printed}");
            assert_eq!(reparsed.eval(&NoParams, &file), expr.eval(&NoParams, &file));
        }
    }
}
