//! The macro preprocessor: the directives, the includes, conditional
//! compilation and macro expansion, over the raw tokens of the lexer.
//!
//! The directives are those the Verilog-AMS language reference manual,
//! version 2.4.0 ([`docs/sources.md`]), lists in clause 10.1. Their text is
//! the crate's own where the LRM refers to IEEE Std 1364-2005, which was not
//! opened; `docs/verilog-a.md` records each rule.
//!
//! The preprocessor is one token pump over a stack of levels: the file being
//! read at the bottom, and above it the text of every macro expansion that
//! is still being read. A token the pump returns is final: its directives
//! are processed and the macros in it are expanded. A function-like macro
//! collects its actual arguments before expanding each one independently.
//! The substituted text goes back on the stack, where the macros it names
//! are expanded in turn. A macro that is named while its own text is being
//! read is a recursion, and is diagnosed.
//!
//! Every token keeps the [`Span`] of the text it was written at. A token
//! read from macro text also carries the [`Invocation`] that put it there,
//! and each invocation the invocation itself was expanded from.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use crate::config::{Config, Define};
use crate::diagnostic::{Diagnostic, DiagnosticKind, Diagnostics};
use crate::files::{normalize_path, FileProvider};
use crate::keywords::keyword;
use crate::lexer::{self, LexError, Lexeme, Lexer, RawToken, TokenKind};
use crate::source::{FileId, Location, SourceMap, Span};

/// The most diagnostics one run collects before it stops.
const MAX_DIAGNOSTICS: usize = 100;

/// The macro the LRM asks every Verilog-AMS implementation to define
/// (clause 10.5).
const VAMS_ENABLE: &str = "__VAMS_ENABLE__";

/// The prefix of macro names the LRM reserves for predefined Verilog-AMS
/// macros (clause 10.4).
const RESERVED_PREFIX: &str = "__VAMS_";

/// What the preprocessor does with a compiler directive it does not
/// implement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectivePolicy {
    /// The directive is dropped: nothing it changes is part of Verilog-A.
    /// One that takes operands (`timescale`, `default_nettype`,
    /// `default_discipline`, `unconnected_drive`, `pragma`) is dropped with
    /// the rest of its line; one that takes none (`celldefine`,
    /// `endcelldefine`, `resetall`, `nounconnected_drive`) removes only
    /// itself, and the tokens after it stay.
    Ignored,
    /// The directive is a diagnostic that names it, and the rest of its
    /// line is dropped.
    Rejected,
}

/// The ignored directives that take no operands: dropping the rest of their
/// line would drop ordinary source.
const OPERANDLESS_DIRECTIVES: [&str; 4] = [
    "celldefine",
    "endcelldefine",
    "nounconnected_drive",
    "resetall",
];

/// Every compiler directive of the LRM (clause 10.1) that the preprocessor
/// meets without implementing it, with its policy and the reason a rejection
/// names. The directives that are implemented are not on this table.
const LRM_DIRECTIVES: &[(&str, DirectivePolicy, &str)] = &[
    (
        "begin_keywords",
        DirectivePolicy::Rejected,
        "the reserved words are those of Annex B",
    ),
    ("celldefine", DirectivePolicy::Ignored, ""),
    ("default_discipline", DirectivePolicy::Ignored, ""),
    ("default_nettype", DirectivePolicy::Ignored, ""),
    (
        "default_transition",
        DirectivePolicy::Rejected,
        "transition filters are outside the subset",
    ),
    (
        "end_keywords",
        DirectivePolicy::Rejected,
        "the reserved words are those of Annex B",
    ),
    ("endcelldefine", DirectivePolicy::Ignored, ""),
    (
        "line",
        DirectivePolicy::Rejected,
        "this preprocessor reports the physical file and line of every token",
    ),
    ("nounconnected_drive", DirectivePolicy::Ignored, ""),
    ("pragma", DirectivePolicy::Ignored, ""),
    ("resetall", DirectivePolicy::Ignored, ""),
    ("timescale", DirectivePolicy::Ignored, ""),
    ("unconnected_drive", DirectivePolicy::Ignored, ""),
];

/// Names other Verilog tools define as compiler directives that clause 10.1
/// of the LRM does not list. Each is rejected by name, as a directive, rather
/// than read as the use of an undefined macro.
const NOT_IN_THE_LRM: &[&str] = &[
    "__FILE__",
    "__LINE__",
    "default_decay_time",
    "default_trireg_strength",
    "delay_mode_distributed",
    "delay_mode_path",
    "delay_mode_unit",
    "delay_mode_zero",
    "undefineall",
];

const NOT_IN_THE_LRM_REASON: &str =
    "it is not a compiler directive of the Verilog-AMS LRM, version 2.4.0";

/// The policy for the compiler directive `name` when the preprocessor meets
/// it without implementing it. A directive that is implemented, and a name
/// that is not a compiler directive, return `None`.
pub fn directive_policy(name: &str) -> Option<DirectivePolicy> {
    if let Some((_, policy, _)) = LRM_DIRECTIVES
        .iter()
        .find(|(directive, _, _)| *directive == name)
    {
        return Some(*policy);
    }
    NOT_IN_THE_LRM
        .contains(&name)
        .then_some(DirectivePolicy::Rejected)
}

/// Why the directive `name` is rejected, as its diagnostic states.
fn rejection(name: &str) -> String {
    match LRM_DIRECTIVES
        .iter()
        .find(|(directive, _, _)| *directive == name)
    {
        Some((_, _, "")) => format!("`{name} is not supported"),
        Some((_, _, reason)) => format!("`{name} is not supported: {reason}"),
        None => format!("`{name} is not supported: {NOT_IN_THE_LRM_REASON}"),
    }
}

/// One use of a macro: its name, where it was written, and the invocation
/// that use was itself expanded from, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub name: String,
    /// The span of the `` `name `` token at the call site.
    pub site: Span,
    /// The invocation of the level the call site was read from.
    pub parent: Option<Arc<Invocation>>,
}

impl Invocation {
    /// This invocation and those it was expanded from, innermost first.
    pub fn chain(&self) -> impl Iterator<Item = &Invocation> {
        std::iter::successors(Some(self), |invocation| invocation.parent.as_deref())
    }
}

/// A token of the stream the preprocessor hands to the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    /// Where the token's text is written: in a file, or in the text of the
    /// macro whose expansion brought it here.
    pub span: Span,
    /// The invocation this token was expanded from, if it came from macro
    /// text.
    pub invocation: Option<Arc<Invocation>>,
}

impl From<RawToken> for Token {
    fn from(raw: RawToken) -> Self {
        Token {
            kind: raw.kind,
            span: raw.span,
            invocation: None,
        }
    }
}

