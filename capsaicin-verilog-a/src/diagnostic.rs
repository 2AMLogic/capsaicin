//! What went wrong, where, and the macro expansions that led there.

use std::fmt;

use crate::preprocess::Invocation;
use crate::source::{Location, SourceMap, Span};

/// Why the preprocessor, the parser or the lowering stage could not finish.
/// The [`Display`](fmt::Display) implementation is the stable snake_case
/// token that appears in `error[...]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticKind {
    /// A file could not be read.
    Io,
    /// A file is not valid UTF-8.
    InvalidUtf8,
    /// A file, or the sum of all files, exceeds its configured size limit.
    FileTooLarge,
    /// A character that cannot start any token.
    UnexpectedChar,
    /// A `"` quote that never closes on its line.
    UnterminatedString,
    /// A `/*` comment that never closes.
    UnterminatedComment,
    /// An escape sequence in a string that names no character, such as an
    /// octal escape above `\377`.
    InvalidEscape,
    /// A number that is not well formed.
    MalformedNumber,
    /// An escaped identifier with no characters, or a `$` that names nothing.
    InvalidIdentifier,
    /// A directive whose operand is missing or of the wrong kind.
    MalformedDirective,
    /// A compiler directive this preprocessor rejects (see
    /// [`directive_policy`](crate::directive_policy)).
    UnsupportedDirective,
    /// The `` `" `` or ``` `` ``` construct of macro text.
    UnsupportedMacroConstruct,
    /// A `define` met in macro text, where a macro cannot be defined.
    DirectiveInMacroText,
    /// A `define whose macro text begins with the `__VAMS_` the LRM reserves.
    ReservedMacroName,
    /// A `define whose parameter list or name is not well formed.
    MalformedMacroDefinition,
    /// A macro used before it is defined, or after it was undefined.
    UndefinedMacro,
    /// A macro invoked while it is already being expanded.
    RecursiveMacro,
    /// A function-like macro invoked with a different number of arguments.
    WrongArgumentCount,
    /// A function-like macro invocation whose closing `)` never comes.
    UnclosedArgumentList,
    /// A closing delimiter in a macro argument list does not match its opener.
    MismatchedArgumentDelimiter,
    /// An `include whose file is in none of the searched directories.
    MissingInclude,
    /// An `include chain that returns to a file it is already reading.
    IncludeCycle,
    /// An `include chain nested deeper than the configured limit.
    IncludeTooDeep,
    /// Macro calls nested, in argument lists, deeper than the configured limit.
    ExpansionTooDeep,
    /// More macro expansions, or more tokens from them, than the limit allows.
    ExpansionTooLarge,
    /// An `ifdef or `ifndef with no matching `endif before the end of its file.
    UnterminatedIfdef,
    /// An `else with no open `ifdef or `ifndef, or a second `else for one.
    StrayElse,
    /// An `elsif with no open `ifdef or `ifndef, or one that follows an `else.
    StrayElsif,
    /// An `endif with no open `ifdef or `ifndef.
    StrayEndif,
    /// The input ends inside a construct the parser has not finished.
    UnexpectedEof,
    /// A token that cannot stand where it is: one the grammar does not
    /// allow there, or a closing delimiter that does not match its opener.
    UnexpectedToken,
    /// A statement of the language the parser does not accept, such as a
    /// `case` statement or an event control.
    UnsupportedStatement,
    /// A construct of the language the parser does not accept, such as an
    /// array declaration or a module instantiation.
    UnsupportedConstruct,
    /// Parentheses, operators, calls, blocks or statements nested deeper
    /// than the configured limit, or an expression tree with more levels
    /// than its limit (see [`Limits`](crate::Limits)).
    NestingTooDeep,
    /// A name that no declaration in scope binds (the lowering stage).
    UnknownSymbol,
    /// A name declared twice in one scope.
    DuplicateSymbol,
    /// A declaration that is not well formed: a parameter default or a
    /// range bound that is not a constant expression, or a derived nature
    /// that changes its access function.
    InvalidDeclaration,
    /// A terminal or a branch reference that does not name a branch of
    /// the module.
    InvalidBranch,
    /// An expression whose types do not go together, or a value of a type
    /// its place does not take.
    InvalidType,
    /// An operator, a function, a statement or a declaration the lowering
    /// stage does not lower.
    UnsupportedOperation,
    /// A construct whose value the module's own equations do not
    /// determine: a current probe or a port branch. Also a topology the
    /// circuit cannot fix before solving: a source type that switches
    /// during a simulation, or a short to ground.
    ImplicitEquation,
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let token = match self {
            DiagnosticKind::Io => "io",
            DiagnosticKind::InvalidUtf8 => "invalid_utf8",
            DiagnosticKind::FileTooLarge => "file_too_large",
            DiagnosticKind::UnexpectedChar => "unexpected_char",
            DiagnosticKind::UnterminatedString => "unterminated_string",
            DiagnosticKind::UnterminatedComment => "unterminated_comment",
            DiagnosticKind::InvalidEscape => "invalid_escape",
            DiagnosticKind::MalformedNumber => "malformed_number",
            DiagnosticKind::InvalidIdentifier => "invalid_identifier",
            DiagnosticKind::MalformedDirective => "malformed_directive",
            DiagnosticKind::UnsupportedDirective => "unsupported_directive",
            DiagnosticKind::UnsupportedMacroConstruct => "unsupported_macro_construct",
            DiagnosticKind::DirectiveInMacroText => "directive_in_macro_text",
            DiagnosticKind::ReservedMacroName => "reserved_macro_name",
            DiagnosticKind::MalformedMacroDefinition => "malformed_macro_definition",
            DiagnosticKind::UndefinedMacro => "undefined_macro",
            DiagnosticKind::RecursiveMacro => "recursive_macro",
            DiagnosticKind::WrongArgumentCount => "wrong_argument_count",
            DiagnosticKind::UnclosedArgumentList => "unclosed_argument_list",
            DiagnosticKind::MismatchedArgumentDelimiter => "mismatched_argument_delimiter",
            DiagnosticKind::MissingInclude => "missing_include",
            DiagnosticKind::IncludeCycle => "include_cycle",
            DiagnosticKind::IncludeTooDeep => "include_too_deep",
            DiagnosticKind::ExpansionTooDeep => "expansion_too_deep",
            DiagnosticKind::ExpansionTooLarge => "expansion_too_large",
            DiagnosticKind::UnterminatedIfdef => "unterminated_ifdef",
            DiagnosticKind::StrayElse => "stray_else",
            DiagnosticKind::StrayElsif => "stray_elsif",
            DiagnosticKind::StrayEndif => "stray_endif",
            DiagnosticKind::UnexpectedEof => "unexpected_eof",
            DiagnosticKind::UnexpectedToken => "unexpected_token",
            DiagnosticKind::UnsupportedStatement => "unsupported_statement",
            DiagnosticKind::UnsupportedConstruct => "unsupported_construct",
            DiagnosticKind::NestingTooDeep => "nesting_too_deep",
            DiagnosticKind::UnknownSymbol => "unknown_symbol",
            DiagnosticKind::DuplicateSymbol => "duplicate_symbol",
            DiagnosticKind::InvalidDeclaration => "invalid_declaration",
            DiagnosticKind::InvalidBranch => "invalid_branch",
            DiagnosticKind::InvalidType => "invalid_type",
            DiagnosticKind::UnsupportedOperation => "unsupported_operation",
            DiagnosticKind::ImplicitEquation => "implicit_equation",
        };
        f.write_str(token)
    }
}

