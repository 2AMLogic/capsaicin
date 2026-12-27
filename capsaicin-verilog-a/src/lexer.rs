//! The Verilog-A lexer: one source file becomes a flat sequence of raw tokens.
//!
//! The lexer is written from the lexical conventions of the Verilog-AMS
//! language reference manual, version 2.4.0 ([`docs/sources.md`]): clauses
//! 2.2 to 2.9 for the tokens and Annex B for the reserved words. In the order
//! the clauses are read:
//!
//! * White space, `//` and `/* */` comments separate tokens and are dropped
//!   (2.3, 2.4). Block comments do not nest.
//! * A real number is in decimal, scientific or scaled notation: `1.2`,
//!   `39e8`, `24.7K`, `1.3u` (2.6.2, Table 2-1). It needs a digit on each
//!   side of the decimal point, so `.12` and `9.` are diagnostics.
//! * A based constant is an apostrophe, an optional `s`, a base and its
//!   digits: `'h 837FF`, `4'sb1010` (2.6.1). Its optional size is a separate
//!   integer token, as the clause allows the three parts to be separate
//!   tokens.
//! * An identifier is case sensitive and may contain `$`; an escaped
//!   identifier runs from `\` to the next white space; `$` starts a system
//!   task or function name (2.8).
//! * A keyword is a reserved word from Annex B, in lowercase only (2.8.2).
//! * The backtick starts a compiler directive or a macro usage (2.8.4), which
//!   the preprocessor tells apart.
//!
//! Each raw token carries the [`Span`] of the bytes it came from and whether
//! it is the first token of a line, which is how the preprocessor finds the
//! end of a `define. A backslash before a newline joins the two lines.
//!
//! A lexical error is a diagnostic that names its file, line and column; the
//! lexer then resumes after the offending text, so one run reports every
//! lexical error in a file.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::VecDeque;
use std::ops::Range;

use crate::diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
use crate::keywords::keyword;
use crate::source::{FileId, SourceFile, Span};

/// The base of a based constant (LRM clause 2.6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Base {
    Binary,
    Octal,
    Decimal,
    Hex,
}

impl Base {
    /// The name the diagnostics use.
    pub fn name(self) -> &'static str {
        match self {
            Base::Binary => "binary",
            Base::Octal => "octal",
            Base::Decimal => "decimal",
            Base::Hex => "hexadecimal",
        }
    }
}

/// What a token is. The text of an identifier, a number or a macro is kept
/// as written; a string keeps its value with the escapes resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A simple identifier that is not a reserved word, case preserved.
    Ident(String),
    /// An escaped identifier, without its backslash.
    EscapedIdent(String),
    /// A system task or function name, with its `$`.
    SystemIdent(String),
    /// A reserved word of Annex B.
    Keyword(&'static str),
    /// A decimal integer such as `659` or `27_195_000`.
    Integer(String),
    /// A real number such as `1.2`, `39e8` or `24.7K`.
    Real(String),
    /// The base and digits of a based constant such as `'h 837FF`; the size
    /// that may precede it is an [`Integer`](TokenKind::Integer).
    Based {
        base: Base,
        signed: bool,
        digits: String,
    },
    /// A string literal without its quotes.
    String(String),
    /// An operator or a punctuation character, including the attribute
    /// delimiters `(*` and `*)` and the contribution operator `<+`.
    Punct(&'static str),
    /// `` `name ``: a compiler directive or a text macro usage.
    Macro(String),
    /// `` `" ``: the opening quote of a string inside macro text.
    MacroQuote,
    /// ``` `` ```: the token-pasting construct of macro text.
    MacroPaste,
}

impl TokenKind {
    /// A short human-readable rendering used in diagnostics.
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("the identifier '{name}'"),
            TokenKind::EscapedIdent(name) => format!("the escaped identifier '\\{name}'"),
            TokenKind::SystemIdent(name) => format!("the system name '{name}'"),
            TokenKind::Keyword(word) => format!("the keyword '{word}'"),
            TokenKind::Integer(number) | TokenKind::Real(number) => {
                format!("the number '{number}'")
            }
            TokenKind::Based {
                base,
                signed,
                digits,
            } => format!(
                "the based constant '{}{}{}'",
                if *signed { "s" } else { "" },
                base.name().chars().next().unwrap_or_default(),
                digits
            ),
            TokenKind::String(value) => format!("the string \"{value}\""),
            TokenKind::Punct(spelling) => format!("'{spelling}'"),
            TokenKind::Macro(name) => format!("`{name}"),
            TokenKind::MacroQuote => "`\"".to_string(),
            TokenKind::MacroPaste => "``".to_string(),
        }
    }
}

/// A token as the lexer reads it, before any directive is processed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawToken {
    pub kind: TokenKind,
    pub span: Span,
    /// Whether a line break precedes this token, other than one a backslash
    /// escapes: the token is the first of a logical line.
    pub starts_line: bool,
}

