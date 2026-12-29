//! The parser: the token stream becomes a syntax tree.
//!
//! The parser is written from the grammar of the Verilog-AMS language
//! reference manual, version 2.4.0 ([`docs/sources.md`]): Annex A for the
//! shape of each construct, clause 4.2 for the operators and their
//! precedence, clause 3.4 for parameters, their ranges and their aliases,
//! clauses 3.6 and
//! 3.12 for natures, disciplines and branches, and clause 5 for the analog
//! block, its statements and its loops. It accepts the subset [`docs/verilog-a.md`]
//! describes; every other construct of the language is a diagnostic, so
//! nothing the preprocessor produced is dropped without one.
//!
//! The recursive-descent parser reads operators by precedence climbing.
//! The depth of the recursion grows
//! with the nesting of parentheses, calls, unary operators and conditionals
//! in an expression, not with its length; blocks and statements nest in the
//! same counter, which
//! [`Limits::max_nesting_depth`](crate::Limits::max_nesting_depth) limits.
//!
//! That bounds the parser's recursion but not the height of the tree: a
//! chain such as `a + b + c` is read by a loop and built one level higher
//! at each operator, and code that walks, prints, clones, compares or drops
//! an expression recurses once per level.
//! [`Limits::max_expression_depth`](crate::Limits::max_expression_depth)
//! limits that height, so that with the default limits no input can exhaust
//! the stack.
//!
//! After a diagnostic the parser recovers at the boundary of the construct
//! it was reading, the end of the statement, the declaration or the module,
//! and reads on, so that one run reports every problem it can find. A run
//! returns the tree when it has no diagnostic, and every diagnostic when it
//! has any.
//!
//! [`docs/sources.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/sources.md
//! [`docs/verilog-a.md`]: https://github.com/2AMLogic/capsaicin/blob/main/docs/verilog-a.md

use crate::ast::*;
use crate::config::Limits;
use crate::diagnostic::{invocation_notes, Diagnostic, DiagnosticKind, Diagnostics};
use crate::lexer::TokenKind;
use crate::preprocess::{Token, TokenStream, MAX_DIAGNOSTICS};
use crate::source::{SourceMap, Span};

/// The reserved words that name a function (LRM Annex A.8.2 and Tables
/// 4-14, 4-15 and 4-25): the analog operators, the noise functions, the
/// mathematical functions, `analysis`, and the generic access functions
/// `potential` and `flow`. Whether a call is of a function the subset
/// evaluates is left to the stages after the parser; a reserved word can
/// only be a callee, never a value.
const KEYWORD_FUNCTIONS: &[&str] = &[
    "abs",
    "absdelay",
    "ac_stim",
    "acos",
    "acosh",
    "analysis",
    "asin",
    "asinh",
    "atan",
    "atan2",
    "atanh",
    "ceil",
    "cos",
    "cosh",
    "ddt",
    "ddx",
    "exp",
    "floor",
    "flicker_noise",
    "flow",
    "hypot",
    "idt",
    "idtmod",
    "laplace_nd",
    "laplace_np",
    "laplace_zd",
    "laplace_zp",
    "last_crossing",
    "limexp",
    "ln",
    "log",
    "max",
    "min",
    "noise_table",
    "noise_table_log",
    "potential",
    "pow",
    "sin",
    "sinh",
    "slew",
    "sqrt",
    "tan",
    "tanh",
    "transition",
    "white_noise",
    "zi_nd",
    "zi_np",
    "zi_zd",
    "zi_zp",
];

/// The reserved words that end a block the parser does not read, with the
/// word that opens it.
const UNREAD_BLOCKS: &[(&str, &str)] = &[
    ("begin", "end"),
    ("case", "endcase"),
    ("casex", "endcase"),
    ("casez", "endcase"),
    ("connectmodule", "endmodule"),
    ("connectrules", "endconnectrules"),
    ("discipline", "enddiscipline"),
    ("config", "endconfig"),
    ("fork", "join"),
    ("function", "endfunction"),
    ("generate", "endgenerate"),
    ("module", "endmodule"),
    ("nature", "endnature"),
    ("paramset", "endparamset"),
    ("primitive", "endprimitive"),
    ("specify", "endspecify"),
    ("task", "endtask"),
];

/// Parses the token stream a [`Preprocessor`](crate::Preprocessor) produced
/// into a [`SyntaxTree`].
///
/// A `Parser` keeps no state between runs; it holds the limits a run keeps
/// to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Parser {
    limits: Limits,
}

impl Parser {
    /// A parser that keeps to `limits`.
    pub fn new(limits: Limits) -> Self {
        Self { limits }
    }

    /// The limits this parser keeps to.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Parses `stream`. The tree owns the files the stream's tokens point
    /// into, so that every [`Site`] of the tree resolves to a position.
    pub fn parse(&mut self, stream: TokenStream) -> Result<SyntaxTree, Diagnostics> {
        let (tokens, sources) = stream.into_parts();
        let mut run = Run {
            tokens: &tokens,
            sources: &sources,
            pos: 0,
            depth: 0,
            limits: self.limits,
            diagnostics: Diagnostics::new(),
            reported: None,
        };
        let descriptions = run.descriptions();
        let diagnostics = std::mem::take(&mut run.diagnostics);
        drop(run);
        if diagnostics.is_empty() {
            Ok(SyntaxTree {
                descriptions,
                sources,
            })
        } else {
            Err(diagnostics)
        }
    }
}

/// What the last diagnostic of a run pointed at, so that a second
/// diagnostic for the same token is not reported twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Where {
    Token(usize),
    Eof,
}

/// A list that a bracket opened: what a call, a port list or the terminals
/// of a branch are. Remembering the opening bracket lets a diagnostic name
/// where the list was opened.
struct Opened<'a> {
    token: &'a Token,
    /// The closing bracket the grammar asks for.
    close: &'static str,
    /// What the list is, for the message of a diagnostic.
    what: &'static str,
}

/// One run of the parser over one token stream.
struct Run<'a> {
    tokens: &'a [Token],
    sources: &'a SourceMap,
    pos: usize,
    /// How many expressions, statements and blocks are open.
    depth: usize,
    limits: Limits,
    diagnostics: Diagnostics,
    reported: Option<Where>,
}