impl Token {
    /// Whether the token is the operator or punctuation `spelling`.
    pub fn is_punct(&self, spelling: &str) -> bool {
        matches!(&self.kind, TokenKind::Punct(found) if *found == spelling)
    }

    /// The invocations this token came from, innermost first: empty for a
    /// token read from a file.
    pub fn invocation_chain(&self) -> impl Iterator<Item = &Invocation> {
        self.invocation
            .as_deref()
            .into_iter()
            .flat_map(Invocation::chain)
    }
}

/// What one run produced: the tokens, and the files they point into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenStream {
    tokens: Vec<Token>,
    sources: SourceMap,
}

impl TokenStream {
    /// The tokens, in the order the parser reads them.
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// The files read: the text of each predefined macro that has text, then
    /// every file in the order it was read, an included file once per
    /// `include.
    pub fn sources(&self) -> &SourceMap {
        &self.sources
    }

    /// The text `token` was read from.
    pub fn text(&self, token: &Token) -> &str {
        self.sources.text(token.span)
    }

    /// The file, 1-based line and 1-based column `token` was written at.
    pub fn location(&self, token: &Token) -> Location {
        self.sources.location(token.span)
    }

    /// The text of every token, separated by one space: the stream as one
    /// line, for tests and diagnostics.
    pub fn spelling(&self) -> String {
        self.tokens
            .iter()
            .map(|token| self.text(token))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A text macro as `define or the configuration left it.
#[derive(Debug, Clone)]
struct MacroDef {
    /// `Some` for a function-like macro: its formal arguments. `None` for
    /// an object-like macro.
    params: Option<Vec<String>>,
    /// Lexical errors stay with the text, so that the conditional state at
    /// an expansion decides whether they are reported.
    body: Vec<InputToken>,
    /// A predefined macro: an `undef of it has no effect (LRM clause 10.4).
    protected: bool,
}

/// One open `ifdef or `ifndef of a file.
struct Frame {
    opening: &'static str,
    directive: Span,
    /// Whether a branch of this conditional has been taken already.
    taken: bool,
    /// Whether the branch being read is kept.
    active: bool,
    else_seen: bool,
}

/// A file being read: its tokens, and the conditionals open in it.
struct FileLevel {
    /// The path the file was read from, normalized.
    path: PathBuf,
    id: FileId,
    lexer: Lexer,
    next: Option<InputToken>,
    frames: Vec<Frame>,
    /// The `ifdef or `ifndef met in skipped text and not yet closed: their
    /// `else, `elsif and `endif belong to them.
    skip_depth: usize,
    /// The `include that read this file, for the note of a diagnostic.
    included_from: Option<Location>,
}

/// The substituted text of one macro expansion being read.
struct MacroLevel {
    invocation: Arc<Invocation>,
    tokens: std::vec::IntoIter<InputToken>,
}

/// A token or pending lexical error with its original logical line boundary.
#[derive(Debug, Clone)]
struct InputToken {
    token: Result<Token, Box<LexError>>,
    starts_line: bool,
}

impl From<Lexeme> for InputToken {
    fn from(lexeme: Lexeme) -> Self {
        let starts_line = lexeme.starts_line();
        let token = match lexeme {
            Lexeme::Token(raw) => Ok(Token::from(raw)),
            Lexeme::Error { error, .. } => Err(error),
        };
        Self { token, starts_line }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputBoundary {
    Stream,
    Level,
    Line,
}

enum Level {
    File(FileLevel),
    Macro(MacroLevel),
    /// One actual argument is a bounded input to the same token pump.
    Argument(std::vec::IntoIter<InputToken>),
}

/// Preprocesses Verilog-A source text.
///
/// A `Preprocessor` is reused for successive runs; each starts from the
/// configured state, the predefined macros included.
pub struct Preprocessor {
    config: Config,
    provider: Box<dyn FileProvider>,
    sources: SourceMap,
    macros: HashMap<String, Rc<MacroDef>>,
    stack: Vec<Level>,
    tokens: Vec<Token>,
    diagnostics: Diagnostics,
    /// Macro expansions whose arguments are being read.
    expanding: usize,
    expansions: usize,
    expanded_tokens: usize,
    total_bytes: usize,
}

impl Preprocessor {
    /// A preprocessor that reads files through `provider`, as `config` sets.
    pub fn new(config: Config, provider: Box<dyn FileProvider>) -> Self {
        Self {
            config,
            provider,
            sources: SourceMap::new(),
            macros: HashMap::new(),
            stack: Vec::new(),
            tokens: Vec::new(),
            diagnostics: Diagnostics::new(),
            expanding: 0,
            expansions: 0,
            expanded_tokens: 0,
            total_bytes: 0,
        }
    }

    /// The configuration this preprocessor runs with.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Preprocesses the file at `path` as the top-level file. A relative
    /// include in it is looked up in its directory, then in the include
    /// paths.
    pub fn preprocess_file(&mut self, path: impl AsRef<Path>) -> Result<TokenStream, Diagnostics> {
        self.start();
        let path = normalize_path(path.as_ref());
        let display = path.display().to_string();
        if let Some(id) = self.load(&path, &display, None, None) {
            self.stack.push(Level::File(FileLevel {
                path,
                id,
                lexer: Lexer::for_preprocessing(MAX_DIAGNOSTICS),
                next: None,
                frames: Vec::new(),
                skip_depth: 0,
                included_from: None,
            }));
        }
        self.run()
    }

    /// Preprocesses `text` as a top-level file named `name`. A relative
    /// include is looked up in the directory of `name`, then in the include paths.
    pub fn preprocess_str(&mut self, name: &str, text: &str) -> Result<TokenStream, Diagnostics> {
        self.start();
        if let Some(id) = self.load(Path::new(name), name, None, Some(text.to_string())) {
            self.stack.push(Level::File(FileLevel {
                path: PathBuf::from(name),
                id,
                lexer: Lexer::for_preprocessing(MAX_DIAGNOSTICS),
                next: None,
                frames: Vec::new(),
                skip_depth: 0,
                included_from: None,
            }));
        }
        self.run()
    }

    /// Brings the preprocessor to the state a run starts from: no file, no
    /// diagnostic, and the predefined macros only.
    fn start(&mut self) {
        self.sources = SourceMap::new();
        self.macros.clear();
        self.stack.clear();
        self.tokens.clear();
        self.diagnostics = Diagnostics::new();
        self.expanding = 0;
        self.expansions = 0;
        self.expanded_tokens = 0;
        self.total_bytes = 0;
        let defines: Vec<Define> = std::iter::once(Define::flag(VAMS_ENABLE))
            .chain(self.config.defines.iter().cloned())
            .collect();
        for define in defines {
            if self.diagnostics_full() {
                break;
            }
            self.predefine(define);
        }
    }

    /// Defines one predefined macro. Its text is lexed from a file of its
    /// own, `<define NAME>`, so a token of it has a position to report.
    fn predefine(&mut self, define: Define) {
        let name = define.name.as_str();
        let is_identifier = name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
        let found = match (keyword(name), is_identifier) {
            (Some(_), _) => format!("the keyword '{name}'"),
            (None, false) => format!("'{name}'"),
            (None, true) => String::new(),
        };
        if !found.is_empty() {
            let id = self.sources.add(format!("<define {name}>"), String::new());
            self.report(
                DiagnosticKind::MalformedMacroDefinition,
                Span::new(id, 0, 0),
                None,
                format!("a predefined macro must be named by an identifier, found {found}"),
            );
            return;
        }
        if name.starts_with(RESERVED_PREFIX) && name != VAMS_ENABLE {
            let id = self.sources.add(format!("<define {name}>"), String::new());
            self.report(
                DiagnosticKind::ReservedMacroName,
                Span::new(id, 0, 0),
                None,
                format!(
                    "macro names beginning with {RESERVED_PREFIX} are reserved by the LRM (clause 10.4)"
                ),
            );
            return;
        }
        let body = if define.value.is_empty() {
            Vec::new()
        } else {
            let id = self.sources.add(format!("<define {name}>"), define.value);
            let mut lexer = Lexer::for_preprocessing(MAX_DIAGNOSTICS);
            let mut tokens = Vec::new();
            while !self.diagnostics_full() {
                match lexer.next(self.sources.file(id), false) {
                    Some(Lexeme::Token(raw)) => tokens.push(InputToken {
                        token: Ok(Token::from(raw)),
                        starts_line: false,
                    }),
                    Some(Lexeme::Error { error, .. }) => {
                        self.record(error.into_diagnostic(self.sources.file(id)));
                    }
                    None => break,
                }
            }
            tokens
        };
        self.macros.insert(
            define.name,
            Rc::new(MacroDef {
                params: None,
                body,
                protected: true,
            }),
        );
    }

    /// Reads the file at `path` for the stack. `site` is where it was named:
    /// an include's file name, or `None` for the top-level file, whose read
    /// errors are reported at its first position. `text` is the content of a
    /// top-level file that is already in memory; otherwise the provider
    /// reads it.
    fn load(
        &mut self,
        path: &Path,
        display: &str,
        site: Option<Span>,
        text: Option<String>,
    ) -> Option<FileId> {
        let limits = self.config.limits;
        let bytes = match text {
            Some(text) => text.into_bytes(),
            None => match self.provider.read(path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    self.report_at(
                        site,
                        display,
                        DiagnosticKind::Io,
                        format!("cannot read {display}: {error}"),
                    );
                    return None;
                }
            },
        };
        let length = bytes.len();
        if length > limits.max_file_bytes {
            self.report_at(
                site,
                display,
                DiagnosticKind::FileTooLarge,
                format!(
                    "{display} is larger than the limit of {} bytes",
                    limits.max_file_bytes
                ),
            );
            return None;
        }
        if self.total_bytes + length > limits.max_total_bytes {
            self.report_at(
                site,
                display,
                DiagnosticKind::FileTooLarge,
                format!(
                    "the files read total more than the limit of {} bytes",
                    limits.max_total_bytes
                ),
            );
            return None;
        }
        self.total_bytes += length;
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => {
                self.report_at(
                    site,
                    display,
                    DiagnosticKind::InvalidUtf8,
                    format!("{display} is not valid UTF-8"),
                );
                return None;
            }
        };
        Some(self.sources.add(display.to_string(), text))
    }