/// The operators and punctuation, longest first so that the first match is
/// the longest (LRM clauses 2.9 and 4.2, Annex A.8.6, and the contribution
/// operator of Annex A.6.10).
const PUNCT: &[&str] = &[
    "<<<=", ">>>=", "<<<", ">>>", "===", "!==", "<<=", ">>=", "**", "==", "!=", "&&", "||", "<<",
    ">>", "<=", ">=", "~&", "~|", "~^", "^~", "<+", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=",
    "(*", "*)", "+", "-", "*", "/", "%", "^", "~", "!", "&", "|", "<", ">", "=", "?", ":", ".",
    ",", ";", "(", ")", "[", "]", "{", "}", "#", "@",
];

/// The scale factors of a real number (LRM Table 2-1).
const SCALE_FACTORS: &[u8] = b"TGMKkmunpfa";

fn scan_ident(b: &[u8], from: usize, n: usize) -> usize {
    let mut i = from;
    while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
        i += 1;
    }
    i
}

fn scan_escaped(b: &[u8], from: usize, n: usize) -> usize {
    let mut i = from;
    while i < n && (0x21..=0x7e).contains(&b[i]) {
        i += 1;
    }
    i
}

fn scan_digits(b: &[u8], from: usize, n: usize) -> usize {
    let mut i = from;
    while i < n && (b[i].is_ascii_digit() || b[i] == b'_') {
        i += 1;
    }
    i
}

fn punct(b: &[u8], i: usize) -> Option<(&'static str, usize)> {
    PUNCT.iter().find_map(|spelling| {
        b[i..]
            .starts_with(spelling.as_bytes())
            .then(|| (*spelling, i + spelling.len()))
    })
}

#[derive(Clone, Copy)]
struct SourceText<'a> {
    id: FileId,
    text: &'a str,
}

/// Lexes the number that starts at the digit `start`, as an integer or a
/// real (LRM clause 2.6).
fn number(src: SourceText<'_>, start: usize, lexer: &mut Lexer) -> (TokenKind, usize) {
    let b = src.text.as_bytes();
    let n = b.len();
    let mut i = scan_digits(b, start, n);
    let mut real = false;
    let mut exponent = false;
    let mut fraction_end = None;
    if b.get(i) == Some(&b'.') {
        if b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
            real = true;
            i = scan_digits(b, i + 1, n);
        } else {
            // A base supplied later by a macro can leave this point as punctuation.
            if !lexer.split_based {
                lexer.report(
                    src,
                    DiagnosticKind::MalformedNumber,
                    i,
                    i + 1,
                    "a real number needs a digit on the right of the decimal point",
                );
            }
            return (TokenKind::Integer(src.text[start..i].to_string()), i + 1);
        }
    }
    if matches!(b.get(i), Some(b'e') | Some(b'E')) {
        let sign = usize::from(matches!(b.get(i + 1), Some(b'+') | Some(b'-')));
        if b.get(i + 1 + sign).is_some_and(|c| c.is_ascii_digit()) {
            let could_follow_hex = lexer.split_based && !real && sign == 1;
            real = true;
            exponent = true;
            i = scan_digits(b, i + 1 + sign, n);
            // Before expansion, 1e+3.5 can mean hex 1e plus real 3.5.
            // Keep the fraction with the ambiguous spelling until the base is known.
            if could_follow_hex
                && b.get(i) == Some(&b'.')
                && b.get(i + 1).is_some_and(u8::is_ascii_digit)
            {
                fraction_end = Some(scan_digits(b, i + 1, n));
            }
        }
    }
    if !exponent && b.get(i).is_some_and(|c| SCALE_FACTORS.contains(c)) {
        real = true;
        i += 1;
    }
    let text = src.text[start..i].to_string();
    (
        if real {
            TokenKind::Real(text)
        } else {
            TokenKind::Integer(text)
        },
        fraction_end.unwrap_or(i),
    )
}

/// The value of the text of a [`Real`](TokenKind::Real) token: the LRM
/// ignores its underscores, and its last character is a scale factor of
/// Table 2-1 when it is one, so `1.0k` is 1000 and `1e3` is 1000. `None`
/// for a text that is not a real number as the lexer reads one.
pub fn real_value(text: &str) -> Option<f64> {
    let mut text = text.replace('_', "");
    let exponent = match text.as_bytes().last() {
        Some(b'T') => Some("e12"),
        Some(b'G') => Some("e9"),
        Some(b'M') => Some("e6"),
        Some(b'K' | b'k') => Some("e3"),
        Some(b'm') => Some("e-3"),
        Some(b'u') => Some("e-6"),
        Some(b'n') => Some("e-9"),
        Some(b'p') => Some("e-12"),
        Some(b'f') => Some("e-15"),
        Some(b'a') => Some("e-18"),
        _ => None,
    };
    // The scale is part of the decimal number, so that it rounds to
    // binary64 once: `1.001k` is exactly the value of `1.001e3`.
    if let Some(exponent) = exponent {
        text.pop();
        text.push_str(exponent);
    }
    text.parse::<f64>().ok()
}