impl<'a> Run<'a> {
    // ---- reading the stream ----

    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn peek_kind(&self) -> Option<&'a TokenKind> {
        self.peek().map(|token| &token.kind)
    }

    fn kind_after(&self, ahead: usize) -> Option<&'a TokenKind> {
        self.tokens.get(self.pos + ahead).map(|token| &token.kind)
    }

    fn at_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn at_punct(&self, spelling: &str) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Punct(found)) if *found == spelling)
    }

    fn at_keyword(&self, word: &str) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Keyword(found)) if *found == word)
    }

    fn at_ident(&self) -> bool {
        matches!(
            self.peek_kind(),
            Some(TokenKind::Ident(_)) | Some(TokenKind::EscapedIdent(_))
        )
    }

    fn at_direction(&self) -> bool {
        matches!(
            self.peek_kind(),
            Some(TokenKind::Keyword("inout" | "input" | "output"))
        )
    }

    /// The token `back` places before the cursor: the last one read.
    fn read(&self, back: usize) -> Option<&'a Token> {
        self.pos
            .checked_sub(back)
            .and_then(|index| self.tokens.get(index))
    }

    fn bump(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.pos);
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn eat_punct(&mut self, spelling: &str) -> bool {
        self.at_punct(spelling) && self.bump().is_some()
    }

    fn eat_keyword(&mut self, word: &str) -> bool {
        self.at_keyword(word) && self.bump().is_some()
    }

    // ---- positions ----

    fn site_of(&self, token: &Token) -> Site {
        Site {
            start: token.span,
            end: token.span,
            invocation: token.invocation.clone(),
        }
    }

    /// The site of the token at the cursor, or `None` at the end.
    fn here(&self) -> Option<Site> {
        self.peek().map(|token| self.site_of(token))
    }

    /// The site that runs from `first` to the last token read.
    fn site_from(&self, first: &Site) -> Site {
        Site {
            start: first.start,
            end: self.read(1).map_or(first.end, |token| token.span),
            invocation: first.invocation.clone(),
        }
    }

    /// The position after the last token of the stream: where the input
    /// ends.
    fn eof_site(&self) -> Site {
        match self.tokens.last() {
            Some(token) => Site {
                start: Span {
                    start: token.span.end,
                    end: token.span.end,
                    ..token.span
                },
                end: token.span,
                invocation: token.invocation.clone(),
            },
            None => Site::at(Span::new(0, 0, 0)),
        }
    }

    fn location(&self, site: &Site) -> String {
        self.sources.location(site.start).to_string()
    }

    fn position_of(&self, token: &Token) -> String {
        self.sources.location(token.span).to_string()
    }

    // ---- diagnostics ----

    fn full(&self) -> bool {
        self.diagnostics.len() >= MAX_DIAGNOSTICS
    }

    fn report(&mut self, kind: DiagnosticKind, where_: Where, site: Site, message: String) {
        if self.reported == Some(where_) {
            return;
        }
        self.reported = Some(where_);
        self.error_site(kind, &site, message);
    }

    /// A diagnostic at a construct's own site after it has been read.
    fn error_site(&mut self, kind: DiagnosticKind, site: &Site, message: impl Into<String>) {
        if self.full() {
            return;
        }
        let location = self.sources.location(site.start);
        let notes = invocation_notes(site.invocation.as_deref(), self.sources);
        self.diagnostics
            .push(Diagnostic::new(kind, site.start, location, message).with_notes(notes));
    }

    /// A diagnostic at the token at the cursor, or at the end of the input
    /// when there is none.
    fn error_here(&mut self, kind: DiagnosticKind, message: impl Into<String>) {
        match self.peek() {
            Some(_) => self.error_at(self.pos, kind, message),
            None => self.error_eof(kind, message),
        }
    }

    /// A diagnostic at the token `index` of the stream.
    fn error_at(&mut self, index: usize, kind: DiagnosticKind, message: impl Into<String>) {
        let Some(token) = self.tokens.get(index) else {
            return self.error_eof(kind, message);
        };
        self.report(
            kind,
            Where::Token(index),
            self.site_of(token),
            message.into(),
        );
    }

    /// A diagnostic at the end of the input.
    fn error_eof(&mut self, kind: DiagnosticKind, message: impl Into<String>) {
        let site = self.eof_site();
        self.report(kind, Where::Eof, site, message.into());
    }

    /// `expected ...`, at the token found instead, or at the end of the
    /// input.
    fn expected(&mut self, what: &str) {
        match self.peek() {
            Some(token) => {
                let found = token.kind.describe();
                self.error_here(
                    DiagnosticKind::UnexpectedToken,
                    format!("expected {what}, found {found}"),
                );
            }
            None => self.error_eof(
                DiagnosticKind::UnexpectedEof,
                format!("expected {what}, found the end of the input"),
            ),
        }
    }

    /// Reads `spelling`, or reports that it was expected.
    fn expect_punct(&mut self, spelling: &'static str, what: &str) -> bool {
        if self.eat_punct(spelling) {
            return true;
        }
        self.expected(what);
        false
    }

    /// Reads the closing bracket of the list `opened` opened, or names the
    /// bracket that opened it.
    fn close(&mut self, opened: &Opened) -> bool {
        if self.eat_punct(opened.close) {
            return true;
        }
        let message = format!(
            "expected '{}' to close {} opened at {}",
            opened.close,
            opened.what,
            self.position_of(opened.token)
        );
        match self.peek() {
            Some(token) => {
                let found = token.kind.describe();
                self.error_here(
                    DiagnosticKind::UnexpectedToken,
                    format!("{message}, found {found}"),
                );
            }
            None => self.error_eof(
                DiagnosticKind::UnexpectedEof,
                format!("{message}, found the end of the input"),
            ),
        }
        false
    }

    /// The list whose opening bracket is at the cursor; the bracket is
    /// read.
    fn open(&mut self, close: &'static str, what: &'static str) -> Opened<'a> {
        let token = self.peek().expect("the caller checked the opening bracket");
        self.bump();
        Opened { token, close, what }
    }

    // ---- recovery ----

    /// Skips to the end of the statement being read: past its `;`, or to
    /// the keyword that closes the block or the module it stands in.
    fn sync_statement(&mut self) {
        while let Some(kind) = self.peek_kind() {
            match kind {
                TokenKind::Punct(";") => {
                    self.bump();
                    break;
                }
                TokenKind::Keyword("end" | "else" | "endmodule") => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// Skips to the end of the declaration being read: past its `;`, or to
    /// the next reserved word, which may open the next item.
    fn sync_declaration(&mut self) {
        while let Some(kind) = self.peek_kind() {
            match kind {
                TokenKind::Punct(";") => {
                    self.bump();
                    break;
                }
                TokenKind::Keyword(_) => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// Skips the bracketed group whose opening bracket is at the cursor:
    /// up to and including the bracket that closes it.
    fn skip_group(&mut self, open: &str, close: &str) {
        let mut depth = 0usize;
        while let Some(kind) = self.peek_kind() {
            let opening = matches!(kind, TokenKind::Punct(found) if *found == open);
            let closing = matches!(kind, TokenKind::Punct(found) if *found == close);
            self.bump();
            if closing {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            } else if opening {
                depth += 1;
            }
        }
    }

    /// Skips a block the parser does not read, such as `case` ... `endcase`
    /// or `function` ... `endfunction`, counting the blocks nested in it.
    /// The cursor is on the keyword that opens the outer block; the token
    /// that closes it is read.
    fn skip_block(&mut self, open: &str) {
        let mut depth = 0usize;
        while let Some(kind) = self.peek_kind() {
            let word = match kind {
                TokenKind::Keyword(word) => Some(*word),
                _ => None,
            };
            // The three forms of `case` share their closing word.
            let case = |word: &str| matches!(word, "case" | "casex" | "casez");
            let opening = word.is_some_and(|word| word == open || (case(open) && case(word)));
            let closing = word.is_some_and(|word| {
                UNREAD_BLOCKS
                    .iter()
                    .any(|(opened, closed)| *opened == open && *closed == word)
            });
            self.bump();
            if closing {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return;
                }
            } else if opening {
                depth += 1;
            }
        }
    }

    /// Skips the statement that follows one the parser does not read: a
    /// block to its closing keyword, anything else to its `;`. Loop headers
    /// and event or delay controls in front of it are skipped by a loop, so
    /// any number of them takes no stack.
    fn skip_statement(&mut self) {
        loop {
            match self.peek_kind() {
                Some(TokenKind::Keyword(word)) => {
                    let word = *word;
                    if UNREAD_BLOCKS.iter().any(|(opened, _)| *opened == word) {
                        return self.skip_block(word);
                    }
                    if !matches!(word, "for" | "while" | "repeat" | "forever" | "wait") {
                        break;
                    }
                    self.bump();
                    if self.at_punct("(") {
                        self.skip_group("(", ")");
                    }
                }
                Some(TokenKind::Punct("@")) | Some(TokenKind::Punct("#")) => {
                    self.bump();
                    if self.at_punct("(") {
                        self.skip_group("(", ")");
                    } else {
                        self.bump();
                    }
                }
                _ => break,
            }
        }
        self.sync_statement();
    }

    /// Skips to the `;` that ends an unsupported module item, or to the
    /// end of the module.
    fn skip_item(&mut self) {
        while let Some(kind) = self.peek_kind() {
            match kind {
                TokenKind::Punct(";") => {
                    self.bump();
                    break;
                }
                TokenKind::Keyword("endmodule") => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// Runs `read` one level deeper, or reports that the nesting is deeper
    /// than the limit.
    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth >= self.limits.max_nesting_depth {
            self.error_here(
                DiagnosticKind::NestingTooDeep,
                format!(
                    "nested deeper than the limit of {}",
                    self.limits.max_nesting_depth
                ),
            );
            return None;
        }
        self.depth += 1;
        let found = read(self);
        self.depth -= 1;
        found
    }

    /// `height`, the number of levels of an expression about to be built,
    /// or a diagnostic when it is more than the limit.
    fn bounded(&mut self, height: usize, at: usize) -> Option<usize> {
        let limit = self.limits.max_expression_depth;
        if height > limit {
            self.error_at(
                at,
                DiagnosticKind::NestingTooDeep,
                format!("expression deeper than the limit of {limit}"),
            );
            return None;
        }
        Some(height)
    }

    // ---- names and attributes ----

    /// A simple or escaped identifier at the cursor.
    fn name(&mut self) -> Option<Name> {
        let token = self.peek()?;
        let (text, escaped) = match &token.kind {
            TokenKind::Ident(text) => (text, false),
            TokenKind::EscapedIdent(text) => (text, true),
            _ => return None,
        };
        self.bump();
        Some(Name {
            text: text.clone(),
            escaped,
            site: self.site_of(token),
        })
    }

    /// The identifier at the cursor, or a diagnostic that `what` was
    /// expected.
    fn name_or_error(&mut self, what: &str) -> Name {
        match self.name() {
            Some(name) => name,
            None => {
                self.expected(what);
                Name::new(
                    String::new(),
                    self.here().unwrap_or_else(|| self.eof_site()),
                )
            }
        }
    }

    /// The reserved word at the cursor, as the name of an attribute or of a
    /// nature's attribute. The standard attribute `units` and the nature
    /// attributes `abstol`, `access`, `idt_nature`, `ddt_nature` and
    /// `units` are reserved words (crate's rule, as Annex B reserves them).
    fn keyword_name(&mut self) -> Option<Name> {
        let token = self.peek()?;
        let TokenKind::Keyword(word) = &token.kind else {
            return None;
        };
        let name = Name::new(*word, self.site_of(token));
        self.bump();
        Some(name)
    }

    /// The kind of token at the cursor once the attribute instances that
    /// stand there are passed.
    fn kind_after_attributes(&self) -> Option<&'a TokenKind> {
        let mut at = self.pos;
        while matches!(
            self.tokens.get(at).map(|token| &token.kind),
            Some(TokenKind::Punct("(*"))
        ) {
            at += 1;
            let mut depth = 1usize;
            while let Some(token) = self.tokens.get(at) {
                at += 1;
                match &token.kind {
                    TokenKind::Punct("(*") => depth += 1,
                    TokenKind::Punct("*)") => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
        }
        self.tokens.get(at).map(|token| &token.kind)
    }

    /// The attribute instances at the cursor (LRM 2.9): `(* ... *)`, each a
    /// comma-separated list of `name` or `name = value`.
    fn attributes(&mut self) -> Vec<Attribute> {
        let mut attributes = Vec::new();
        while self.at_punct("(*") {
            let opened = self.open("*)", "the attribute instance");
            while let Some(first) = self.here() {
                let name = match self.name().or_else(|| self.keyword_name()) {
                    Some(name) => name,
                    None => {
                        self.expected("the name of an attribute");
                        break;
                    }
                };
                let value = if self.eat_punct("=") {
                    match self.expression() {
                        Some(value) => Some(value),
                        None => break,
                    }
                } else {
                    None
                };
                attributes.push(Attribute {
                    name,
                    value,
                    site: self.site_from(&first),
                });
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.close(&opened);
        }
        attributes
    }

    // ---- top level ----

    fn descriptions(&mut self) -> Vec<Description> {
        let mut descriptions = Vec::new();
        while !self.at_eof() && !self.full() {
            match self.peek_kind() {
                Some(TokenKind::Keyword("nature")) => {
                    if let Some(nature) = self.nature() {
                        descriptions.push(Description::Nature(nature));
                    }
                }
                Some(TokenKind::Keyword("discipline")) => {
                    if let Some(discipline) = self.discipline() {
                        descriptions.push(Description::Discipline(discipline));
                    }
                }
                Some(TokenKind::Keyword("module" | "macromodule"))
                | Some(TokenKind::Punct("(*")) => {
                    if let Some(module) = self.module() {
                        descriptions.push(Description::Module(module));
                    }
                }
                Some(TokenKind::Keyword(word)) => {
                    let word = *word;
                    self.error_here(
                        DiagnosticKind::UnsupportedConstruct,
                        format!(
                            "the keyword '{word}' is not supported at the top level: expected a nature, a discipline or a module"
                        ),
                    );
                    if UNREAD_BLOCKS.iter().any(|(opened, _)| *opened == word) {
                        self.skip_block(word);
                    } else if UNREAD_BLOCKS.iter().any(|(_, closed)| *closed == word) {
                        // A keyword that closes a block nothing opened.
                        self.bump();
                    } else {
                        self.bump();
                        self.skip_item();
                    }
                }
                _ => {
                    self.expected("a nature, a discipline or a module");
                    self.bump();
                }
            }
        }
        descriptions
    }

    // ---- natures and disciplines ----

    /// A nature declaration (LRM 3.6.1): `nature Name [: Parent] [;]
    /// attributes endnature`.
    fn nature(&mut self) -> Option<Nature> {
        let first = self.here()?;
        self.bump();
        let name = self.name_or_error("the name of a nature");
        let parent = if self.eat_punct(":") {
            let parent = self.name_or_error("the name of the parent nature");
            if self.eat_punct(".") {
                let aspect = self.aspect_or_error();
                Some(Parent::Discipline {
                    discipline: parent,
                    aspect,
                })
            } else {
                Some(Parent::Nature(parent))
            }
        } else {
            None
        };
        self.eat_punct(";");
        let mut attributes = Vec::new();
        while !self.at_keyword("endnature") && !self.at_eof() && !self.full() {
            let before = self.pos;
            let start = self.here()?;
            let name = match self.name().or_else(|| self.keyword_name()) {
                Some(name) => name,
                None => {
                    self.expected("the name of a nature attribute");
                    self.bump();
                    self.sync_declaration();
                    continue;
                }
            };
            let value = self.attribute_value();
            attributes.push(Attribute {
                name,
                value,
                site: self.site_from(&start),
            });
            if self.pos == before {
                self.bump();
            }
        }
        self.expect_keyword("endnature", "'endnature' to close the nature");
        Some(Nature {
            name,
            parent,
            attributes,
            site: self.site_from(&first),
        })
    }

    /// `= value ;` after the name of an attribute of a nature or of a
    /// discipline, or `None` after a diagnostic.
    fn attribute_value(&mut self) -> Option<Expr> {
        let before = self.pos;
        let recover = |this: &mut Self| {
            this.sync_declaration();
            if this.pos == before {
                this.bump();
            }
        };
        if !self.expect_punct("=", "'=' after the name of the attribute") {
            recover(self);
            return None;
        }
        let Some(value) = self.expression() else {
            recover(self);
            return None;
        };
        if !self.expect_punct(";", "';' after the value of the attribute") {
            recover(self);
        }
        Some(value)
    }

    /// `potential` or `flow`.
    fn aspect_or_error(&mut self) -> Aspect {
        if self.eat_keyword("flow") {
            Aspect::Flow
        } else if self.eat_keyword("potential") {
            Aspect::Potential
        } else {
            self.expected("'potential' or 'flow'");
            Aspect::Potential
        }
    }

    /// A discipline declaration (LRM 3.6.2): `discipline Name [;] items
    /// enddiscipline`.
    fn discipline(&mut self) -> Option<Discipline> {
        let first = self.here()?;
        self.bump();
        let name = self.name_or_error("the name of a discipline");
        self.eat_punct(";");
        let mut items = Vec::new();
        while !self.at_keyword("enddiscipline") && !self.at_eof() && !self.full() {
            let before = self.pos;
            let start = self.here()?;
            let aspect = match self.peek_kind() {
                Some(TokenKind::Keyword("potential")) => {
                    self.bump();
                    Some(Aspect::Potential)
                }
                Some(TokenKind::Keyword("flow")) => {
                    self.bump();
                    Some(Aspect::Flow)
                }
                Some(TokenKind::Keyword("domain")) => {
                    self.bump();
                    let discrete = if self.eat_keyword("discrete") {
                        true
                    } else if self.eat_keyword("continuous") {
                        false
                    } else {
                        self.expected("'discrete' or 'continuous' after 'domain'");
                        self.sync_declaration();
                        if self.pos == before {
                            self.bump();
                        }
                        continue;
                    };
                    if !self.expect_punct(";", "';' after the domain") {
                        self.sync_declaration();
                        if self.pos == before {
                            self.bump();
                        }
                        continue;
                    }
                    items.push(DisciplineItem::Domain {
                        discrete,
                        site: self.site_from(&start),
                    });
                    continue;
                }
                _ => None,
            };
            let Some(aspect) = aspect else {
                self.expected("'potential', 'flow' or 'domain' in a discipline");
                self.sync_declaration();
                if self.pos == before {
                    self.bump();
                }
                continue;
            };
            if self.eat_punct(".") {
                let attribute = match self.name().or_else(|| self.keyword_name()) {
                    Some(attribute) => attribute,
                    None => {
                        self.expected("the name of the attribute to override");
                        self.sync_declaration();
                        if self.pos == before {
                            self.bump();
                        }
                        continue;
                    }
                };
                let Some(value) = self.attribute_value() else {
                    continue;
                };
                items.push(DisciplineItem::Override {
                    aspect,
                    attribute,
                    value,
                    site: self.site_from(&start),
                });
            } else {
                let nature = self.name_or_error("the name of the nature to bind");
                if !self.expect_punct(";", "';' after the nature binding") {
                    self.sync_declaration();
                    if self.pos == before {
                        self.bump();
                    }
                    continue;
                }
                items.push(DisciplineItem::Binding {
                    aspect,
                    nature,
                    site: self.site_from(&start),
                });
            }
            if self.pos == before {
                self.expected("'potential', 'flow' or 'domain' in a discipline");
                self.bump();
            }
        }
        self.expect_keyword("enddiscipline", "'enddiscipline' to close the discipline");
        Some(Discipline {
            name,
            items,
            site: self.site_from(&first),
        })
    }

    /// Reads `word`, or reports that it was expected.
    fn expect_keyword(&mut self, word: &'static str, what: &str) -> bool {
        if self.eat_keyword(word) {
            return true;
        }
        self.expected(what);
        false
    }

    // ---- modules ----

    /// A module declaration (LRM 6.2, Annex A.1.2).
    fn module(&mut self) -> Option<Module> {
        let start = self.pos;
        let before = self.diagnostics.len();
        let attributes = self.attributes();
        if !matches!(
            self.peek_kind(),
            Some(TokenKind::Keyword("module" | "macromodule"))
        ) {
            if self.diagnostics.len() == before {
                self.error_at(
                    start,
                    DiagnosticKind::UnexpectedToken,
                    "expected a module after the attributes",
                );
            }
            return None;
        }
        let first = self.here()?;
        self.bump();
        let name = self.name_or_error("the name of the module");
        if self.at_punct("#") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "a parameter port list (#(...)) in a module header is not supported",
            );
            self.bump();
            if self.at_punct("(") {
                self.skip_group("(", ")");
            }
        }
        let ports = self.port_list();
        if ports.is_some() && !self.expect_punct(";", "';' after the header of the module") {
            self.sync_declaration();
        }
        let ports = ports.unwrap_or_default();
        let declared_in_header = ports.iter().any(|port| port.direction.is_some());
        let items = self.items(declared_in_header);
        if self.at_eof() {
            self.error_eof(
                DiagnosticKind::UnexpectedEof,
                format!(
                    "expected 'endmodule' to close the module opened at {}",
                    self.location(&first)
                ),
            );
        } else {
            self.expect_keyword("endmodule", "'endmodule' to close the module");
        }
        Some(Module {
            name,
            ports,
            items,
            attributes,
            site: self.site_from(&first),
        })
    }

    /// The ports of a module header (LRM Annex A.1.3): `(a, b)`, `(inout a,
    /// inout b)` or `()`, or none.
    fn port_list(&mut self) -> Option<Vec<Port>> {
        let mut ports = Vec::new();
        if !self.at_punct("(") {
            return Some(ports);
        }
        let opened = self.open(")", "the port list");
        if self.eat_punct(")") {
            return Some(ports);
        }
        let declared = self.at_direction();
        while !self.at_eof() {
            if declared {
                let (direction, discipline, names) = self.direction_declaration(true);
                for name in names {
                    ports.push(Port {
                        site: name.site.clone(),
                        name,
                        direction: Some(direction),
                        discipline: discipline.clone(),
                    });
                }
            } else {
                match self.name() {
                    Some(name) => {
                        if self.at_punct("[") {
                            self.error_here(
                                DiagnosticKind::UnsupportedConstruct,
                                "vector ports are not supported",
                            );
                            self.skip_group("[", "]");
                        }
                        ports.push(Port {
                            site: name.site.clone(),
                            name,
                            direction: None,
                            discipline: None,
                        });
                    }
                    None if self.at_punct(",") || self.at_punct(")") => {
                        self.error_here(
                            DiagnosticKind::UnsupportedConstruct,
                            "an omitted positional port is not supported",
                        );
                    }
                    None => {
                        self.error_here(
                            DiagnosticKind::UnsupportedConstruct,
                            "a port connection by name or a concatenation of ports is not supported",
                        );
                        if self.eat_punct(".") {
                            self.bump();
                            if self.at_punct("(") {
                                self.skip_group("(", ")");
                            }
                        } else if self.at_punct("{") {
                            self.skip_group("{", "}");
                        } else {
                            self.expected("the name of a port");
                            break;
                        }
                    }
                }
            }
            if !self.eat_punct(",") {
                break;
            }
        }
        if !self.close(&opened) {
            self.sync_declaration();
            return None;
        }
        Some(ports)
    }

    /// The direction, the discipline and the ports of an `inout`, `input`
    /// or `output` declaration (LRM Annex A.2.1.2). The discipline and the
    /// ports are all identifiers, so the first identifier is the discipline
    /// when a second one follows it before a comma. In a module header the
    /// list ends at a comma that is followed by another direction; in the
    /// body it ends at the semicolon.
    fn direction_declaration(&mut self, header: bool) -> (Direction, Option<Name>, Vec<Name>) {
        let direction = if self.eat_keyword("inout") {
            Direction::Inout
        } else if self.eat_keyword("input") {
            Direction::Input
        } else {
            self.eat_keyword("output");
            Direction::Output
        };
        let mut discipline = None;
        let mut names = Vec::new();
        let mut first_list = true;
        let mut run = 0;
        loop {
            match self.name() {
                Some(name) => {
                    run += 1;
                    if first_list && run == 2 {
                        discipline = names.pop();
                    }
                    names.push(name);
                }
                None => {
                    self.expected("the name of a port");
                    run = 0;
                    self.reject_net_modifiers();
                    if self.eat_punct(",") {
                        first_list = false;
                        continue;
                    }
                    if self.at_ident() {
                        continue;
                    }
                    names.push(Name::new(
                        String::new(),
                        self.here().unwrap_or_else(|| self.eof_site()),
                    ));
                    break;
                }
            }
            // The discipline and the first port are both identifiers and
            // no comma stands between them.
            if first_list && run == 1 && self.at_ident() {
                continue;
            }
            // In a module header the comma before the next direction
            // ends the declaration.
            if header
                && self.at_punct(",")
                && matches!(
                    self.kind_after(1),
                    Some(TokenKind::Keyword("inout" | "input" | "output"))
                )
            {
                break;
            }
            if !self.eat_punct(",") {
                break;
            }
            first_list = false;
            run = 0;
        }
        (direction, discipline, names)
    }

    /// The items of a module, up to `endmodule` (LRM Annex A.1.4).
    /// `declared_in_header` says that the header gave its ports their
    /// directions, so the body cannot declare a port.
    fn items(&mut self, declared_in_header: bool) -> Vec<Item> {
        let mut items = Vec::new();
        while !self.full() {
            let start = self.pos;
            let before = self.diagnostics.len();
            let attributes = self.attributes();
            let item = match self.peek_kind() {
                Some(TokenKind::Keyword("endmodule")) | None => {
                    if self.pos != start && self.diagnostics.len() == before {
                        self.error_at(
                            start,
                            DiagnosticKind::UnexpectedToken,
                            "expected a module item after the attributes",
                        );
                    }
                    break;
                }
                Some(TokenKind::Keyword("parameter" | "localparam")) => self
                    .parameter_declaration(attributes)
                    .map(|declaration| Item::Declaration(Declaration::Parameter(declaration))),
                Some(TokenKind::Keyword("integer" | "real")) => self
                    .variable_declaration(attributes)
                    .map(|declaration| Item::Declaration(Declaration::Variables(declaration))),
                Some(TokenKind::Keyword("branch")) => {
                    self.branch_declaration(attributes).map(Item::Branch)
                }
                Some(TokenKind::Keyword("aliasparam")) => {
                    self.alias_declaration(attributes).map(Item::Alias)
                }
                Some(TokenKind::Keyword("inout" | "input" | "output")) => {
                    if declared_in_header {
                        self.error_here(
                            DiagnosticKind::UnexpectedToken,
                            "a port cannot be declared in the body of a module whose header declares its ports",
                        );
                    }
                    self.port_declaration(attributes)
                }
                Some(TokenKind::Keyword("analog")) => self.analog_block(attributes),
                Some(TokenKind::Keyword(word)) => {
                    let word = *word;
                    self.error_here(
                        DiagnosticKind::UnsupportedConstruct,
                        format!("the keyword '{word}' is not supported at module level"),
                    );
                    if UNREAD_BLOCKS.iter().any(|(opened, _)| *opened == word) {
                        self.skip_block(word);
                    } else {
                        self.bump();
                        if matches!(word, "initial" | "always") {
                            self.skip_statement();
                        } else {
                            self.skip_item();
                        }
                    }
                    None
                }
                Some(TokenKind::Ident(_) | TokenKind::EscapedIdent(_)) => {
                    if self.instantiation() {
                        self.error_here(
                            DiagnosticKind::UnsupportedConstruct,
                            "a module instantiation is not supported",
                        );
                        self.skip_item();
                        None
                    } else {
                        self.net_declaration(attributes).map(Item::Nets)
                    }
                }
                Some(_) => {
                    self.expected("a module item");
                    self.skip_item();
                    None
                }
            };
            if let Some(item) = item {
                items.push(item);
            }
        }
        items
    }

    /// Whether the module item at the cursor instantiates a module: a name,
    /// then the name of an instance, then `(` or `#`.
    fn instantiation(&self) -> bool {
        matches!(
            (self.kind_after(1), self.kind_after(2)),
            (
                Some(TokenKind::Ident(_)) | Some(TokenKind::EscapedIdent(_)),
                Some(TokenKind::Punct("(")) | Some(TokenKind::Punct("#"))
            )
        )
    }

    /// `inout [discipline] a, b;` in the body of a module (LRM 6.5.2).
    fn port_declaration(&mut self, attributes: Vec<Attribute>) -> Option<Item> {
        let first = self.here()?;
        let (direction, discipline, names) = self.direction_declaration(false);
        self.reject_net_modifiers();
        if !self.expect_punct(";", "';' after the port declaration") {
            self.sync_declaration();
        }
        Some(Item::Ports(PortDeclaration {
            attributes,
            direction,
            discipline,
            names,
            site: self.site_from(&first),
        }))
    }

    /// Reports the parts of a net or port declaration the subset does not
    /// accept, where they stand: a vector range, `reg`, `signed` or a net
    /// type.
    fn reject_net_modifiers(&mut self) {
        while matches!(
            self.peek_kind(),
            Some(TokenKind::Punct("["))
                | Some(TokenKind::Punct("="))
                | Some(TokenKind::Keyword(
                    "reg"
                        | "signed"
                        | "wire"
                        | "tri"
                        | "wand"
                        | "wor"
                        | "wreal"
                        | "vectored"
                        | "scalared"
                ))
        ) {
            if self.at_punct("[") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "vector nets and ports are not supported",
                );
                self.skip_group("[", "]");
            } else if self.at_punct("=") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "an initial value on a net or port declaration is not supported",
                );
                self.bump();
                if self.expression().is_none() {
                    self.sync_declaration();
                }
            } else {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "a net type, reg or signed in a port declaration is not supported",
                );
                self.bump();
            }
        }
    }

    /// `electrical a, b;`: nets of a discipline (LRM 3.6.3).
    fn net_declaration(&mut self, attributes: Vec<Attribute>) -> Option<NetDeclaration> {
        let first = self.here()?;
        let discipline = self.name_or_error("the name of a discipline");
        if self.at_punct("[") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "vector nets are not supported",
            );
            self.skip_group("[", "]");
        }
        let mut names = Vec::new();
        loop {
            names.push(self.name_or_error("the name of a net"));
            if self.at_punct("[") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "vector nets are not supported",
                );
                self.skip_group("[", "]");
            }
            if self.at_punct("=") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "an initial value on a net declaration is not supported",
                );
                self.bump();
                if self.expression().is_none() {
                    break;
                }
            }
            if !self.eat_punct(",") {
                break;
            }
        }
        if !self.expect_punct(";", "';' after the net declaration") {
            self.sync_declaration();
        }
        Some(NetDeclaration {
            attributes,
            discipline,
            names,
            site: self.site_from(&first),
        })
    }

    /// `branch (p, n) a, b;`: a named branch (LRM 3.12).
    fn branch_declaration(&mut self, attributes: Vec<Attribute>) -> Option<BranchDeclaration> {
        let first = self.here()?;
        self.bump();
        if !self.at_punct("(") {
            self.expected("'(' after 'branch'");
            self.sync_declaration();
            return None;
        }
        let opened = self.open(")", "the branch terminals");
        let mut terminals = Vec::new();
        if self.eat_punct("<") {
            let port = self.name_or_error("the name of a port");
            self.expect_punct(">", "'>' after the name of the port");
            terminals.push(Terminal::Port(port));
        } else {
            loop {
                let net = self.name_or_error("the name of a net");
                if self.at_punct("[") {
                    self.error_here(
                        DiagnosticKind::UnsupportedConstruct,
                        "vector branch terminals are not supported",
                    );
                    self.skip_group("[", "]");
                }
                terminals.push(Terminal::Net(net));
                if terminals.len() == 2 || !self.eat_punct(",") {
                    break;
                }
            }
        }
        if !self.close(&opened) {
            self.sync_declaration();
            return None;
        }
        let mut names = Vec::new();
        loop {
            let name = self.name_or_error("the name of a branch");
            if self.at_punct("[") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "vector branches are not supported",
                );
                self.skip_group("[", "]");
            }
            names.push(name);
            if !self.eat_punct(",") {
                break;
            }
        }
        if !self.expect_punct(";", "';' after the branch declaration") {
            self.sync_declaration();
        }
        Some(BranchDeclaration {
            attributes,
            terminals,
            names,
            site: self.site_from(&first),
        })
    }

    /// `aliasparam name = target;` (LRM 3.4.7): another name for a
    /// parameter, or for a hierarchical parameter system function such as
    /// `$mfactor` (LRM 9.18). One alias per declaration.
    fn alias_declaration(&mut self, attributes: Vec<Attribute>) -> Option<AliasDeclaration> {
        let first = self.here()?;
        self.bump();
        let name = self.name_or_error("the name of the alias");
        let target = if !self.expect_punct("=", "'=' and a parameter after the name of an alias") {
            self.sync_declaration();
            return None;
        } else if let Some(parameter) = self.name() {
            AliasTarget::Parameter(parameter)
        } else if let Some(TokenKind::SystemIdent(text)) = self.peek_kind() {
            // The system identifier, with its `$`.
            let text = text.clone();
            let site = self.here()?;
            self.bump();
            AliasTarget::System(Name::new(text, site))
        } else {
            self.expected("the parameter the alias names");
            self.sync_declaration();
            return None;
        };
        if !self.expect_punct(";", "';' after the alias declaration") {
            self.sync_declaration();
        }
        Some(AliasDeclaration {
            attributes,
            name,
            target,
            site: self.site_from(&first),
        })
    }

    /// `parameter [type] name = value [ranges] {, ...};` (LRM 3.4). The
    /// semicolon is part of the declaration.
    fn parameter_declaration(
        &mut self,
        attributes: Vec<Attribute>,
    ) -> Option<ParameterDeclaration> {
        let first = self.here()?;
        let keyword = if self.at_keyword("localparam") {
            ParameterKeyword::Localparam
        } else {
            ParameterKeyword::Parameter
        };
        self.bump();
        let r#type = match self.peek_kind() {
            Some(TokenKind::Keyword("integer")) => self.bump().map(|_| ParameterType::Integer),
            Some(TokenKind::Keyword("real")) => self.bump().map(|_| ParameterType::Real),
            Some(TokenKind::Keyword("realtime")) => self.bump().map(|_| ParameterType::Realtime),
            Some(TokenKind::Keyword("time")) => self.bump().map(|_| ParameterType::Time),
            Some(TokenKind::Keyword("string")) => self.bump().map(|_| ParameterType::String),
            _ => None,
        };
        if self.at_keyword("signed") || self.at_punct("[") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "signed parameters and parameter arrays are not supported",
            );
            self.eat_keyword("signed");
            if self.at_punct("[") {
                self.skip_group("[", "]");
            }
        }
        let mut assignments = Vec::new();
        loop {
            let name = self.name_or_error("the name of a parameter");
            if self.at_punct("[") {
                // An array parameter is initialised with an assignment
                // pattern, so nothing that follows is a default value.
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "parameter arrays and signed parameters are not supported",
                );
                self.sync_declaration();
                return None;
            }
            if !self.expect_punct("=", "'=' and a default value after the name of a parameter") {
                self.sync_declaration();
                return None;
            }
            let Some(value) = self.expression() else {
                self.sync_declaration();
                return None;
            };
            let mut ranges = Vec::new();
            while self.at_keyword("from") || self.at_keyword("exclude") {
                match self.value_range() {
                    Some(range) => ranges.push(range),
                    None => {
                        // The range runs to the semicolon of the
                        // declaration, whatever it holds.
                        self.sync_statement();
                        return None;
                    }
                }
            }
            assignments.push(ParameterAssignment {
                name,
                value,
                ranges,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        if !self.expect_punct(";", "';' after the parameter declaration") {
            self.sync_declaration();
        }
        Some(ParameterDeclaration {
            attributes,
            keyword,
            r#type,
            assignments,
            site: self.site_from(&first),
        })
    }

    /// `from [lo:hi]`, `exclude (lo:hi)` or `exclude value` (LRM 3.4.2).
    fn value_range(&mut self) -> Option<ValueRange> {
        let first = self.here()?;
        let keyword = if self.eat_keyword("from") {
            RangeKeyword::From
        } else {
            self.eat_keyword("exclude");
            RangeKeyword::Exclude
        };
        let bracket = if self.at_punct("(")
            && (keyword == RangeKeyword::From || self.has_range_separator())
        {
            Some(false)
        } else if self.at_punct("[") {
            Some(true)
        } else {
            None
        };
        let Some(low_included) = bracket else {
            if keyword == RangeKeyword::From {
                self.expected("'(' or '[' after 'from'");
                return None;
            }
            let value = self.expression()?;
            return Some(ValueRange {
                keyword,
                bound: RangeBound::Single(value),
                site: self.site_from(&first),
            });
        };
        self.bump();
        let low = self.bound()?;
        if !self.expect_punct(":", "':' between the bounds of a range") {
            return None;
        }
        let high = self.bound()?;
        let high_included = if self.eat_punct("]") {
            true
        } else if self.eat_punct(")") {
            false
        } else {
            self.expected("')' or ']' to close the range");
            return None;
        };
        Some(ValueRange {
            keyword,
            bound: RangeBound::Interval(Interval {
                low,
                high,
                low_included,
                high_included,
            }),
            site: self.site_from(&first),
        })
    }

    /// An `exclude (` opens an interval only if its contents have a colon
    /// outside nested parentheses that does not belong to a conditional.
    fn has_range_separator(&self) -> bool {
        let mut parens = 0;
        let mut conditionals = 0;
        for token in &self.tokens[self.pos + 1..] {
            match token.kind {
                TokenKind::Punct(";") => break,
                TokenKind::Punct(")" | "]") if parens == 0 => break,
                TokenKind::Punct("(") => parens += 1,
                TokenKind::Punct(")") => parens -= 1,
                TokenKind::Punct("?") if parens == 0 => conditionals += 1,
                TokenKind::Punct(":") if parens == 0 => {
                    if conditionals == 0 {
                        return true;
                    }
                    conditionals -= 1;
                }
                _ => {}
            }
        }
        false
    }

    /// One end of a range: `-inf`, `inf` or an expression.
    fn bound(&mut self) -> Option<Bound> {
        if self.at_keyword("inf") {
            self.bump();
            return Some(Bound::Inf);
        }
        if self.at_punct("-") && matches!(self.kind_after(1), Some(TokenKind::Keyword("inf"))) {
            self.bump();
            self.bump();
            return Some(Bound::NegInf);
        }
        self.expression().map(Bound::Expr)
    }

    /// `real a = 1.0, b;` or `integer i;` (LRM 3.2). The semicolon is part
    /// of the declaration.
    fn variable_declaration(&mut self, attributes: Vec<Attribute>) -> Option<VariableDeclaration> {
        let first = self.here()?;
        let r#type = if self.at_keyword("integer") {
            VariableType::Integer
        } else {
            VariableType::Real
        };
        self.bump();
        let mut variables = Vec::new();
        loop {
            let name = self.name_or_error(match r#type {
                VariableType::Real => "the name of a real variable",
                VariableType::Integer => "the name of an integer variable",
            });
            if self.at_punct("[") {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "arrays are not supported",
                );
                self.skip_group("[", "]");
            }
            let initial = if self.eat_punct("=") {
                match self.expression() {
                    Some(initial) => Some(initial),
                    None => {
                        self.sync_declaration();
                        return None;
                    }
                }
            } else {
                None
            };
            variables.push(Variable { name, initial });
            if !self.eat_punct(",") {
                break;
            }
        }
        if !self.expect_punct(";", "';' after the variable declaration") {
            self.sync_declaration();
        }
        Some(VariableDeclaration {
            attributes,
            r#type,
            variables,
            site: self.site_from(&first),
        })
    }

    /// Reports a declaration the subset does not accept at the head of a
    /// block. The caller skips it.
    fn unsupported_declaration(&mut self) {
        self.error_here(
            DiagnosticKind::UnsupportedConstruct,
            "this declaration is not supported in a block: expected a parameter, an integer or a real",
        );
    }

    // ---- the analog block ----

    /// `analog statement` (LRM 5.2).
    fn analog_block(&mut self, attributes: Vec<Attribute>) -> Option<Item> {
        let first = self.here()?;
        self.bump();
        match self.peek_kind() {
            Some(TokenKind::Keyword("initial")) => {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "an analog initial block is not supported",
                );
                self.bump();
                self.skip_statement();
                None
            }
            Some(TokenKind::Keyword("function")) => {
                self.analog_function(first, attributes).map(Item::Function)
            }
            _ => {
                let body = self.statement("a statement after 'analog'", false)?;
                Some(Item::Analog(AnalogBlock {
                    attributes,
                    body,
                    site: self.site_from(&first),
                }))
            }
        }
    }

    /// `analog function [integer|real] name; declarations statement
    /// endfunction` (LRM 4.7.1, Syntax 4-5). The cursor is on `function`,
    /// and `first` is the site of the `analog` before it.
    fn analog_function(
        &mut self,
        first: Site,
        attributes: Vec<Attribute>,
    ) -> Option<AnalogFunction> {
        let opened = self.pos;
        self.bump();
        let r#type = if self.eat_keyword("real") {
            Some(VariableType::Real)
        } else if self.eat_keyword("integer") {
            Some(VariableType::Integer)
        } else {
            None
        };
        let Some(name) = self.name() else {
            self.expected("the name of the function");
            self.pos = opened;
            self.skip_block("function");
            return None;
        };
        if !self.expect_punct(";", "';' after the name of the function") {
            self.sync_declaration();
        }
        let mut inputs = Vec::new();
        let mut input_attributes = Vec::new();
        let mut declarations = Vec::new();
        loop {
            match self.kind_after_attributes() {
                Some(TokenKind::Keyword("inout" | "input" | "output")) => {
                    input_attributes.extend(self.attributes());
                    if !self.at_keyword("input") {
                        self.error_here(
                            DiagnosticKind::UnsupportedConstruct,
                            "an 'output' or 'inout' argument of an analog function is not supported",
                        );
                    }
                    let (_, discipline, names) = self.direction_declaration(false);
                    if let Some(discipline) = discipline {
                        self.error_site(
                            DiagnosticKind::UnexpectedToken,
                            &discipline.site,
                            "an argument of an analog function has no discipline",
                        );
                    }
                    inputs.extend(names);
                    if !self.expect_punct(";", "';' after the argument declaration") {
                        self.sync_declaration();
                    }
                }
                Some(TokenKind::Keyword(
                    "parameter" | "localparam" | "integer" | "real" | "reg" | "time" | "realtime"
                    | "string" | "genvar" | "event" | "aliasparam",
                )) => declarations.extend(self.block_declarations()),
                _ => break,
            }
        }
        let body = self.statement("the statement of the function", false);
        if !self.eat_keyword("endfunction") {
            self.expected("'endfunction' to close the analog function");
            // Read on to the end of the function, unless the module ends
            // first.
            while !matches!(
                self.peek_kind(),
                None | Some(TokenKind::Keyword("endfunction" | "endmodule"))
            ) {
                self.bump();
            }
            self.eat_keyword("endfunction");
        }
        Some(AnalogFunction {
            attributes,
            r#type,
            name,
            inputs,
            input_attributes,
            declarations,
            body: body?,
            site: self.site_from(&first),
        })
    }

    // ---- statements ----

    fn at_statement_boundary(&self) -> bool {
        matches!(
            self.peek_kind(),
            None | Some(TokenKind::Keyword(
                "end" | "else" | "endcase" | "endfunction" | "endmodule" | "join"
            ))
        )
    }

    /// One required analog statement (LRM Annex A.6.4). An enclosing
    /// `if` can claim an `else` when recovering from a missing `end`.
    fn statement(&mut self, expected: &str, before_else: bool) -> Option<Statement> {
        self.nested(|this| this.statement_inner(expected, before_else))
    }

    fn statement_inner(&mut self, expected: &str, before_else: bool) -> Option<Statement> {
        let start = self.pos;
        let attributes = self.attributes();
        if self.at_statement_boundary() {
            if self.pos != start {
                self.error_at(
                    start,
                    DiagnosticKind::UnexpectedToken,
                    "expected a statement after the attributes",
                );
            } else {
                self.expected(expected);
            }
            return None;
        }
        let first = self.here()?;
        let kind = match self.peek_kind()? {
            TokenKind::Punct(";") => {
                self.bump();
                StatementKind::Empty
            }
            TokenKind::Keyword("begin") => return Some(self.block(first, attributes, before_else)),
            TokenKind::Keyword("if") => StatementKind::If(self.if_statement(before_else)?),
            TokenKind::Keyword("case") => StatementKind::Case(self.case_statement(before_else)?),
            TokenKind::Keyword("while") => {
                let (condition, body) = self.while_statement(before_else)?;
                StatementKind::While { condition, body }
            }
            TokenKind::SystemIdent(text) => {
                let token = self.bump()?;
                let name = Name::new(text.clone(), self.site_of(token));
                let mut arguments = Vec::new();
                if self.at_punct("(") {
                    let opened = self.open(")", "the argument list");
                    arguments = self.arguments(&opened)?.0;
                }
                if !self.expect_punct(";", "';' after the call") {
                    self.sync_statement();
                    return None;
                }
                StatementKind::SystemTask { name, arguments }
            }
            TokenKind::Ident(_) | TokenKind::EscapedIdent(_) => self.expression_statement()?,
            TokenKind::Keyword("parameter" | "localparam" | "integer" | "real" | "aliasparam") => {
                self.error_here(
                    DiagnosticKind::UnexpectedToken,
                    "a local declaration must be at the start of a named block",
                );
                self.sync_statement();
                return None;
            }
            TokenKind::Keyword(word) => {
                let word = *word;
                if KEYWORD_FUNCTIONS.contains(&word) {
                    self.expression_statement()?
                } else {
                    self.unsupported_statement(word);
                    return None;
                }
            }
            TokenKind::Punct("@") if self.at_initial_step() => {
                // `@`, `(`, `initial_step` and `)`.
                for _ in 0..4 {
                    self.bump();
                }
                let body = self.statement("the statement of the event", before_else)?;
                StatementKind::InitialStep(Box::new(body))
            }
            TokenKind::Punct("@") => {
                self.unsupported_control("an analog event control statement is not supported");
                return None;
            }
            TokenKind::Punct("#") => {
                self.unsupported_control("a delay control statement is not supported");
                return None;
            }
            _ => {
                self.expected("a statement");
                self.bump();
                return None;
            }
        };
        Some(Statement {
            kind,
            attributes,
            site: self.site_from(&first),
        })
    }

    /// Whether the tokens here are exactly `@(initial_step)`. A list of
    /// analyses, a list of events and every other event are not read.
    fn at_initial_step(&self) -> bool {
        matches!(self.kind_after(1), Some(TokenKind::Punct("(")))
            && matches!(self.kind_after(2), Some(TokenKind::Keyword("initial_step")))
            && matches!(self.kind_after(3), Some(TokenKind::Punct(")")))
    }

    /// Reports a statement that opens with `@` or `#` as unsupported and
    /// skips it.
    fn unsupported_control(&mut self, message: &str) {
        self.error_here(DiagnosticKind::UnsupportedStatement, message);
        self.skip_statement();
    }

    /// Reports a statement the subset does not read and skips it.
    fn unsupported_statement(&mut self, word: &'static str) {
        self.error_here(
            DiagnosticKind::UnsupportedStatement,
            format!("the '{word}' statement is not supported"),
        );
        self.skip_statement();
    }

    /// The comma-separated expressions of a call or of a system task, up to
    /// the closing bracket of `opened`, which is read.
    /// Returns the arguments and the height of the tallest, 0 for none.
    fn arguments(&mut self, opened: &Opened) -> Option<(Vec<Expr>, usize)> {
        let mut arguments = Vec::new();
        let mut tallest = 0;
        if !self.at_punct(opened.close) {
            loop {
                let (argument, height) = self.measured_expression()?;
                arguments.push(argument);
                tallest = tallest.max(height);
                if !self.eat_punct(",") {
                    break;
                }
            }
        }
        self.close(opened).then_some((arguments, tallest))
    }

    /// `x = v;`, `V(a, b) <+ v;` or the indirect contribution the subset
    /// does not accept.
    fn expression_statement(&mut self) -> Option<StatementKind> {
        let target = match self.expression() {
            Some(target) => target,
            None => {
                self.sync_statement();
                return None;
            }
        };
        if self.eat_punct("<+") {
            if let Some((site, message)) = invalid_contribution_target(&target) {
                self.error_site(DiagnosticKind::UnexpectedToken, site, message);
            }
            let value = match self.expression() {
                Some(value) => value,
                None => {
                    self.sync_statement();
                    return None;
                }
            };
            if !self.expect_punct(";", "';' after the contribution") {
                self.sync_statement();
                return None;
            }
            return Some(StatementKind::Contribution { target, value });
        }
        if self.eat_punct("=") {
            if !matches!(target.kind, ExprKind::Ident(_)) {
                self.error_site(
                    DiagnosticKind::UnexpectedToken,
                    &target.site,
                    "the left side of '=' must be a variable",
                );
            }
            let value = match self.expression() {
                Some(value) => value,
                None => {
                    self.sync_statement();
                    return None;
                }
            };
            if !self.expect_punct(";", "';' after the assignment") {
                self.sync_statement();
                return None;
            }
            return Some(StatementKind::Assignment { target, value });
        }
        if self.at_punct(":") {
            self.error_here(
                DiagnosticKind::UnsupportedStatement,
                "an indirect contribution (V(a) : I(a) == ...) is not supported",
            );
            self.sync_statement();
            return None;
        }
        self.expected("'=' or '<+' after the expression");
        self.sync_statement();
        None
    }

    /// The declarations between a block's name and its first statement.
    fn block_declarations(&mut self) -> Vec<Declaration> {
        let mut declarations = Vec::new();
        loop {
            match self.kind_after_attributes() {
                Some(TokenKind::Keyword("parameter" | "localparam")) => {
                    let attributes = self.attributes();
                    if let Some(declaration) = self.parameter_declaration(attributes) {
                        declarations.push(Declaration::Parameter(declaration));
                    }
                }
                Some(TokenKind::Keyword("integer" | "real")) => {
                    let attributes = self.attributes();
                    if let Some(declaration) = self.variable_declaration(attributes) {
                        declarations.push(Declaration::Variables(declaration));
                    }
                }
                Some(TokenKind::Keyword(
                    "reg" | "time" | "realtime" | "string" | "genvar" | "event" | "aliasparam",
                )) => {
                    self.attributes();
                    self.unsupported_declaration();
                    self.bump();
                    self.sync_declaration();
                }
                _ => break,
            }
        }
        declarations
    }

    /// A sequential block, with optional declarations after its name (LRM 5.3).
    fn block(&mut self, first: Site, attributes: Vec<Attribute>, before_else: bool) -> Statement {
        let opened = self.bump().expect("the caller checked 'begin'");
        let (name, declarations) = if self.eat_punct(":") {
            let name = self.name_or_error("the name of the block");
            (Some(name), self.block_declarations())
        } else {
            (None, Vec::new())
        };
        let mut statements = Vec::new();
        while !self.eat_keyword("end") && !self.full() {
            if self.at_statement_boundary() && (before_else || !self.at_keyword("else")) {
                let terminator = format!(
                    "'end' to close the block opened at {}",
                    self.position_of(opened)
                );
                if self.at_eof() {
                    self.error_eof(
                        DiagnosticKind::UnexpectedEof,
                        format!("expected {terminator}"),
                    );
                } else {
                    self.expected(&terminator);
                }
                break;
            }
            let before = self.pos;
            if let Some(statement) = self.statement("a statement", before_else) {
                statements.push(statement);
            } else if self.pos == before {
                self.bump();
            }
        }
        Statement {
            kind: StatementKind::Block(Block {
                name,
                declarations,
                statements,
            }),
            attributes,
            site: self.site_from(&first),
        }
    }

    /// `if (c) s {else if (c) s} [else s]` (LRM 5.8.1).
    fn if_statement(&mut self, before_else: bool) -> Option<IfStatement> {
        self.bump();
        let mut arms: Vec<(Expr, Box<Statement>)> = Vec::new();
        let mut otherwise = None;
        loop {
            if !self.expect_punct("(", "'(' after 'if'") {
                self.sync_statement();
                return None;
            }
            let condition = match self.expression() {
                Some(condition) => condition,
                None => {
                    self.sync_statement();
                    return None;
                }
            };
            if !self.expect_punct(")", "')' after the condition of 'if'") {
                self.sync_statement();
                return None;
            }
            if let Some(body) = self.statement("a statement after the condition of 'if'", true) {
                arms.push((condition, Box::new(body)));
            }
            if !self.eat_keyword("else") {
                break;
            }
            if !self.eat_keyword("if") {
                otherwise = self
                    .statement("a statement after 'else'", before_else)
                    .map(Box::new);
                break;
            }
        }
        Some(IfStatement { arms, otherwise })
    }

    /// `case (e) item {item} endcase`, where an item is `e {, e}: s` or
    /// `default [:] s` (LRM 5.8.3).
    fn case_statement(&mut self, before_else: bool) -> Option<CaseStatement> {
        let keyword = self.pos;
        let opened = self.bump().expect("the caller checked 'case'");
        let Some(selector) = self.case_selector() else {
            // Without a selector the items cannot be told from it.
            self.pos = keyword;
            self.skip_block("case");
            return None;
        };
        let mut items = Vec::new();
        let mut default = None;
        let mut defaulted = false;
        // Whether any item was written, readable or not.
        let mut written = false;
        while !self.eat_keyword("endcase") && !self.full() {
            if self.at_eof() || (self.at_statement_boundary() && !self.at_keyword("else")) {
                let terminator = format!(
                    "'endcase' to close the 'case' opened at {}",
                    self.position_of(opened)
                );
                if self.at_eof() {
                    self.error_eof(
                        DiagnosticKind::UnexpectedEof,
                        format!("expected {terminator}"),
                    );
                } else {
                    self.expected(&terminator);
                }
                return None;
            }
            // An enclosing `if` claims its `else` past a missing `endcase`.
            if before_else && self.at_keyword("else") {
                self.expected("'endcase'");
                return None;
            }
            written = true;
            let before = self.pos;
            if self.at_keyword("default") {
                if defaulted {
                    self.error_here(
                        DiagnosticKind::UnexpectedToken,
                        "a 'case' statement has at most one 'default'",
                    );
                }
                defaulted = true;
                self.bump();
                self.eat_punct(":");
                let body = self.statement("a statement after 'default'", before_else);
                default = body.map(Box::new).or(default);
            } else if let Some(values) = self.case_values() {
                if let Some(body) = self.statement("a statement after ':'", before_else) {
                    items.push(CaseItem {
                        values,
                        body: Box::new(body),
                    });
                }
            } else {
                self.sync_case_item();
            }
            if self.pos == before {
                self.bump();
            }
        }
        if !written {
            // The last token read is the `endcase`.
            self.error_at(
                self.pos - 1,
                DiagnosticKind::UnexpectedToken,
                "expected an item before 'endcase'",
            );
        }
        Some(CaseStatement {
            selector,
            items,
            default,
        })
    }

    /// The bracketed selector of a `case`.
    fn case_selector(&mut self) -> Option<Expr> {
        if !self.expect_punct("(", "'(' after 'case'") {
            return None;
        }
        let selector = self.expression()?;
        self.expect_punct(")", "')' after the selector of 'case'")
            .then_some(selector)
    }

    /// The expressions of a `case` item and the `:` after them.
    fn case_values(&mut self) -> Option<Vec<Expr>> {
        let mut values = vec![self.expression()?];
        while self.eat_punct(",") {
            values.push(self.expression()?);
        }
        self.expect_punct(":", "':' after the expressions of a 'case' item")
            .then_some(values)
    }

    /// Skips past the `;` that ends a `case` item the parser could not
    /// read, or up to what closes the statement around it.
    fn sync_case_item(&mut self) {
        while let Some(kind) = self.peek_kind() {
            match kind {
                TokenKind::Punct(";") => {
                    self.bump();
                    break;
                }
                TokenKind::Keyword("end" | "endcase" | "endmodule") => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// `while (c) s` (LRM 5.9.1).
    fn while_statement(&mut self, before_else: bool) -> Option<(Expr, Box<Statement>)> {
        self.bump();
        if !self.expect_punct("(", "'(' after 'while'") {
            self.sync_statement();
            return None;
        }
        let condition = match self.expression() {
            Some(condition) => condition,
            None => {
                self.sync_statement();
                return None;
            }
        };
        if !self.expect_punct(")", "')' after the condition of 'while'") {
            self.sync_statement();
            return None;
        }
        let body = self.statement("a statement after the condition of 'while'", before_else)?;
        Some((condition, Box::new(body)))
    }

    // ---- expressions ----

    /// An expression (LRM Annex A.8.3), or `None` after a diagnostic.
    fn expression(&mut self) -> Option<Expr> {
        self.measured_expression().map(|(expr, _)| expr)
    }

    /// [`expression`](Self::expression) with the number of levels of the
    /// tree it built, which the functions below it return too.
    fn measured_expression(&mut self) -> Option<(Expr, usize)> {
        self.nested(|this| this.conditional())
    }

    /// `a ? b : c`, which binds loosest of the operators and associates to
    /// the right.
    fn conditional(&mut self) -> Option<(Expr, usize)> {
        let (condition, height) = self.binary(0)?;
        if !self.at_punct("?") {
            return Some((condition, height));
        }
        let operator = self.pos;
        self.bump();
        let (then, then_height) = self.measured_expression()?;
        if !self.expect_punct(":", "':' in the conditional expression") {
            return None;
        }
        let (otherwise, otherwise_height) = self.measured_expression()?;
        let height = self.bounded(height.max(then_height).max(otherwise_height) + 1, operator)?;
        let expr = Expr {
            site: Site {
                start: condition.site.start,
                end: otherwise.site.end,
                invocation: condition.site.invocation.clone(),
            },
            kind: ExprKind::Conditional(Box::new(condition), Box::new(then), Box::new(otherwise)),
        };
        Some((expr, height))
    }

    /// The binary operators of Table 4-3 that bind at least as tightly as
    /// `min`, read from left to right.
    fn binary(&mut self, min: u8) -> Option<(Expr, usize)> {
        let (mut left, mut height) = self.unary()?;
        loop {
            let op = match self.peek_kind() {
                Some(TokenKind::Punct(spelling)) => BinaryOp::from_spelling(spelling),
                _ => None,
            };
            let Some(op) = op.filter(|op| op.precedence() >= min) else {
                break;
            };
            let operator = self.pos;
            self.bump();
            let (right, right_height) = self.binary(op.precedence() + 1)?;
            height = self.bounded(height.max(right_height) + 1, operator)?;
            left = Expr {
                site: Site {
                    start: left.site.start,
                    end: right.site.end,
                    invocation: left.site.invocation.clone(),
                },
                kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
            };
        }
        Some((left, height))
    }

    /// A unary operator and its operand (LRM Table 4-3, highest).
    fn unary(&mut self) -> Option<(Expr, usize)> {
        let op = match self.peek_kind() {
            Some(TokenKind::Punct(spelling)) => UnaryOp::from_spelling(spelling),
            _ => None,
        };
        let Some(op) = op else {
            return self.primary();
        };
        self.nested(|this| {
            let first = this.here()?;
            let operator = this.pos;
            this.bump();
            let (operand, height) = this.unary()?;
            let height = this.bounded(height + 1, operator)?;
            let expr = Expr {
                site: this.site_from(&first),
                kind: ExprKind::Unary(op, Box::new(operand)),
            };
            Some((expr, height))
        })
    }

    /// A primary (LRM Annex A.8.4).
    fn primary(&mut self) -> Option<(Expr, usize)> {
        let first = match self.here() {
            Some(site) => site,
            None => {
                self.expected("an expression");
                return None;
            }
        };
        if self.at_punct("(*") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "an attribute inside an expression is not supported",
            );
            self.attributes();
            return self.primary();
        }
        // A constant or a name is one level; parentheses add one.
        let start = self.pos;
        let mut height = self.bounded(1, start)?;
        let kind = match self.peek_kind() {
            Some(TokenKind::Integer(text)) => {
                let size = text.clone();
                self.bump();
                match self.peek_kind() {
                    Some(TokenKind::Based { .. }) => self.based(Some(size)),
                    _ => ExprKind::Integer(size),
                }
            }
            Some(TokenKind::Real(text)) => {
                let text = text.clone();
                self.bump();
                ExprKind::Real(text)
            }
            Some(TokenKind::Based { .. }) => self.based(None),
            Some(TokenKind::String(value)) => {
                let value = value.clone();
                self.bump();
                ExprKind::String(value)
            }
            Some(TokenKind::Keyword("inf")) => {
                self.error_here(
                    DiagnosticKind::UnexpectedToken,
                    "'inf' can only be a bound of a range, as 'inf' or '-inf'",
                );
                return None;
            }
            Some(TokenKind::Ident(_) | TokenKind::EscapedIdent(_)) => {
                let name = self.name()?;
                return self.name_use(name);
            }
            Some(TokenKind::SystemIdent(name)) => {
                let name = name.clone();
                self.bump();
                let callee = Callee::System(name);
                if self.at_punct("(") {
                    return self.call(callee, first);
                }
                ExprKind::Call(Box::new(Call {
                    callee,
                    arguments: Vec::new(),
                }))
            }
            Some(TokenKind::Keyword(word)) => {
                let word = *word;
                if !KEYWORD_FUNCTIONS.contains(&word) {
                    self.expected("an expression");
                    return None;
                }
                self.bump();
                return self.call(Callee::Keyword(word), first);
            }
            Some(TokenKind::Punct("(")) => {
                let opened = self.open(")", "the parenthesised expression");
                let (inner, inner_height) = self.measured_expression()?;
                if !self.close(&opened) {
                    return None;
                }
                height = self.bounded(inner_height + 1, start)?;
                ExprKind::Paren(Box::new(inner))
            }
            Some(TokenKind::Punct("{")) => {
                self.error_here(
                    DiagnosticKind::UnsupportedConstruct,
                    "a concatenation is not supported",
                );
                self.skip_group("{", "}");
                return None;
            }
            Some(_) => {
                self.expected("an expression");
                return None;
            }
            None => {
                self.expected("an expression");
                return None;
            }
        };
        let expr = Expr {
            kind,
            site: self.site_from(&first),
        };
        Some((expr, height))
    }

    /// A based constant whose base and digits are at the cursor, with the
    /// `size` that stood before it when one did.
    fn based(&mut self, size: Option<String>) -> ExprKind {
        let Some(token) = self.bump() else {
            return ExprKind::Integer(String::new());
        };
        match &token.kind {
            TokenKind::Based {
                base,
                signed,
                digits,
            } => ExprKind::Based {
                size,
                base: *base,
                signed: *signed,
                digits: digits.clone(),
            },
            _ => unreachable!("only called on a based constant"),
        }
    }

    /// What an identifier names where an expression is expected: a value,
    /// or a call when parentheses follow.
    fn name_use(&mut self, name: Name) -> Option<(Expr, usize)> {
        if self.at_punct("(") {
            let site = name.site.clone();
            return self.call(Callee::Identifier(name), site);
        }
        if self.at_punct(".") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "a hierarchical name is not supported",
            );
            return None;
        }
        if self.at_punct("[") {
            self.error_here(
                DiagnosticKind::UnsupportedConstruct,
                "an array element is not supported",
            );
            self.skip_group("[", "]");
        }
        let expr = Expr {
            site: name.site.clone(),
            kind: ExprKind::Ident(name),
        };
        Some((expr, 1))
    }

    /// A call whose `(` is at the cursor, or a port probe `I(<p>)` (LRM
    /// 5.4.3). `first` is the site of the callee.
    fn call(&mut self, callee: Callee, first: Site) -> Option<(Expr, usize)> {
        if !self.at_punct("(") {
            self.expected("'(' after the name of a function");
            return None;
        }
        let callee_pos = self.pos - 1;
        let opened = self.open(")", "the argument list");
        if self.eat_punct("<") {
            let port = self.name_or_error("the name of a port");
            self.expect_punct(">", "'>' after the name of the port");
            if !self.close(&opened) {
                return None;
            }
            // The port access function reads a flow (LRM 5.4.3), so of the
            // reserved words only the generic `flow` can name it.
            if !matches!(callee, Callee::Identifier(_) | Callee::Keyword("flow")) {
                self.error_at(
                    callee_pos,
                    DiagnosticKind::UnexpectedToken,
                    "a port probe needs a flow access function, such as I(<p>)",
                );
            }
            let expr = Expr {
                site: self.site_from(&first),
                kind: ExprKind::PortProbe(Box::new(PortProbe {
                    function: callee,
                    port,
                })),
            };
            return Some((expr, 1));
        }
        let (arguments, tallest) = self.arguments(&opened)?;
        let height = self.bounded(tallest + 1, callee_pos)?;
        let expr = Expr {
            site: self.site_from(&first),
            kind: ExprKind::Call(Box::new(Call { callee, arguments })),
        };
        Some((expr, height))
    }
}

/// A problem with the shape of a contribution target (LRM 5.5.1).
/// An access function takes one branch or net, or two nets. Name resolution
/// checks what the callee and terminals refer to.
fn invalid_contribution_target(target: &Expr) -> Option<(&Site, &'static str)> {
    match &target.kind {
        ExprKind::PortProbe(_) => {
            Some((&target.site, "a port probe cannot receive a contribution"))
        }
        ExprKind::Call(call)
            if matches!(
                call.callee,
                Callee::Identifier(_) | Callee::Keyword("potential" | "flow")
            ) =>
        {
            match call.arguments.as_slice() {
                [] => Some((&target.site, "a signal access takes one or two terminals")),
                [_, _, extra, ..] => {
                    Some((&extra.site, "a signal access takes one or two terminals"))
                }
                arguments => arguments
                    .iter()
                    .find(|argument| !matches!(argument.kind, ExprKind::Ident(_)))
                    .map(|argument| {
                        (
                            &argument.site,
                            "a signal access terminal must be a branch or net name",
                        )
                    }),
            }
        }
        _ => Some((
            &target.site,
            "the left side of '<+' must be a signal access such as V(a, b)",
        )),
    }
}