    /// Reports a diagnostic of a file that could not be read: at `site`, or
    /// at the first position of a placeholder for the file when there is
    /// none.
    fn report_at(
        &mut self,
        site: Option<Span>,
        display: &str,
        kind: DiagnosticKind,
        message: String,
    ) {
        let span = site.unwrap_or_else(|| {
            Span::new(self.sources.add(display.to_string(), String::new()), 0, 0)
        });
        self.report(kind, span, None, message);
    }

    /// Reads the stack to its end.
    fn run(&mut self) -> Result<TokenStream, Diagnostics> {
        let mut next = self.next_token();
        while let Some(token) = next.take() {
            match &token.kind {
                TokenKind::Based { digits, .. } if digits.is_empty() => {
                    next = self.next_token();
                    self.read_based_digits(token, &mut next);
                    continue;
                }
                // Before the base is known, a span can include a suffix beyond
                // the decimal token (e.g. the fraction in 1e+3.5 or the dot in 9.).
                TokenKind::Integer(text) | TokenKind::Real(text)
                    if text.len() != (token.span.end - token.span.start) as usize =>
                {
                    self.emit_number_text(token.span, token.invocation);
                }
                _ => self.tokens.push(token),
            }
            next = self.next_token();
        }
        self.stack.clear();
        if self.diagnostics.is_empty() {
            Ok(TokenStream {
                tokens: std::mem::take(&mut self.tokens),
                sources: std::mem::take(&mut self.sources),
            })
        } else {
            Err(std::mem::take(&mut self.diagnostics))
        }
    }

    /// Resolves a based literal's digit field after macro substitution. A
    /// number-like word such as 837FF can span several lexer tokens when it
    /// comes from standalone macro text.
    fn read_based_digits(&mut self, prefix: Token, next: &mut Option<Token>) {
        let Some(first) = next.as_ref().filter(|token| self.digit_bytes(token) > 0) else {
            self.report_token(
                DiagnosticKind::MalformedNumber,
                &prefix,
                "a based constant needs at least one digit after its base",
            );
            return;
        };
        let origin = first.invocation.clone();
        let mut value_span = first.span;
        let mut tail = None;
        while let Some(token) = next.take() {
            let length = self.digit_bytes(&token);
            value_span.end = token.span.start + length as u32;
            *next = self.next_token();
            if value_span.end < token.span.end {
                tail = Some(Span {
                    start: value_span.end,
                    ..token.span
                });
                break;
            }
            if !next.as_ref().is_some_and(|following| {
                following.span.file == value_span.file
                    && following.span.start == value_span.end
                    && following.invocation == origin
                    && self.digit_bytes(following) > 0
            }) {
                break;
            }
        }
        self.emit_based_value(prefix, value_span, origin.clone());
        if let Some(mut span) = tail {
            // The sign in 1e+3k belongs to the expression. Its right operand
            // may extend into the next original token (here, the scale factor).
            let mut boundary = span.start;
            while let Some(token) = next.as_ref() {
                if token.span.file != span.file
                    || token.span.start != span.end
                    || token.invocation != origin
                {
                    break;
                }
                if boundary < span.end {
                    boundary =
                        Lexer::token_boundary(self.sources.file(span.file), boundary, span.end);
                }
                if boundary == span.end {
                    break;
                }
                span.end = token.span.end;
                *next = self.next_token();
            }
            self.emit_number_text(span, origin);
        }
    }