/// The notes of a diagnostic at a token the macro expansion `invocation`
/// brought to the stream: one line per invocation on the way there,
/// innermost first, each naming the macro and where it was invoked.
pub(crate) fn invocation_notes(
    invocation: Option<&Invocation>,
    sources: &SourceMap,
) -> Vec<String> {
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
                sources.location(outer.site)
            ));
        }
    }
    notes
}

/// One problem, with its position resolved to file, line and column.
///
/// The [`Display`](fmt::Display) implementation is
/// `path:line:column: error[kind]: message`, followed by one indented line per
/// note. Each macro invocation chain starts with the innermost call.
/// Lowering can attach several chains to the same diagnostic when a
/// definition was expanded at different sites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub span: Span,
    pub location: Location,
    pub message: String,
    pub notes: Vec<String>,
}

impl Diagnostic {
    /// Builds a diagnostic, resolving `span` to a line and column.
    pub fn new(
        kind: DiagnosticKind,
        span: Span,
        location: Location,
        message: impl Into<String>,
    ) -> Self {
        Diagnostic {
            kind,
            span,
            location,
            message: message.into(),
            notes: Vec::new(),
        }
    }

    pub fn with_notes(mut self, notes: Vec<String>) -> Self {
        self.notes = notes;
        self
    }

    pub fn path(&self) -> &str {
        &self.location.path
    }

    pub fn line(&self) -> usize {
        self.location.line
    }