/// Lexes the string that starts at the quote `start` (LRM clause 2.7). A
/// string sits on one line; the escapes of Table 2-2 are resolved and any
/// other escaped character stands for itself.
fn string(src: SourceText<'_>, start: usize, lexer: &mut Lexer) -> (TokenKind, usize) {
    let text = src.text;
    let mut chars = text[start + 1..].char_indices().peekable();
    let mut value = String::new();
    let unterminated = |lexer: &mut Lexer, end: usize| {
        lexer.report(
            src,
            DiagnosticKind::UnterminatedString,
            start,
            end,
            "string without a closing quote on the same line",
        );
    };
    while let Some((offset, c)) = chars.next() {
        let at = start + 1 + offset;
        match c {
            '"' => return (TokenKind::String(value), at + 1),
            '\n' => {
                unterminated(lexer, at);
                return (TokenKind::String(value), at);
            }
            '\\' => match chars.next() {
                None => {
                    unterminated(lexer, text.len());
                    return (TokenKind::String(value), text.len());
                }
                Some((_, '\n')) => {
                    unterminated(lexer, at + 1);
                    return (TokenKind::String(value), at + 1);
                }
                Some((_, 'n')) => value.push('\n'),
                Some((_, 't')) => value.push('\t'),
                Some((_, '\\')) => value.push('\\'),
                Some((_, '"')) => value.push('"'),
                Some((escape, first @ '0'..='7')) => {
                    let mut digits = first.to_digit(8).unwrap_or(0);
                    let mut count = 1;
                    while count < 3 {
                        match chars.peek() {
                            Some(&(_, next @ '0'..='7')) => {
                                digits = digits * 8 + next.to_digit(8).unwrap_or(0);
                                count += 1;
                                chars.next();
                            }
                            _ => break,
                        }
                    }
                    match char::from_u32(digits).filter(|_| digits <= 0o377) {
                        Some(character) => value.push(character),
                        None => lexer.report(
                            src,
                            DiagnosticKind::InvalidEscape,
                            start + 1 + escape,
                            start + 1 + escape + 1 + count,
                            "octal escape above \\377 in a string",
                        ),
                    }
                }
                Some((_, other)) => value.push(other),
            },
            other => value.push(other),
        }
    }
    unterminated(lexer, text.len());
    (TokenKind::String(value), text.len())
}

/// The apostrophe, optional sign and base of a based constant (LRM 2.6.1).
fn based_prefix(
    src: SourceText<'_>,
    start: usize,
    lexer: &mut Lexer,
) -> (Option<(Base, bool)>, usize) {
    let b = src.text.as_bytes();
    let n = b.len();
    let mut i = start + 1;
    let signed = matches!(b.get(i), Some(b's') | Some(b'S'));
    if signed {
        i += 1;
    }
    let base = match b.get(i) {
        Some(b'b') | Some(b'B') => Base::Binary,
        Some(b'o') | Some(b'O') => Base::Octal,
        Some(b'd') | Some(b'D') => Base::Decimal,
        Some(b'h') | Some(b'H') => Base::Hex,
        _ => {
            let end = i.min(n);
            lexer.report(
                src,
                DiagnosticKind::MalformedNumber,
                start,
                end,
                "an apostrophe must be followed by a base: b, o, d or h",
            );
            return (None, end);
        }
    };
    (Some((base, signed)), i + 1)
}

pub(crate) fn is_based_digit_text(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'?')
}

/// Validates one digit field, whether read directly or supplied by a macro.
pub(crate) fn invalid_based_digits(base: Base, text: &str) -> Option<(Range<usize>, String)> {
    let digit = |c| match base {
        Base::Binary => matches!(c, b'0' | b'1'),
        Base::Octal => (b'0'..=b'7').contains(&c),
        Base::Decimal => u8::is_ascii_digit(&c),
        Base::Hex => u8::is_ascii_hexdigit(&c),
    };
    let unknown = |c| matches!(c, b'x' | b'X' | b'z' | b'Z' | b'?');
    if !text.bytes().next().is_some_and(|c| digit(c) || unknown(c)) {
        return Some((
            0..0,
            "a based constant needs at least one digit after its base".into(),
        ));
    }
    let mut count = 0;
    let mut first_unknown = None;
    for (at, c) in text.bytes().enumerate() {
        if unknown(c) {
            first_unknown.get_or_insert(at);
        } else if c == b'_' {
            continue;
        } else if !digit(c) {
            return Some((
                at..text.len(),
                format!(
                    "'{}' is not a legal digit in a {} constant",
                    char::from(c),
                    base.name()
                ),
            ));
        }
        count += 1;
    }
    if base == Base::Decimal && count > 1 {
        if let Some(at) = first_unknown {
            return Some((
                at..at + 1,
                "x, z and ? in a decimal constant must be its only digit".into(),
            ));
        }
    }
    None
}

fn based_digits_end(bytes: &[u8], start: usize) -> usize {
    start
        + bytes[start..]
            .iter()
            .take_while(|&&c| is_based_digit_text(c))
            .count()
}

/// Tokenizes `src`, reporting every lexical error to `diagnostics`.
pub fn lex(src: &SourceFile, diagnostics: &mut Diagnostics) -> Vec<RawToken> {
    let mut lexer = Lexer::default();
    let mut tokens = Vec::new();
    while let Some(item) = lexer.next(src, false) {
        match item {
            Lexeme::Token(token) => tokens.push(token),
            Lexeme::Error { error, .. } => diagnostics.push(error.into_diagnostic(src)),
        }
    }
    tokens
}

/// Input is delivered in source order so the preprocessor can decide whether
/// a lexical error belongs to an active conditional branch.
pub(crate) enum Lexeme {
    Token(RawToken),
    Error {
        error: Box<LexError>,
        starts_line: bool,
    },
}