    fn emit_based_value(
        &mut self,
        mut prefix: Token,
        value_span: Span,
        origin: Option<Arc<Invocation>>,
    ) {
        let TokenKind::Based { base, digits, .. } = &mut prefix.kind else {
            unreachable!("only called on a based prefix");
        };
        let value = self.sources.text(value_span);
        if let Some((range, message)) = lexer::invalid_based_digits(*base, value) {
            let at = value_span.start as usize;
            self.report(
                DiagnosticKind::MalformedNumber,
                Span::new(value_span.file, at + range.start, at + range.end),
                origin.as_deref().or(prefix.invocation.as_deref()),
                message,
            );
            return;
        }
        *digits = value.to_owned();
        // A source span can cover the whole literal only when the spelling
        // is contiguous in the original text, apart from white space.
        if prefix.span.file == value_span.file
            && prefix.invocation == origin
            && prefix.span.end <= value_span.start
            && self
                .sources
                .text(Span {
                    file: value_span.file,
                    start: prefix.span.end,
                    end: value_span.start,
                })
                .chars()
                .all(char::is_whitespace)
        {
            prefix.span.end = value_span.end;
        } else {
            prefix.span = value_span;
            prefix.invocation = origin.or(prefix.invocation.take());
        }
        self.tokens.push(prefix);
    }

    fn emit_number_text(&mut self, span: Span, invocation: Option<Arc<Invocation>>) {
        let source = self.sources.file(span.file);
        for lexeme in Lexer::within(source, span) {
            match lexeme {
                Lexeme::Token(raw) => self.tokens.push(Token {
                    invocation: invocation.clone(),
                    ..Token::from(raw)
                }),
                Lexeme::Error { error, .. } if self.diagnostics.len() < MAX_DIAGNOSTICS => {
                    self.diagnostics.push(error.into_diagnostic(source));
                }
                Lexeme::Error { .. } => {}
            }
        }
    }

    fn digit_bytes(&self, token: &Token) -> usize {
        self.sources
            .text(token.span)
            .bytes()
            .take_while(|&byte| lexer::is_based_digit_text(byte))
            .count()
    }

    /// The next token of the stream, after the directives in it are
    /// processed and the macros in it are expanded. `None` at the end of
    /// the top-level file or the actual argument being expanded.
    fn next_token(&mut self) -> Option<Token> {
        loop {
            if !self.prepare_token(InputBoundary::Stream) {
                return None;
            }
            let token = self.take_input()?.token.ok()?;
            if self.skipping() {
                self.skipped(token);
                continue;
            }
            if let TokenKind::Macro(name) = &token.kind {
                let name = name.clone();
                self.directive(name, token);
                continue;
            }
            match &token.kind {
                TokenKind::MacroQuote => {
                    self.report_token(
                        DiagnosticKind::UnsupportedMacroConstruct,
                        &token,
                        "`\" (a string in macro text) is not supported",
                    );
                    self.skip_macro_string();
                }
                TokenKind::MacroPaste => self.report_token(
                    DiagnosticKind::UnsupportedMacroConstruct,
                    &token,
                    "`` (token pasting in macro text) is not supported",
                ),
                _ => return Some(token),
            }
        }
    }

    /// Prepares the next unexpanded token or lexical error. Argument collection
    /// keeps both in source order until expansion selects the active branches.
    fn prepare_input(&mut self, boundary: InputBoundary) -> bool {
        while !self.diagnostics_full() {
            let on_line = boundary == InputBoundary::Line;
            let starts_line = match self.stack.last_mut() {
                Some(Level::File(file)) => {
                    if file.next.is_none() {
                        file.next = file
                            .lexer
                            .next(self.sources.file(file.id), on_line)
                            .map(Into::into);
                    }
                    file.next.as_ref().map(|input| input.starts_line)
                }
                Some(Level::Argument(tokens)) => {
                    tokens.as_slice().first().map(|input| input.starts_line)
                }
                Some(Level::Macro(level)) => level
                    .tokens
                    .as_slice()
                    .first()
                    .map(|input| input.starts_line),
                None => return false,
            };
            if let Some(starts_line) = starts_line {
                return !(on_line && starts_line);
            }
            if boundary != InputBoundary::Stream {
                return false;
            }
            match self.stack.last() {
                Some(Level::File(_)) => self.end_file(),
                Some(Level::Macro(_)) => {
                    self.stack.pop();
                }
                Some(Level::Argument(_)) | None => return false,
            }
        }
        false
    }

    /// Reports errors according to the conditional state at the point of use.
    fn prepare_token(&mut self, boundary: InputBoundary) -> bool {
        while self.prepare_input(boundary) {
            if self.peek().is_some() {
                return true;
            }
            if let Some(InputToken {
                token: Err(error), ..
            }) = self.take_input()
            {
                if !self.skipping() || error.kind == DiagnosticKind::UnterminatedComment {
                    self.record_lex_error(*error);
                }
            }
        }
        false
    }

    fn record_lex_error(&mut self, error: LexError) {
        let source = self.sources.file(error.span.file);
        self.record(error.into_diagnostic(source));
    }

    fn peek(&self) -> Option<&Token> {
        match self.stack.last()? {
            Level::File(file) => file.next.as_ref()?.token.as_ref().ok(),
            Level::Macro(level) => level.tokens.as_slice().first()?.token.as_ref().ok(),
            Level::Argument(tokens) => tokens.as_slice().first()?.token.as_ref().ok(),
        }
    }

    fn take_input(&mut self) -> Option<InputToken> {
        match self.stack.last_mut()? {
            Level::File(file) => file.next.take(),
            Level::Macro(level) => level.tokens.next(),
            Level::Argument(tokens) => tokens.next(),
        }
    }

    /// The next token of the logical line being read, or `None` once
    /// the line is over: the operand of a directive cannot be on the next line.
    fn next_on_line(&mut self) -> Option<Token> {
        if !self.prepare_token(InputBoundary::Line) {
            return None;
        }
        self.take_input()?.token.ok()
    }

    /// Drops the rest of a `" string of macro text, up to its closing `"`,
    /// once the opening one is reported.
    fn skip_macro_string(&mut self) {
        while self.prepare_token(InputBoundary::Level) {
            let closing = self
                .peek()
                .is_some_and(|next| next.kind == TokenKind::MacroQuote);
            self.take_input();
            if closing {
                break;
            }
        }
    }

    /// The rest of the logical line the level on top of the stack is
    /// reading: up to the first token of a line, or the end of macro text.
    fn rest_of_line(&mut self) -> Vec<Token> {
        let mut rest = Vec::new();
        while let Some(token) = self.next_on_line() {
            rest.push(token);
        }
        rest
    }