    pub fn column(&self) -> usize {
        self.location.column
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: error[{}]: {}",
            self.location, self.kind, self.message
        )?;
        for note in &self.notes {
            write!(f, "\n  {note}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Diagnostic {}

/// Every diagnostic of one run, in source order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostics {
    items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.items.push(diagnostic);
    }

    pub(crate) fn extend_notes(&mut self, index: usize, notes: Vec<String>) {
        self.items[index].notes.extend(notes);
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn first(&self) -> Option<&Diagnostic> {
        self.items.first()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Diagnostic> {
        self.items.iter()
    }
}

impl fmt::Display for Diagnostics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, diagnostic) in self.items.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{diagnostic}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Diagnostics {}

impl From<Diagnostic> for Diagnostics {
    fn from(diagnostic: Diagnostic) -> Self {
        let mut diagnostics = Diagnostics::new();
        diagnostics.push(diagnostic);
        diagnostics
    }
}

impl<'a> IntoIterator for &'a Diagnostics {
    type Item = &'a Diagnostic;
    type IntoIter = std::slice::Iter<'a, Diagnostic>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_file_line_column_kind_and_notes() {
        let location = Location {
            path: "m.va".to_string(),
            line: 12,
            column: 5,
        };
        let diagnostic = Diagnostic::new(
            DiagnosticKind::WrongArgumentCount,
            Span::new(0, 40, 46),
            location,
            "macro `PAIR takes 2 arguments, 1 given",
        )
        .with_notes(vec![
            "while expanding macro `OUTER invoked at top.va:3:1".to_string()
        ]);
        assert_eq!(
            diagnostic.to_string(),
            "m.va:12:5: error[wrong_argument_count]: macro `PAIR takes 2 arguments, 1 given\n  while expanding macro `OUTER invoked at top.va:3:1"
        );
        assert_eq!(
            (diagnostic.path(), diagnostic.line(), diagnostic.column()),
            ("m.va", 12, 5)
        );
    }

    #[test]
    fn every_kind_displays_as_a_snake_case_token() {
        let kinds = [
            DiagnosticKind::Io,
            DiagnosticKind::InvalidUtf8,
            DiagnosticKind::FileTooLarge,
            DiagnosticKind::UnexpectedChar,
            DiagnosticKind::UnterminatedString,
            DiagnosticKind::UnterminatedComment,
            DiagnosticKind::InvalidEscape,
            DiagnosticKind::MalformedNumber,
            DiagnosticKind::InvalidIdentifier,
            DiagnosticKind::MalformedDirective,
            DiagnosticKind::UnsupportedDirective,
            DiagnosticKind::UnsupportedMacroConstruct,
            DiagnosticKind::DirectiveInMacroText,
            DiagnosticKind::ReservedMacroName,
            DiagnosticKind::MalformedMacroDefinition,
            DiagnosticKind::UndefinedMacro,
            DiagnosticKind::RecursiveMacro,
            DiagnosticKind::WrongArgumentCount,
            DiagnosticKind::UnclosedArgumentList,
            DiagnosticKind::MismatchedArgumentDelimiter,
            DiagnosticKind::MissingInclude,
            DiagnosticKind::IncludeCycle,
            DiagnosticKind::IncludeTooDeep,
            DiagnosticKind::ExpansionTooDeep,
            DiagnosticKind::ExpansionTooLarge,
            DiagnosticKind::UnterminatedIfdef,
            DiagnosticKind::StrayElse,
            DiagnosticKind::StrayElsif,
            DiagnosticKind::StrayEndif,
            DiagnosticKind::UnexpectedEof,
            DiagnosticKind::UnexpectedToken,
            DiagnosticKind::UnsupportedStatement,
            DiagnosticKind::UnsupportedConstruct,
            DiagnosticKind::NestingTooDeep,
            DiagnosticKind::UnknownSymbol,
            DiagnosticKind::DuplicateSymbol,
            DiagnosticKind::InvalidDeclaration,
            DiagnosticKind::InvalidBranch,
            DiagnosticKind::InvalidType,
            DiagnosticKind::UnsupportedOperation,
            DiagnosticKind::ImplicitEquation,
        ];
        for kind in kinds {
            let token = kind.to_string();
            assert!(
                token
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                "{token}"
            );
        }
    }

    #[test]
    fn diagnostics_print_one_per_line() {
        let one = |path: &str, line: usize| {
            Diagnostic::new(
                DiagnosticKind::StrayEndif,
                Span::new(0, 0, 0),
                Location {
                    path: path.to_string(),
                    line,
                    column: 1,
                },
                "x",
            )
        };
        let mut all = Diagnostics::new();
        assert!(all.is_empty());
        all.push(one("a.va", 1));
        all.push(one("b.va", 2));
        assert_eq!(all.len(), 2);
        assert_eq!(all.first().unwrap().line(), 1);
        assert_eq!(
            all.to_string(),
            "a.va:1:1: error[stray_endif]: x\nb.va:2:1: error[stray_endif]: x"
        );
        assert_eq!(all.iter().count(), 2);
    }
}