impl Lexeme {
    pub(crate) fn starts_line(&self) -> bool {
        match self {
            Self::Token(token) => token.starts_line,
            Self::Error { starts_line, .. } => *starts_line,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LexError {
    pub(crate) kind: DiagnosticKind,
    pub(crate) span: Span,
    message: String,
}

impl LexError {
    pub(crate) fn into_diagnostic(self, src: &SourceFile) -> Diagnostic {
        Diagnostic::new(
            self.kind,
            self.span,
            src.location(self.span.start as usize),
            self.message,
        )
    }
}

#[derive(Default)]
pub(crate) struct Lexer {
    pos: usize,
    starts_line: bool,
    split_based: bool,
    after_base: bool,
    max_errors_per_token: Option<usize>,
    pending: VecDeque<Lexeme>,
}

impl Lexer {
    pub(crate) fn for_preprocessing(max_errors: usize) -> Self {
        Self {
            split_based: true,
            max_errors_per_token: Some(max_errors),
            ..Self::default()
        }
    }

    pub(crate) fn next(&mut self, src: &SourceFile, on_line: bool) -> Option<Lexeme> {
        self.next_in(
            SourceText {
                id: src.id,
                text: &src.text,
            },
            on_line,
        )
    }

    fn next_in(&mut self, input: SourceText<'_>, on_line: bool) -> Option<Lexeme> {
        while self.pending.is_empty() && self.pos < input.text.len() {
            self.pos = self.scan(input, on_line);
        }
        self.pending.pop_front()
    }

    /// Finds the first ordinary token boundary at or beyond `end`, starting
    /// at a known boundary. Used when a numeric token was split by a base.
    pub(crate) fn token_boundary(src: &SourceFile, start: u32, end: u32) -> u32 {
        let mut lexer = Lexer {
            pos: start as usize,
            ..Self::default()
        };
        while lexer.pos < end as usize {
            lexer.next(src, false);
        }
        lexer.pos as u32
    }

    /// Lexes only the supplied portion of an expanded number, retaining file offsets.
    pub(crate) fn within(src: &SourceFile, span: Span) -> impl Iterator<Item = Lexeme> + '_ {
        let input = SourceText {
            id: src.id,
            text: &src.text[..span.end as usize],
        };
        let mut lexer = Lexer {
            pos: span.start as usize,
            ..Self::default()
        };
        std::iter::from_fn(move || lexer.next_in(input, false))
    }

    fn report(
        &mut self,
        src: SourceText<'_>,
        kind: DiagnosticKind,
        start: usize,
        end: usize,
        message: impl Into<String>,
    ) {
        if self
            .max_errors_per_token
            .is_some_and(|max| self.pending.len() >= max)
        {
            return;
        }
        self.pending.push_back(Lexeme::Error {
            error: Box::new(LexError {
                kind,
                span: Span::new(src.id, start, end),
                message: message.into(),
            }),
            starts_line: self.starts_line,
        });
    }

    fn scan(&mut self, src: SourceText<'_>, on_line: bool) -> usize {
        let text = src.text;
        let b = text.as_bytes();
        let n = b.len();
        let mut i = self.pos;
        while i < n {
            match b[i] {
                b' ' | b'\t' | 0x0b | 0x0c | b'\r' => i += 1,
                b'\n' => {
                    self.starts_line = true;
                    i += 1;
                }
                b'\\' if b.get(i + 1) == Some(&b'\n') => i += 2,
                b'\\' if b.get(i + 1) == Some(&b'\r') && b.get(i + 2) == Some(&b'\n') => i += 3,
                b'/' if b.get(i + 1) == Some(&b'/') => {
                    i = text[i..].find('\n').map_or(n, |k| i + k);
                }
                b'/' if b.get(i + 1) == Some(&b'*') => match text[i + 2..].find("*/") {
                    Some(k) => {
                        let end = i + 2 + k + 2;
                        self.starts_line |= text[i..end].contains('\n');
                        i = end;
                    }
                    None => {
                        self.report(
                            src,
                            DiagnosticKind::UnterminatedComment,
                            i,
                            (i + 2).min(n),
                            "block comment without a closing */",
                        );
                        i = n;
                    }
                },
                _ => break,
            }
        }
        if i >= n {
            return i;
        }
        let start = i;
        let digit_start = std::mem::take(&mut self.after_base)
            && !(on_line && self.starts_line)
            && is_based_digit_text(b[i]);
        let kind = if digit_start {
            i = based_digits_end(b, i);
            // The digits stay a word: a formal separated from the base by
            // white space is substituted, and the digits are read after expansion.
            TokenKind::Ident(text[start..i].to_string())
        } else {
            match b[i] {
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    i = scan_ident(b, i, n);
                    let word = &text[start..i];
                    match keyword(word) {
                        Some(reserved) => TokenKind::Keyword(reserved),
                        None => TokenKind::Ident(word.to_string()),
                    }
                }
                b'0'..=b'9' => {
                    let (kind, end) = number(src, start, self);
                    i = end;
                    kind
                }
                b'.' if b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) => {
                    self.report(
                        src,
                        DiagnosticKind::MalformedNumber,
                        start,
                        start + 1,
                        "a real number needs a digit on the left of the decimal point",
                    );
                    i += 1;
                    return i;
                }
                b'"' => {
                    let (kind, end) = string(src, start, self);
                    i = end;
                    kind
                }
                b'$' => {
                    let end = scan_ident(b, i + 1, n);
                    if end == start + 1 {
                        self.report(
                            src,
                            DiagnosticKind::UnexpectedChar,
                            start,
                            end,
                            "the $ character must start a system task or function name",
                        );
                        i = end;
                        return i;
                    }
                    i = end;
                    TokenKind::SystemIdent(text[start..i].to_string())
                }
                b'\\' => {
                    let end = scan_escaped(b, i + 1, n);
                    if end == start + 1 {
                        self.report(
                            src,
                            DiagnosticKind::InvalidIdentifier,
                            start,
                            end,
                            "an escaped identifier needs characters after its backslash",
                        );
                        i = end;
                        return i;
                    }
                    i = end;
                    TokenKind::EscapedIdent(text[start + 1..i].to_string())
                }
                b'`' => match b.get(i + 1) {
                    Some(b'"') => {
                        i += 2;
                        TokenKind::MacroQuote
                    }
                    Some(b'`') => {
                        i += 2;
                        TokenKind::MacroPaste
                    }
                    Some(&c) if c.is_ascii_alphabetic() || c == b'_' => {
                        i = scan_ident(b, i + 1, n);
                        TokenKind::Macro(text[start + 1..i].to_string())
                    }
                    _ => {
                        let end = (i + 1).min(n);
                        self.report(
                            src,
                        DiagnosticKind::UnexpectedChar,
                        start,
                        end,
                        "the ` character must be followed by a compiler directive or a macro name",
                    );
                        i = end;
                        return i;
                    }
                },
                b'\'' => {
                    let (prefix, end) = based_prefix(src, start, self);
                    i = end;
                    let Some((base, signed)) = prefix else {
                        return i;
                    };
                    if self.split_based {
                        self.after_base = true;
                        TokenKind::Based {
                            base,
                            signed,
                            digits: String::new(),
                        }
                    } else {
                        while b
                            .get(i)
                            .is_some_and(|c| matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0x0c))
                        {
                            i += 1;
                        }
                        let value_start = i;
                        i = based_digits_end(b, i);
                        let digits = &text[value_start..i];
                        if let Some((range, message)) = invalid_based_digits(base, digits) {
                            let (from, to) = if range.is_empty() {
                                (start, value_start)
                            } else {
                                (value_start + range.start, value_start + range.end)
                            };
                            self.report(src, DiagnosticKind::MalformedNumber, from, to, message);
                            self.starts_line |= text[start..i].contains('\n');
                            return i;
                        }
                        TokenKind::Based {
                            base,
                            signed,
                            digits: digits.to_string(),
                        }
                    }
                }
                _ => match punct(b, i) {
                    Some((spelling, end)) => {
                        i = end;
                        TokenKind::Punct(spelling)
                    }
                    None => {
                        let c = text[i..].chars().next().unwrap_or('\0');
                        let end = i + c.len_utf8();
                        self.report(
                            src,
                            DiagnosticKind::UnexpectedChar,
                            start,
                            end,
                            format!("character {c:?} cannot start a token"),
                        );
                        i = end;
                        return i;
                    }
                },
            }
        };
        self.pending.push_back(Lexeme::Token(RawToken {
            kind,
            span: Span::new(src.id, start, i),
            starts_line: self.starts_line,
        }));
        self.starts_line = false;
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lexed(text: &str) -> (Vec<RawToken>, Diagnostics) {
        let src = SourceFile::new(0, "t.va", text.to_string());
        let mut diagnostics = Diagnostics::new();
        let tokens = lex(&src, &mut diagnostics);
        (tokens, diagnostics)
    }