    /// Drops the rest of the logical line: what the preprocessor does with a
    /// directive it does not pass on. Macro text is one logical line, so
    /// the rest of it goes first.
    fn skip_rest_of_line(&mut self) {
        while matches!(self.stack.last(), Some(Level::Macro(_))) {
            self.stack.pop();
        }
        self.rest_of_line();
    }

    /// Whether the branch being read is skipped.
    fn skipping(&self) -> bool {
        self.file_level()
            .and_then(|file| file.frames.last())
            .is_some_and(|frame| !frame.active)
    }

    /// The file being read: the lowest file below any macro text on the
    /// stack, which owns the open conditionals.
    fn file_level(&self) -> Option<&FileLevel> {
        self.stack.iter().rev().find_map(|level| match level {
            Level::File(file) => Some(file),
            Level::Macro(_) | Level::Argument(_) => None,
        })
    }

    /// The conditionals open in the file being read.
    fn frames(&mut self) -> &mut Vec<Frame> {
        let found = self.stack.iter_mut().rev().find_map(|level| match level {
            Level::File(file) => Some(&mut file.frames),
            Level::Macro(_) | Level::Argument(_) => None,
        });
        found.expect("the bottom of the stack is a file")
    }

    fn skip_depth(&self) -> usize {
        self.file_level().map_or(0, |file| file.skip_depth)
    }

    fn change_skip_depth(&mut self, delta: isize) {
        if let Some(Level::File(file)) = self
            .stack
            .iter_mut()
            .rev()
            .find(|level| matches!(level, Level::File(_)))
        {
            file.skip_depth = (file.skip_depth as isize + delta) as usize;
        }
    }

    /// Closes a file: a conditional left open in it is a diagnostic, with a
    /// note naming the include that read the file.
    fn end_file(&mut self) {
        let Some(Level::File(file)) = self.stack.pop() else {
            return;
        };
        for frame in file.frames {
            if self.diagnostics_full() {
                break;
            }
            let mut notes = Vec::new();
            if let Some(included_from) = &file.included_from {
                notes.push(format!("included from {included_from}"));
            }
            self.record(
                Diagnostic::new(
                    DiagnosticKind::UnterminatedIfdef,
                    frame.directive,
                    self.sources.location(frame.directive),
                    format!(
                        "`{} has no matching `endif before the end of the file",
                        frame.opening
                    ),
                )
                .with_notes(notes),
            );
        }
    }

    /// Acts on the compiler directive or macro usage `` `name `` read as
    /// `directive`.
    fn directive(&mut self, name: String, directive: Token) {
        match name.as_str() {
            "ifdef" => self.begin_conditional(directive, "ifdef"),
            "ifndef" => self.begin_conditional(directive, "ifndef"),
            "else" => self.else_branch(directive),
            "elsif" => self.elsif_branch(directive),
            "endif" => self.end_conditional(directive),
            "define" => self.define(directive),
            "undef" => self.undef(directive),
            "include" => self.include(directive),
            other => match directive_policy(other) {
                Some(policy) => self.foreign_directive(other, directive, policy),
                None => self.use_macro(other.to_string(), directive),
            },
        }
    }

    /// A token met in a skipped branch. Only the conditionals matter: the
    /// rest is dropped unread.
    fn skipped(&mut self, token: Token) {
        let TokenKind::Macro(name) = &token.kind else {
            return;
        };
        match name.as_str() {
            "ifdef" | "ifndef" => self.change_skip_depth(1),
            "endif" => {
                if self.skip_depth() == 0 {
                    self.frames().pop();
                } else {
                    self.change_skip_depth(-1);
                }
            }
            "else" => self.else_branch(token),
            "elsif" => self.elsif_branch(token),
            // The text of a skipped `define is not read, so an `endif in it
            // does not close the branch.
            "define" => self.skip_rest_of_line(),
            _ => {}
        }
    }

    /// `` `ifdef `` or `` `ifndef name ``: opens a conditional and skips its
    /// text when the branch is not taken.
    fn begin_conditional(&mut self, directive: Token, opening: &'static str) {
        let Some(name) = self.read_macro_name(&directive, opening) else {
            return;
        };
        let active = if opening == "ifdef" {
            self.defined(&name)
        } else {
            !self.defined(&name)
        };
        self.frames().push(Frame {
            opening,
            directive: directive.span,
            taken: active,
            active,
            else_seen: false,
        });
    }

    /// `` `else ``: makes the second branch live when no branch was taken.
    fn else_branch(&mut self, token: Token) {
        if self.skip_depth() > 0 {
            return;
        }
        let state = self.frames().last_mut().map(|frame| {
            if frame.else_seen {
                Err((frame.opening, frame.directive))
            } else {
                frame.else_seen = true;
                frame.active = !frame.taken;
                Ok(())
            }
        });
        match state {
            Some(Ok(())) => {}
            None => self.report_token(
                DiagnosticKind::StrayElse,
                &token,
                "`else without a matching `ifdef or `ifndef",
            ),
            Some(Err((opening, directive))) => {
                let at = self.location(directive);
                self.report_token(
                    DiagnosticKind::StrayElse,
                    &token,
                    format!("a second `else for the `{opening} at {at}"),
                )
            }
        }
    }

    /// `` `elsif name ``: makes its branch live when no earlier branch was
    /// taken and `name` is defined.
    fn elsif_branch(&mut self, token: Token) {
        if self.skip_depth() > 0 {
            return;
        }
        let state = self
            .frames()
            .last()
            .map(|frame| (frame.taken, frame.else_seen, frame.opening, frame.directive));
        let Some((taken, else_seen, opening, directive)) = state else {
            self.report_token(
                DiagnosticKind::StrayElsif,
                &token,
                "`elsif without a matching `ifdef or `ifndef",
            );
            return;
        };
        if else_seen {
            let at = self.location(directive);
            self.report_token(
                DiagnosticKind::StrayElsif,
                &token,
                format!("an `elsif after the `else of the `{opening} at {at}"),
            );
            return;
        }
        let Some(name) = self.read_macro_name(&token, "elsif") else {
            return;
        };
        let active = !taken && self.defined(&name);
        if let Some(frame) = self.frames().last_mut() {
            frame.active = active;
            frame.taken |= active;
        }
    }

    /// `` `endif ``: closes the innermost conditional.
    fn end_conditional(&mut self, token: Token) {
        if self.frames().pop().is_none() {
            self.report_token(
                DiagnosticKind::StrayEndif,
                &token,
                "`endif without a matching `ifdef or `ifndef",
            );
        }
    }