    fn kinds(text: &str) -> Vec<TokenKind> {
        let (tokens, diagnostics) = lexed(text);
        assert!(diagnostics.is_empty(), "{diagnostics}");
        tokens.into_iter().map(|t| t.kind).collect()
    }

    fn errors(text: &str) -> Vec<String> {
        lexed(text).1.iter().map(ToString::to_string).collect()
    }

    /// The tokens of `text`, whether or not it also has diagnostics.
    fn tokens_despite_errors(text: &str) -> Vec<TokenKind> {
        lexed(text).0.into_iter().map(|t| t.kind).collect()
    }

    fn id(name: &str) -> TokenKind {
        TokenKind::Ident(name.to_string())
    }

    fn p(spelling: &'static str) -> TokenKind {
        TokenKind::Punct(spelling)
    }

    fn n(name: &str) -> TokenKind {
        TokenKind::Macro(name.to_string())
    }

    #[test]
    fn splits_a_module_into_tokens() {
        assert_eq!(
            kinds("module m (a, b);\n  analog V(a, b) <+ 1.5 * vdd;\nendmodule\n"),
            vec![
                TokenKind::Keyword("module"),
                id("m"),
                p("("),
                id("a"),
                p(","),
                id("b"),
                p(")"),
                p(";"),
                TokenKind::Keyword("analog"),
                id("V"),
                p("("),
                id("a"),
                p(","),
                id("b"),
                p(")"),
                p("<+"),
                TokenKind::Real("1.5".into()),
                p("*"),
                id("vdd"),
                p(";"),
                TokenKind::Keyword("endmodule"),
            ]
        );
    }