    /// The identifier that follows the directive `name`, or a diagnostic.
    fn read_macro_name(&mut self, directive: &Token, name: &str) -> Option<String> {
        let found = self.next_on_line();
        match found.as_ref().map(|token| &token.kind) {
            Some(TokenKind::Ident(name)) => Some(name.clone()),
            Some(found) => {
                self.report_token(
                    DiagnosticKind::MalformedDirective,
                    directive,
                    format!("`{name} needs a macro name, found {}", found.describe()),
                );
                None
            }
            None => {
                self.report_token(
                    DiagnosticKind::MalformedDirective,
                    directive,
                    format!("`{name} needs a macro name"),
                );
                None
            }
        }
    }

    /// `` `undef name ``.
    fn undef(&mut self, directive: Token) {
        if let Some(name) = self.read_macro_name(&directive, "undef") {
            if self.macros.get(&name).is_some_and(|def| !def.protected) {
                self.macros.remove(&name);
            }
        }
    }

    /// `` `define name [ ( parameters ) ] text ``: reads the macro from the
    /// rest of the logical line and replaces any earlier macro of that name.
    fn define(&mut self, directive: Token) {
        if let Some(invocation) = &directive.invocation {
            let message = format!(
                "a `define cannot appear in macro text: expanded from `{}`",
                invocation.name
            );
            self.report_token(DiagnosticKind::DirectiveInMacroText, &directive, message);
            self.skip_rest_of_line();
            return;
        }
        let name_token = self.next_on_line();
        let name = match name_token.as_ref().map(|token| &token.kind) {
            Some(TokenKind::Ident(name)) => Some(name.clone()),
            _ => None,
        };
        let Some(name) = name else {
            let message = match &name_token {
                Some(token) => format!(
                    "`define needs an identifier as its name, found {}",
                    token.kind.describe()
                ),
                None => "`define needs a macro name".to_string(),
            };
            self.report_token(DiagnosticKind::MalformedDirective, &directive, message);
            self.skip_rest_of_line();
            return;
        };
        let name_span = name_token.map_or(directive.span, |token| token.span);
        if name.starts_with(RESERVED_PREFIX) {
            self.report(
                DiagnosticKind::ReservedMacroName,
                name_span,
                None,
                format!(
                    "macro names beginning with {RESERVED_PREFIX} are reserved by the LRM (clause 10.4)"
                ),
            );
            self.skip_rest_of_line();
            return;
        }
        // A parameter list follows the name with no space or comment between.
        let adjacent_parenthesis = self.prepare_input(InputBoundary::Line)
            && self.peek().is_some_and(|token| {
                token.is_punct("(")
                    && token.span.file == name_span.file
                    && token.span.start == name_span.end
            });
        let params = if adjacent_parenthesis {
            match self.read_parameters(&name, name_span) {
                Some(params) => Some(params),
                None => {
                    self.skip_rest_of_line();
                    return;
                }
            }
        } else {
            None
        };
        let body = self.read_body();
        let protected = self.macros.get(&name).is_some_and(|def| def.protected);
        self.macros.insert(
            name,
            Rc::new(MacroDef {
                params,
                body,
                protected,
            }),
        );
    }

    /// The text of a `define: the rest of its logical line, with the lexical
    /// errors in it still pending.
    fn read_body(&mut self) -> Vec<InputToken> {
        let mut body = Vec::new();
        while self.prepare_input(InputBoundary::Line) {
            let Some(mut input) = self.take_input() else {
                break;
            };
            // Macro text is one logical line, whatever its source lines were.
            input.starts_line = false;
            match input.token {
                // It consumes the rest of the file, expanded or not.
                Err(error) if error.kind == DiagnosticKind::UnterminatedComment => {
                    self.record_lex_error(*error);
                }
                token => body.push(InputToken { token, ..input }),
            }
        }
        body
    }

    /// The formal arguments of a function-like macro, between the `(` the
    /// name touches and its `)`. A formal argument is any word: the models
    /// name them `min` and `max`, which are reserved words.
    fn read_parameters(&mut self, name: &str, name_span: Span) -> Option<Vec<String>> {
        self.take_input();
        let mut params = Vec::new();
        loop {
            let found = self.next_on_line();
            match found.as_ref().map(|token| &token.kind) {
                Some(TokenKind::Punct(")")) if params.is_empty() => return Some(params),
                Some(kind @ (TokenKind::Ident(_) | TokenKind::Keyword(_))) => {
                    let param = match kind {
                        TokenKind::Ident(param) => param.clone(),
                        TokenKind::Keyword(word) => word.to_string(),
                        _ => unreachable!("matched above"),
                    };
                    if params.contains(&param) {
                        self.report(
                            DiagnosticKind::MalformedMacroDefinition,
                            name_span,
                            None,
                            format!("macro `{name} names the parameter '{param}' twice"),
                        );
                    }
                    params.push(param);
                    match self.next_on_line() {
                        Some(token) if token.is_punct(",") => continue,
                        Some(token) if token.is_punct(")") => return Some(params),
                        Some(token) => {
                            self.report(
                                DiagnosticKind::MalformedMacroDefinition,
                                name_span,
                                None,
                                format!(
                                    "the parameters of macro `{name} must be separated by commas, found {}",
                                    token.kind.describe()
                                ),
                            );
                            self.skip_rest_of_line();
                            return None;
                        }
                        None => break,
                    }
                }
                Some(found) => {
                    self.report(
                        DiagnosticKind::MalformedMacroDefinition,
                        name_span,
                        None,
                        format!(
                            "a parameter of macro `{name} must be an identifier, found {}",
                            found.describe()
                        ),
                    );
                    self.skip_rest_of_line();
                    return None;
                }
                None => break,
            }
        }
        self.report(
            DiagnosticKind::MalformedMacroDefinition,
            name_span,
            None,
            format!("the parameter list of macro `{name} has no closing parenthesis"),
        );
        None
    }

    /// `` `include "file" ``: reads the file and pushes it on the stack.
    fn include(&mut self, directive: Token) {
        let found = self.next_on_line();
        let name = match found.as_ref().map(|token| (&token.kind, token.span)) {
            Some((TokenKind::String(name), _)) if !name.is_empty() => name.clone(),
            Some((TokenKind::String(_), span)) => {
                self.report(
                    DiagnosticKind::MalformedDirective,
                    span,
                    None,
                    "`include needs a file name in quotes",
                );
                return;
            }
            Some((found, _)) => {
                self.report_token(
                    DiagnosticKind::MalformedDirective,
                    &directive,
                    format!(
                        "`include needs a file name in quotes, found {}",
                        found.describe()
                    ),
                );
                return;
            }
            None => {
                self.report_token(
                    DiagnosticKind::MalformedDirective,
                    &directive,
                    "`include needs a file name in quotes",
                );
                return;
            }
        };
        let site = found.map(|token| token.span);
        let target = Path::new(&name);
        let (candidates, searched): (Vec<PathBuf>, Vec<String>) = if target.is_absolute() {
            let path = normalize_path(target);
            let parent = path
                .parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default();
            (vec![path], vec![parent])
        } else {
            let directory = self.include_directory(directive.span);
            let mut candidates = vec![normalize_path(&directory.join(target))];
            let mut searched = vec![directory.display().to_string()];
            for path in &self.config.include_paths {
                candidates.push(normalize_path(&path.join(target)));
                searched.push(display_directory(path));
            }
            (candidates, searched)
        };
        let found = candidates
            .iter()
            .find(|candidate| self.provider.exists(candidate))
            .cloned();
        let Some(found) = found else {
            self.report(
                DiagnosticKind::MissingInclude,
                site.unwrap_or(directive.span),
                directive.invocation.as_deref(),
                format!(
                    "cannot find include file \"{name}\" (searched: {})",
                    searched.join(", ")
                ),
            );
            return;
        };
        if let Some(chain) = self.include_chain(&found) {
            self.report(
                DiagnosticKind::IncludeCycle,
                site.unwrap_or(directive.span),
                directive.invocation.as_deref(),
                format!(
                    "`include \"{name}\" is cyclic: {}",
                    chain.join(" includes ")
                ),
            );
            return;
        }
        if self.file_count() > self.config.limits.max_include_depth {
            self.report(
                DiagnosticKind::IncludeTooDeep,
                site.unwrap_or(directive.span),
                directive.invocation.as_deref(),
                format!(
                    "the `include chain is nested deeper than the limit of {}",
                    self.config.limits.max_include_depth
                ),
            );
            return;
        }
        let display = found.display().to_string();
        let included_from = site.map(|span| self.location(span));
        if let Some(id) = self.load(&found, &display, site, None) {
            self.stack.push(Level::File(FileLevel {
                path: found,
                id,
                lexer: Lexer::for_preprocessing(MAX_DIAGNOSTICS),
                next: None,
                frames: Vec::new(),
                skip_depth: 0,
                included_from,
            }));
        }
    }

    /// The files of an include cycle that would return to `path`, in order.
    fn include_chain(&self, path: &Path) -> Option<Vec<String>> {
        let files: Vec<&Path> = self
            .stack
            .iter()
            .filter_map(|level| match level {
                Level::File(file) => Some(file.path.as_path()),
                Level::Macro(_) | Level::Argument(_) => None,
            })
            .collect();
        let first = files.iter().position(|file| *file == path)?;
        Some(
            files[first..]
                .iter()
                .map(|file| file.display().to_string())
                .chain(std::iter::once(path.display().to_string()))
                .collect(),
        )
    }