    #[test]
    fn identifiers_are_case_sensitive_and_keywords_are_lowercase() {
        assert_eq!(
            kinds("ddt DDT module1 Module vdd n$657 _bus3"),
            vec![
                TokenKind::Keyword("ddt"),
                id("DDT"),
                id("module1"),
                id("Module"),
                id("vdd"),
                id("n$657"),
                id("_bus3"),
            ]
        );
    }

    #[test]
    fn real_numbers_in_decimal_scientific_and_scaled_notation() {
        let reals = |text: &str| -> Vec<f64> {
            kinds(text)
                .into_iter()
                .map(|kind| match kind {
                    TokenKind::Real(text) => real_value(&text),
                    other => panic!("{other:?}"),
                })
                .collect()
        };
        assert_eq!(
            reals("1.2 0.1 2394.26331 1.2E12 1.30e-2 0.1e-0 23E10 29E-2 236.123_763_e-12"),
            [
                1.2,
                0.1,
                2394.26331,
                1.2e12,
                1.30e-2,
                0.1,
                23e10,
                29e-2,
                236.123_763_e-12
            ]
        );
        for (read, expected) in reals("1.3u 7k 24.7K 2T 3G 4M 5m 6n 7p 8f 9a")
            .into_iter()
            .zip([
                1.3e-6, 7e3, 24.7e3, 2e12, 3e9, 4e6, 5e-3, 6e-9, 7e-12, 8e-15, 9e-18,
            ])
        {
            assert!(
                (read - expected).abs() <= 1e-12 * expected.abs(),
                "{read} vs {expected}"
            );
        }
        assert_eq!(
            kinds("27_195_000 659"),
            vec![
                TokenKind::Integer("27_195_000".into()),
                TokenKind::Integer("659".into())
            ]
        );
    }

    /// Reads a lexed real as the LRM does: underscores ignored, a scale
    /// factor from Table 2-1.
    fn real_value(text: &str) -> f64 {
        super::real_value(text).unwrap()
    }

    #[test]
    fn a_real_number_needs_a_digit_on_each_side_of_the_point() {
        for text in [".12", "9.", "4.E3", ".2e-7", ".1p", "34.M"] {
            assert!(
                errors(text)
                    .iter()
                    .all(|e| e.contains("error[malformed_number]")),
                "{text}: {:?}",
                errors(text)
            );
        }
        assert_eq!(
            errors("x = .12;").len(),
            1,
            "the digits after the point are lexed on their own"
        );
        assert_eq!(
            tokens_despite_errors("9."),
            vec![TokenKind::Integer("9".into())]
        );
    }

    #[test]
    fn based_constants() {
        let based = |base: Base, signed: bool, digits: &str| TokenKind::Based {
            base,
            signed,
            digits: digits.to_string(),
        };
        assert_eq!(kinds("'h 837FF"), vec![based(Base::Hex, false, "837FF")]);
        assert_eq!(kinds("'D 3"), vec![based(Base::Decimal, false, "3")]);
        assert_eq!(
            kinds("4'b1001"),
            vec![
                TokenKind::Integer("4".into()),
                based(Base::Binary, false, "1001")
            ]
        );
        assert_eq!(
            kinds("3'b01x"),
            vec![
                TokenKind::Integer("3".into()),
                based(Base::Binary, false, "01x")
            ]
        );
        assert_eq!(
            kinds("12'hx"),
            vec![
                TokenKind::Integer("12".into()),
                based(Base::Hex, false, "x")
            ]
        );
        assert_eq!(
            kinds("16'hz"),
            vec![
                TokenKind::Integer("16".into()),
                based(Base::Hex, false, "z")
            ]
        );
        assert_eq!(kinds("'o7460"), vec![based(Base::Octal, false, "7460")]);
        assert_eq!(
            kinds("4'shf"),
            vec![TokenKind::Integer("4".into()), based(Base::Hex, true, "f")]
        );
        assert_eq!(
            kinds("16'sd?"),
            vec![
                TokenKind::Integer("16".into()),
                based(Base::Decimal, true, "?")
            ]
        );
        assert_eq!(kinds("'dx"), vec![based(Base::Decimal, false, "x")]);
        assert_eq!(
            kinds("32 'h 12ab_f001"),
            vec![
                TokenKind::Integer("32".into()),
                based(Base::Hex, false, "12ab_f001")
            ]
        );
        assert_eq!(
            kinds("-8 'd 6"),
            vec![
                p("-"),
                TokenKind::Integer("8".into()),
                based(Base::Decimal, false, "6")
            ]
        );
    }

    #[test]
    fn malformed_based_constants_are_diagnostics() {
        for text in ["'b012", "'o78", "'d3x", "'dxx", "'x", "8'd;", "'h"] {
            let found = errors(text);
            assert_eq!(found.len(), 1, "{text}: {found:?}");
            assert!(
                found[0].contains("error[malformed_number]"),
                "{text}: {}",
                found[0]
            );
        }
        assert_eq!(
            tokens_despite_errors("'b012;"),
            vec![p(";")],
            "the whole malformed constant is consumed"
        );
        assert_eq!(
            tokens_despite_errors("'d3x + 1"),
            vec![p("+"), TokenKind::Integer("1".into())]
        );
    }