    /// The directory of the file where the include directive was written,
    /// which may be a macro definition in a file that has already closed.
    fn include_directory(&self, directive: Span) -> PathBuf {
        let path = Path::new(&self.sources.file(directive.file).path);
        path.parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    /// The number of files on the stack, the top-level file included.
    fn file_count(&self) -> usize {
        self.stack
            .iter()
            .filter(|level| matches!(level, Level::File(_)))
            .count()
    }

    /// A directive the preprocessor does not implement: dropped with the
    /// rest of its line, with a diagnostic when the policy rejects it. An
    /// ignored directive that takes no operands removes only itself.
    fn foreign_directive(&mut self, name: &str, directive: Token, policy: DirectivePolicy) {
        if policy == DirectivePolicy::Rejected {
            self.report_token(
                DiagnosticKind::UnsupportedDirective,
                &directive,
                rejection(name),
            );
        }
        if policy == DirectivePolicy::Ignored && OPERANDLESS_DIRECTIVES.contains(&name) {
            return;
        }
        self.skip_rest_of_line();
    }

    /// A macro usage: expands it, or reports why it cannot.
    fn use_macro(&mut self, name: String, call: Token) {
        // Looked up by the formal's own name, the call would silently reach
        // an unrelated macro.
        let formal = call
            .invocation
            .as_ref()
            .and_then(|outer| self.macros.get(&outer.name))
            .and_then(|outer| outer.params.as_ref())
            .is_some_and(|params| params.contains(&name));
        if formal {
            self.report_token(
                DiagnosticKind::UnsupportedMacroConstruct,
                &call,
                format!("`{name} calls a formal argument: a macro name passed as an argument is not supported"),
            );
            return;
        }
        let Some(def) = self.macros.get(&name).cloned() else {
            self.report_token(
                DiagnosticKind::UndefinedMacro,
                &call,
                format!("macro `{name} is not defined"),
            );
            return;
        };
        if self.is_active(&name) {
            self.report_token(
                DiagnosticKind::RecursiveMacro,
                &call,
                format!("recursive expansion of macro `{name}: it is already being expanded"),
            );
            return;
        }
        let limits = self.config.limits;
        if self.macro_depth() + self.expanding >= limits.max_expansion_depth {
            self.report_token(
                DiagnosticKind::ExpansionTooDeep,
                &call,
                format!(
                    "macro calls are nested deeper than the limit of {} in the argument lists of macro `{name}",
                    limits.max_expansion_depth
                ),
            );
            return;
        }
        self.expansions += 1;
        if self.expansions > limits.max_expansions {
            self.report_token(
                DiagnosticKind::ExpansionTooLarge,
                &call,
                format!("more than {} macro expansions", limits.max_expansions),
            );
            return;
        }
        self.expanding += 1;
        let arguments = match &def.params {
            Some(params) => self.read_arguments(&call, &name, params.len()),
            None => Some(Vec::new()),
        };
        self.expanding -= 1;
        let Some(arguments) = arguments else {
            return;
        };
        let invocation = Arc::new(Invocation {
            name,
            site: call.span,
            parent: call.invocation.clone(),
        });
        let body = substitute(&def, &arguments, &invocation, &self.sources);
        self.expanded_tokens += body.len();
        if self.expanded_tokens > limits.max_expanded_tokens {
            self.report_token(
                DiagnosticKind::ExpansionTooLarge,
                &call,
                format!(
                    "macro expansion put more than {} tokens in the stream",
                    limits.max_expanded_tokens
                ),
            );
            return;
        }
        self.stack.push(Level::Macro(MacroLevel {
            invocation,
            tokens: body.into_iter(),
        }));
    }

    /// Whether a macro of that name is defined.
    fn defined(&self, name: &str) -> bool {
        self.macros.contains_key(name)
    }

    /// The macro expansions above the file being read.
    fn macro_levels(&self) -> impl Iterator<Item = &MacroLevel> {
        self.stack
            .iter()
            .rev()
            .take_while(|level| !matches!(level, Level::File(_)))
            .filter_map(|level| match level {
                Level::Macro(macro_level) => Some(macro_level),
                Level::File(_) | Level::Argument(_) => None,
            })
    }

    /// Whether the text of macro `name` is being read above the file.
    fn is_active(&self, name: &str) -> bool {
        self.macro_levels()
            .any(|level| level.invocation.name == name)
    }

    /// How many macro expansions deep the file is being read.
    fn macro_depth(&self) -> usize {
        self.macro_levels().count()
    }

    /// Collects actual arguments before any expansion can change their
    /// separators or delimiters. Each argument is then expanded on its own.
    fn read_arguments(
        &mut self,
        call: &Token,
        name: &str,
        count: usize,
    ) -> Option<Vec<Vec<Token>>> {
        if !self.prepare_token(InputBoundary::Stream)
            || !self.peek().is_some_and(|token| token.is_punct("("))
        {
            self.report_token(
                DiagnosticKind::WrongArgumentCount,
                call,
                format!("macro `{name} takes {count} arguments, but no argument list follows it"),
            );
            return None;
        }
        self.take_input();
        let mut arguments = Vec::new();
        let mut current = Vec::new();
        let mut expected = vec![")"];
        loop {
            if !self.prepare_input(InputBoundary::Stream) {
                self.report_token(
                    DiagnosticKind::UnclosedArgumentList,
                    call,
                    format!("macro `{name} has no closing parenthesis for its argument list"),
                );
                return None;
            }
            let raw = self.take_input().expect("prepared an argument item");
            let token = match raw.token {
                Ok(ref token) => token,
                // An unterminated comment consumes the rest of this file, so
                // the argument may never reach replay.
                Err(error) if error.kind == DiagnosticKind::UnterminatedComment => {
                    self.record_lex_error(*error);
                    continue;
                }
                Err(_) => {
                    current.push(raw);
                    continue;
                }
            };
            match &token.kind {
                TokenKind::Punct("(") => expected.push(")"),
                TokenKind::Punct("[") => expected.push("]"),
                TokenKind::Punct("{") => expected.push("}"),
                TokenKind::Punct("(*") => expected.push("*)"),
                TokenKind::Punct(closer @ (")" | "]" | "}" | "*)")) => {
                    let next = expected.pop().expect("argument list is still open");
                    if *closer != next {
                        self.report_token(
                            DiagnosticKind::MismatchedArgumentDelimiter,
                            token,
                            format!("macro `{name} expected '{next}' in its argument list, found '{closer}'"),
                        );
                        return None;
                    }
                    if expected.is_empty() {
                        arguments.push(current);
                        break;
                    }
                }
                TokenKind::Punct(",") if expected.len() == 1 => {
                    arguments.push(std::mem::take(&mut current));
                    continue;
                }
                _ => {}
            }
            current.push(raw);
        }
        if count == 0 && arguments.len() == 1 && arguments[0].is_empty() {
            arguments.clear();
        }
        if arguments.len() != count {
            self.report_token(
                DiagnosticKind::WrongArgumentCount,
                call,
                format!(
                    "macro `{name} takes {count} arguments, {} given",
                    arguments.len()
                ),
            );
            return None;
        }
        Some(
            arguments
                .into_iter()
                .map(|argument| self.expand_argument(argument))
                .collect(),
        )
    }

    /// Runs the normal expansion pump over one actual argument, without
    /// reading any tokens that follow the argument in the enclosing input.
    fn expand_argument(&mut self, tokens: Vec<InputToken>) -> Vec<Token> {
        let depth = self.stack.len();
        self.stack.push(Level::Argument(tokens.into_iter()));
        let mut expanded = Vec::new();
        while let Some(token) = self.next_token() {
            expanded.push(token);
        }
        self.stack.truncate(depth);
        expanded
    }

    fn location(&self, span: Span) -> Location {
        self.sources.location(span)
    }

    /// Reports a diagnostic at `token`, with a note for each invocation the
    /// token was expanded from.
    fn report_token(&mut self, kind: DiagnosticKind, token: &Token, message: impl Into<String>) {
        self.report(kind, token.span, token.invocation.as_deref(), message);
    }

    fn diagnostics_full(&self) -> bool {
        self.diagnostics.len() >= MAX_DIAGNOSTICS
    }

    fn record(&mut self, diagnostic: Diagnostic) {
        if !self.diagnostics_full() {
            self.diagnostics.push(diagnostic);
        }
    }

    fn report(
        &mut self,
        kind: DiagnosticKind,
        span: Span,
        invocation: Option<&Invocation>,
        message: impl Into<String>,
    ) {
        if self.diagnostics_full() {
            return;
        }
        let mut notes = Vec::new();
        if let Some(invocation) = invocation {
            for (index, outer) in invocation.chain().enumerate() {
                let lead = if index == 0 {
                    "while expanding"
                } else {
                    "expanded from"
                };
                notes.push(format!(
                    "{lead} macro `{} invoked at {}",
                    outer.name,
                    self.sources.location(outer.site)
                ));
            }
        }
        self.record(
            Diagnostic::new(kind, span, self.sources.location(span), message).with_notes(notes),
        );
    }
}

/// How a searched directory is named in a diagnostic: an empty path is the
/// working directory.
fn display_directory(path: &Path) -> String {
    match path.display().to_string() {
        display if display.is_empty() => ".".to_string(),
        display => display,
    }
}

/// The text of a macro with its arguments substituted. A token of the macro
/// text becomes a token of the invocation; an argument's tokens keep the
/// position and the invocation they were read with.
fn substitute(
    def: &MacroDef,
    arguments: &[Vec<Token>],
    invocation: &Arc<Invocation>,
    sources: &SourceMap,
) -> Vec<InputToken> {
    let params = def.params.as_deref().unwrap_or_default();
    let mut out = Vec::with_capacity(def.body.len());
    let mut previous: Option<&Token> = None;
    for input in &def.body {
        let token = match &input.token {
            Ok(token) => token,
            Err(_) => {
                out.push(input.clone());
                previous = None;
                continue;
            }
        };
        let word = match &token.kind {
            TokenKind::Ident(name) => Some(name.as_str()),
            TokenKind::Keyword(word) => Some(*word),
            _ => None,
        };
        // A word touching a number is the rest of that spelling, such as the
        // scale factor of 1e+3k in hex digits, and not a formal argument.
        let suffix = previous.is_some_and(|number| {
            matches!(number.kind, TokenKind::Integer(_) | TokenKind::Real(_))
                && number.span.file == token.span.file
                && number.span.end == token.span.start
                && !sources.text(number.span).ends_with('.')
        });
        previous = Some(token);
        let formal = word.and_then(|word| params.iter().position(|param| param == word));
        if let Some(index) = formal.filter(|_| !suffix) {
            out.extend(arguments[index].iter().cloned().map(|token| InputToken {
                token: Ok(token),
                starts_line: false,
            }));
            continue;
        }
        out.push(InputToken {
            token: Ok(Token {
                kind: token.kind.clone(),
                span: token.span,
                invocation: Some(Arc::clone(invocation)),
            }),
            starts_line: false,
        });
    }
    out
}