    #[test]
    fn a_scale_factor_or_exponent_ends_the_number() {
        assert_eq!(kinds("10ns"), vec![TokenKind::Real("10n".into()), id("s")]);
        assert_eq!(kinds("2e"), vec![TokenKind::Integer("2".into()), id("e")]);
        assert_eq!(
            kinds("1e+"),
            vec![TokenKind::Integer("1".into()), id("e"), p("+")]
        );
        assert_eq!(kinds("#5u"), vec![p("#"), TokenKind::Real("5u".into())]);
    }

    #[test]
    fn strings_resolve_the_escapes_of_the_lrm() {
        let string = |text: &str| match kinds(text).as_slice() {
            [TokenKind::String(value)] => value.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(string("\"a\\nb\""), "a\nb");
        assert_eq!(string("\"a\\tb\""), "a\tb");
        assert_eq!(string("\"a\\\\b\""), "a\\b");
        assert_eq!(string("\"a\\\"b\""), "a\"b");
        assert_eq!(string("\"\\101\\102\""), "AB");
        assert_eq!(string("\"\\1\""), "\u{1}");
        assert_eq!(string("\"\\1018\""), "A8");
        assert_eq!(string("\"\\q\""), "q");
        assert_eq!(string("\"µ\""), "µ");
        assert_eq!(string("\"\""), "");
        assert_eq!(
            errors("\"a\\400\""),
            vec!["t.va:1:4: error[invalid_escape]: octal escape above \\377 in a string"]
        );
    }

    #[test]
    fn a_string_ends_with_its_line() {
        assert_eq!(
            errors("\"abc\ndef\""),
            vec![
                "t.va:1:1: error[unterminated_string]: string without a closing quote on the same line",
                "t.va:2:4: error[unterminated_string]: string without a closing quote on the same line",
            ]
        );
        let (tokens, _) = lexed("\"abc\ndef\"");
        assert_eq!(tokens[0].kind, TokenKind::String("abc".into()));
        assert_eq!(tokens[1].span, Span::new(0, 5, 8), "the next line is lexed");
        assert_eq!(errors("\"abc").len(), 1);
        assert_eq!(errors("\"abc\\").len(), 1);
    }

    #[test]
    fn comments_are_dropped_and_do_not_nest() {
        assert_eq!(
            kinds("// line\na /* block\n block */ b // /* stays a comment\n/* // stays a comment */ c"),
            vec![id("a"), id("b"), id("c")]
        );
        assert_eq!(
            errors("a /* never closed"),
            vec!["t.va:1:3: error[unterminated_comment]: block comment without a closing */"]
        );
    }

    #[test]
    fn a_backslash_joins_lines_for_the_directive_that_follows() {
        let (tokens, _) = lexed("`define X 1 \\\n + 2\\\r\n + 3 /* a\n comment */ + 4\nfoo");
        let starts: Vec<bool> = tokens.iter().map(|t| t.starts_line).collect();
        assert_eq!(
            starts,
            vec![false; 7]
                .into_iter()
                .chain([true, false, true])
                .collect::<Vec<bool>>()
        );
        assert_eq!(tokens.last().unwrap().kind, id("foo"));
    }

    #[test]
    fn only_emitting_a_token_consumes_a_pending_line_break() {
        for (text, expected) in [
            ("a\n$ \\ ` ' € b c", [false, true, false]),
            ("a 'b\n102 b c", [false, true, false]),
            ("a\\\n$ b c", [false, false, false]),
        ] {
            let (tokens, diagnostics) = lexed(text);
            assert!(!diagnostics.is_empty());
            let starts: Vec<_> = tokens.iter().map(|token| token.starts_line).collect();
            assert_eq!(starts, expected, "{text:?}");
        }
    }

    #[test]
    fn escaped_identifiers_end_at_white_space() {
        assert_eq!(
            kinds("\\busa+index \\-clock \\a*(b+c) \\{a,b} x"),
            vec![
                TokenKind::EscapedIdent("busa+index".into()),
                TokenKind::EscapedIdent("-clock".into()),
                TokenKind::EscapedIdent("a*(b+c)".into()),
                TokenKind::EscapedIdent("{a,b}".into()),
                id("x"),
            ]
        );
        let (tokens, _) = lexed("\\cpu3 x");
        assert_eq!(tokens[0].span, Span::new(0, 0, 5));
        assert_eq!(
            errors("\\ x"),
            vec!["t.va:1:1: error[invalid_identifier]: an escaped identifier needs characters after its backslash"]
        );
        assert_eq!(
            kinds("\\module + 1"),
            vec![
                TokenKind::EscapedIdent("module".into()),
                p("+"),
                TokenKind::Integer("1".into())
            ]
        );
    }

    #[test]
    fn system_names_start_with_a_dollar() {
        assert_eq!(
            kinds("$display(\"x\"); V = $temperature + $mfactor / $x_1$;"),
            vec![
                TokenKind::SystemIdent("$display".into()),
                p("("),
                TokenKind::String("x".into()),
                p(")"),
                p(";"),
                id("V"),
                p("="),
                TokenKind::SystemIdent("$temperature".into()),
                p("+"),
                TokenKind::SystemIdent("$mfactor".into()),
                p("/"),
                TokenKind::SystemIdent("$x_1$".into()),
                p(";"),
            ]
        );
        assert_eq!(
            errors("a $ b"),
            vec!["t.va:1:3: error[unexpected_char]: the $ character must start a system task or function name"]
        );
    }

    #[test]
    fn a_backtick_starts_a_directive_or_a_macro_usage() {
        assert_eq!(
            kinds("`define WORDSIZE 8\n`WORDSIZE"),
            vec![
                n("define"),
                id("WORDSIZE"),
                TokenKind::Integer("8".into()),
                n("WORDSIZE")
            ]
        );
        assert_eq!(
            kinds(
                "`\" ``
"
            ),
            vec![TokenKind::MacroQuote, TokenKind::MacroPaste]
        );
        assert_eq!(
            errors("` x"),
            vec!["t.va:1:1: error[unexpected_char]: the ` character must be followed by a compiler directive or a macro name"]
        );
        assert_eq!(errors("`1").len(), 1);
    }

    #[test]
    fn operators_take_the_longest_match() {
        let spellings = |text: &str| -> Vec<&'static str> {
            kinds(text)
                .into_iter()
                .map(|kind| match kind {
                    TokenKind::Punct(spelling) => spelling,
                    other => panic!("{other:?}"),
                })
                .collect()
        };
        assert_eq!(spellings("<<<= >>>="), ["<<<=", ">>>="]);
        assert_eq!(
            spellings("<<< >>> === !== <<= >>="),
            ["<<<", ">>>", "===", "!==", "<<=", ">>="]
        );
        assert_eq!(
            spellings("** == != && || << >> <= >= <+"),
            ["**", "==", "!=", "&&", "||", "<<", ">>", "<=", ">=", "<+"]
        );
        assert_eq!(
            spellings("~& ~| ~^ ^~ += -= *= /= %= &= |= ^="),
            ["~&", "~|", "~^", "^~", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^="]
        );
        assert_eq!(
            spellings("= ? : ; [ ] { , } @ ( ) # . >="),
            ["=", "?", ":", ";", "[", "]", "{", ",", "}", "@", "(", ")", "#", ".", ">="]
        );
        assert_eq!(
            spellings("=>"),
            ["=", ">"],
            "`->` and `=>` are not operators of this LRM"
        );
    }

    #[test]
    fn attribute_delimiters_are_tokens_of_their_own() {
        assert_eq!(
            kinds("(* full_case=1, parallel_case *) module m;"),
            vec![
                p("(*"),
                id("full_case"),
                p("="),
                TokenKind::Integer("1".into()),
                p(","),
                id("parallel_case"),
                p("*)"),
                TokenKind::Keyword("module"),
                id("m"),
                p(";")
            ]
        );
        assert_eq!(
            kinds("a = b*(c) * (d);"),
            vec![
                id("a"),
                p("="),
                id("b"),
                p("*"),
                p("("),
                id("c"),
                p(")"),
                p("*"),
                p("("),
                id("d"),
                p(")"),
                p(";")
            ],
            "a multiplication is not an attribute"
        );
    }

    #[test]
    fn a_character_that_starts_no_token_is_a_diagnostic() {
        assert_eq!(
            errors("a € b"),
            vec!["t.va:1:3: error[unexpected_char]: character '€' cannot start a token"]
        );
        let (tokens, diagnostics) = lexed("a € b");
        assert_eq!(
            tokens.len(),
            2,
            "lexing resumes after the character: {diagnostics}"
        );
    }

    #[test]
    fn crlf_line_endings_are_handled() {
        let (tokens, _) = lexed("a\r\nb\n");
        assert!(tokens[1].starts_line);
        assert_eq!(tokens[1].span, Span::new(0, 3, 4));
    }

    #[test]
    fn token_spans_slice_back_to_their_text() {
        let text = "module m; x = 1.5e-3 + 'h 3F; \\y+ \"a b\" $f1 `M";
        let (tokens, diagnostics) = lexed(text);
        assert!(diagnostics.is_empty(), "{diagnostics}");
        let spelled: Vec<&str> = tokens
            .iter()
            .map(|t| &text[t.span.start as usize..t.span.end as usize])
            .collect();
        assert_eq!(
            spelled,
            [
                "module", "m", ";", "x", "=", "1.5e-3", "+", "'h 3F", ";", "\\y+", "\"a b\"",
                "$f1", "`M"
            ]
        );
    }

    #[test]
    fn describe_names_a_token_for_a_diagnostic() {
        assert_eq!(id("x").describe(), "the identifier 'x'");
        assert_eq!(
            TokenKind::Keyword("module").describe(),
            "the keyword 'module'"
        );
        assert_eq!(p("(").describe(), "'('");
        assert_eq!(TokenKind::Macro("F".into()).describe(), "`F");
        assert_eq!(n("include").describe(), "`include");
        assert_eq!(
            TokenKind::Based {
                base: Base::Hex,
                signed: true,
                digits: "f".into()
            }
            .describe(),
            "the based constant 'shf'"
        );
        assert_eq!(
            TokenKind::SystemIdent("$f".into()).describe(),
            "the system name '$f'"
        );
    }
}
